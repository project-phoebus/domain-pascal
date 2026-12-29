//! IR to Mach-O aarch64 assembly (Apple `as`, `clang -c`).
//!
//! A tree-walking code generator (docs/aarch64.md, "Code generation"):
//!
//! - Expression values live in an evaluation stack of the callee-saved
//!   registers x19-x28 ([`EVAL`]), so they survive calls; each routine
//!   saves the ones it uses.  x9-x14 and x16/x17 are scratch within one
//!   statement's instruction sequence; x15 carries a static link into a
//!   nested routine.
//! - A value of 1, 2 or 4 bytes is held in the 32-bit view of its register
//!   (`wN`), sign- or zero-extended to 32 bits by its type's sign
//!   ([`FnGen::canon`]); a pointer (8 bytes) in the 64-bit view (`xN`).
//! - Every frame object stays in memory at its frame-pointer offset from
//!   `dpc-sema` (x29 is the frame pointer; arguments at x29+16 up, locals
//!   below x29).
//! - Calls follow Apple's arm64 convention ([`FnGen::call`]): integer
//!   arguments in x0-x7, reals in v0-v7, the rest on the stack; results
//!   in x0/w0 or s0/d0, records as C returns structs (x0/x1, v0-v3, or
//!   memory at x8; docs/aarch64.md, "Apple's arm64 ABI").
//!
//! Byte order (owner, 2026-11-12: little-endian): integers, pointers and
//! register-sized sets are stored little-endian.  The byte images the
//! language fixes are kept: a packed record's bit fields (ref 3.10.7,
//! "left to right within bytes and then by increasing byte address") are
//! read and written through their unit byte-reversed, so the bytes in
//! memory are those of the reference's layout; a set of more than 4 bytes
//! is a byte string (ref 3.9.3 Figure 3-6).

use std::collections::HashMap;
use std::fmt::Write as _;

use dpc_ir::sections::{code_section_name, data_section_name, DEFAULT_CODE_SECTION, DEFAULT_DATA_SECTION};
use dpc_ir::plain::{has_block, has_comparison, has_effects, plain_form, reads_tested_pointer, same_kind_ops, PlainForm};
use dpc_ir::{cond_makes_call, Heading, 
    overlay_symbol, Addr, Aggregate, Arg, ArgAbi, BinOp, Call, Callee, Cond, DataArea, Expr, ForLoop,
    Function, InitAddr, InitValue, LinkArg, Module, PoolConst, Rel, Scalar, SetOp, Sign,
    StaticLink, Stmt, StmtKind, UnOp, Width,
};
use dpc_syntax::{Diagnostic, Span};
use dpc_target::RecordArg;

use crate::dwarf::{LineInfo, Loc, Subprogram};

/// What the driver tells the emitter beyond the IR.
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// The target's operating system and object format: Mach-O for macOS
    /// or ELF for Domain/OS ([`crate::Os`]).
    pub os: crate::Os,
    /// The symbol of a main program's routine (`dpc_sema::Program::main`):
    /// the output then defines `_main`, which calls it and returns 0.
    pub main: Option<String>,
    /// `-g`: the source files for DWARF line information
    /// ([`crate::dwarf`]; docs/aarch64.md, "Debug information").
    pub debug: Option<LineInfo>,
    /// `--native-user`: native programs and libraries of Domain/OS
    /// ([`crate::Aarch64::user`]).
    pub user: bool,
    /// The m68k's data model on macOS ([`crate::Aarch64::m68k_data`]).
    pub m68k_data: bool,
    /// The symbols of the routines declared `options(abnormal)` (ref 5.5.6,
    /// p. 5-19).
    pub abnormal: std::collections::HashSet<String>,
}

type Res<T> = Result<T, Diagnostic>;

/// The evaluation-stack registers (callee-saved under Apple's arm64 ABI).
const EVAL: [u8; 10] = [19, 20, 21, 22, 23, 24, 25, 26, 27, 28];

/// The size of an address in memory ([`dpc_target::Target::pointer_size`]):
/// 8 bytes on macOS, 4 on Domain/OS (ILP32).  In a register an address is
/// always 64 bits, a 4-byte one zero-extended: every operation on the
/// 32-bit view clears the upper half, and the others are followed by
/// [`FnGen::clean`].
fn ptr_bytes() -> u32 {
    if elf() || m68k_data() {
        4
    } else {
        8
    }
}

thread_local! {
    /// Whether the unit being emitted is ELF (Domain/OS) rather than
    /// Mach-O: set by [`emit`] for the spellings below.
    static ELF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn elf() -> bool {
    ELF.with(|e| e.get())
}

thread_local! {
    /// [`Options::user`] of the unit being emitted.
    static USER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// [`Options::m68k_data`] of the unit being emitted.
    static M68K_DATA: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// With it, how many addresses the data hold ([`address_cell`]).
    static FIXUPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// [`Options::abnormal`] of the unit being emitted.
    static ABNORMAL: std::cell::RefCell<std::collections::HashSet<String>> =
        std::cell::RefCell::new(Default::default());
}

fn user() -> bool {
    USER.with(|u| u.get())
}

/// Whether the data model is the m68k's on little-endian macOS
/// (docs/dcc-data-model.md): a value is turned round where it is loaded or
/// stored ([`FnGen::mem_op_al`]), and a pointer, the lower half of an
/// address, is made one where it is followed ([`FnGen::follow`]).
fn m68k_data() -> bool {
    M68K_DATA.with(|m| m.get())
}

/// Where a program and what it may point to lie on macOS.
const LOW: &str = "#0x100000000";

fn is_abnormal(name: &str) -> bool {
    ABNORMAL.with(|a| a.borrow().contains(name))
}

/// Whether call `c` may come back a second time (a cleanup handler's, ref
/// 5.5.6, p. 5-19) with only SP, x29 and the return address of the first:
/// in user code (../source docs/sau31-native-format.md, 6.2-6.4).
fn is_abnormal_call(c: &Call) -> bool {
    (user() || m68k_data())
        && matches!(&c.callee, Callee::Local(s) | Callee::External(s) | Callee::Section(s)
            if is_abnormal(s) || dpc_ir::TWICE.contains(&s.to_ascii_lowercase().as_str()))
}

/// In user code, the constant `e` that an `add`, `sub` or `cmp` can hold
/// (bead domain-pascal-2952t; the kernel's code stays as it is).  A negative
/// one only of a signed type, whose register has it sign-extended.
fn small(e: &Expr) -> Option<i64> {
    match e {
        Expr::Const { value, ty } if user() && !ty.pointer => {
            let low = if ty.sign == Sign::Signed { -4095 } else { 0 };
            (low..4096).contains(value).then_some(*value)
        }
        Expr::Const { value: 0, .. } if user() => Some(0),
        _ => None,
    }
}

/// Whether an access must be naturally aligned (Domain/OS: the PROM runs
/// programs with the MMU off, where every access is to Device memory and
/// an unaligned one faults, sau31-prom docs/interface.md, section 4).  An
/// access of 2 bytes or more is then made in pieces of the alignment its
/// address is known to have ([`FnGen::mem_op`]).  An object at an odd
/// offset (`aligned(0)`, ref 3.15.6.3) is reached in bytes.  User code runs
/// with the MMU on: one instruction at any address (../source
/// docs/sau31-native-format.md, 4.5).
fn strict() -> bool {
    elf() && !user()
}

/// The largest power of two, at most `align`, that divides `off`: the
/// alignment of an address `off` past one aligned to `align`.
fn eff_align(align: u32, off: i64) -> u32 {
    let mut a = align.max(1);
    while a > 1 && off % a as i64 != 0 {
        a /= 2;
    }
    a
}

/// The alignment assumed for an address nothing more is known of: a
/// pointer's, an array element's, another unit's variable's.  A pointer
/// to an object at an odd address (an `aligned(0)` field, or one passed by
/// address) is the exception, not known here: its accesses work on Normal
/// memory with alignment checks off, and fault on Device memory.
const ANY_ALIGN: u32 = 2;

/// Whether data is big-endian: Domain/OS is, macOS is not
/// ([`dpc_target::Target::big_endian`]).
fn be() -> bool {
    elf() || m68k_data()
}

/// The assembler name of Pascal symbol `name`, quoted, since Pascal names
/// hold `$` (and nested routines' `.`): with Mach-O's leading `_`; ELF
/// has none.
fn sym(name: &str) -> String {
    if user() {
        // As the known global table has Pascal's names (../source
        // docs/sau31-native-format.md, 2.3).
        format!("\"{}\"", name.to_ascii_lowercase())
    } else if elf() {
        format!("\"{name}\"")
    } else {
        format!("\"_{name}\"")
    }
}

/// The label of routine `name`'s code: in user code `name` itself is its
/// descriptor.
fn code_sym(name: &str) -> String {
    if user() {
        sym(&format!("{name}.entry"))
    } else {
        sym(name)
    }
}

/// A Pascal data section's name in an output section's: in user code as
/// Apollo's object files have it, in lower case (the same page, 10.2).
fn section_case(name: String) -> String {
    if user() {
        name.to_ascii_lowercase()
    } else {
        name
    }
}

/// Whether data section `section` is pure, Apollo's rule (../source
/// docs/sau31-native-format.md, 10.2): at a fixed distance from the text.
fn pure(section: &str) -> bool {
    let s = section.to_ascii_lowercase();
    s == DEFAULT_DATA_SECTION || s == "data$" || s.ends_with("_pure_data$")
}

/// An assembler-local label: Mach-O's `L`/`l_` prefix is ELF's `.L`
/// (`label` is written with its Mach-O prefix).
fn local(label: String) -> String {
    if !elf() {
        return label;
    }
    match label.strip_prefix("l_") {
        Some(rest) => format!(".L{rest}"),
        None => format!(".{label}"),
    }
}

/// The C name of a run-time routine `f`.
fn c_sym(f: &str) -> String {
    if elf() {
        f.to_string()
    } else {
        format!("_{f}")
    }
}

/// `adrp` and `add` of `label`'s address into `x`.
fn adr_lines(x: &str, label: &str) -> [String; 2] {
    if elf() {
        [
            format!("adrp\t{x}, {label}"),
            format!("add\t{x}, {x}, :lo12:{label}"),
        ]
    } else {
        [
            format!("adrp\t{x}, {label}@PAGE"),
            format!("add\t{x}, {x}, {label}@PAGEOFF"),
        ]
    }
}

/// Bytes a value of `t` occupies: a pointer is [`ptr_bytes`] whatever its
/// IR width says (`Expr::AddrOf` is typed [`Scalar::POINTER`]).
fn nbytes(t: Scalar) -> u32 {
    if t.pointer {
        ptr_bytes()
    } else {
        t.width.bytes()
    }
}

fn round(n: i64, to: i64) -> i64 {
    (n + to - 1) / to * to
}

fn unsupported(span: Span, what: impl std::fmt::Display) -> Diagnostic {
    Diagnostic::error(span, format!("{what} not supported on aarch64 yet"))
}

/// The place of a non-local `goto` target's stack-pointer reset in the
/// body's code, patched once the frame's size is known.
const NLG_SP: &str = "@nlg-sp@";

/// `@keep@ str|ldr REG SLOT`: a store or load of a place kept for a call that
/// may come back twice ([`FnGen::keep`]), written out in
/// [`FnGen::function`] once the frame's size is known.
const KEEP: &str = "@keep@";

/// The last instructions that form a value in a register, which use no other
/// register but x29 and so may stand anywhere up to its use ([`tail_of`]):
/// the first one's index, how many, whether they read memory.
struct Tail {
    from: usize,
    len: usize,
    loads: bool,
}

/// The registers instruction `l` names, by number, each with its place in
/// the text; `None` for one that is not of the forms [`tail_of`] knows.
fn registers(l: &str) -> Option<Vec<(usize, usize, u32)>> {
    let b = l.as_bytes();
    let mut out = Vec::new();
    let mut i = l.find('\t').filter(|&i| i == 0).and_then(|_| l[1..].find('\t')).map(|i| i + 1)?;
    // A label, as a cell's, may hold any letters.
    let end = l.find(['"', ':']).unwrap_or(l.len());
    while i < end {
        let word = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b"._$".contains(&b[i - 1]));
        if word && (b[i] == b'x' || b[i] == b'w') {
            let n = b[i + 1..end].iter().take_while(|c| c.is_ascii_digit()).count();
            let next = b.get(i + 1 + n);
            if n > 0 && !next.is_some_and(|c| c.is_ascii_alphanumeric() || b"._$".contains(c)) {
                out.push((i + 1, n, l[i + 1..i + 1 + n].parse().ok()?));
                i += n;
            } else {
                return None;
            }
        } else if word && b[i..end].starts_with(b"sp") {
            return None;
        }
        i += 1;
    }
    Some(out)
}

/// The [`Tail`] of `code`, which leaves its value in `r`.
fn tail_of(code: &[String], r: &R) -> Option<Tail> {
    let own: u32 = r.x()[1..].parse().ok()?;
    let mut loads = false;
    for (from, l) in code.iter().enumerate().rev() {
        let op = l.trim_start_matches('\t').split('\t').next()?;
        let load = matches!(op, "ldr" | "ldur" | "ldrb" | "ldurb" | "ldrh" | "ldurh" | "ldrsb" | "ldursb" | "ldrsh" | "ldursh");
        let known = load
            || matches!(op, "mov" | "movz" | "movn" | "movk" | "add" | "sub" | "adr" | "adrp" | "sxth" | "sxtb" | "uxth" | "uxtb" | "neg" | "mvn");
        // Post- and pre-indexed forms change their base.
        if !known || (load && !l.ends_with(']')) {
            return None;
        }
        let regs = registers(l)?;
        if regs.first()?.2 != own || regs.iter().any(|x| x.2 != own && x.2 != 29) {
            return None;
        }
        loads |= load;
        if op != "movk" && regs[1..].iter().all(|x| x.2 != own) {
            return Some(Tail { from, len: code.len() - from, loads });
        }
    }
    None
}

/// Instruction `l` of a [`Tail`] with x`to` for `r`.
fn rename(l: &str, r: &R, to: u8) -> String {
    let own: u32 = r.x()[1..].parse().expect("a register");
    let mut out = l.to_string();
    for (at, n, reg) in registers(l).expect("checked by tail_of").into_iter().rev() {
        if reg == own {
            out.replace_range(at..at + n, &to.to_string());
        }
    }
    out
}

/// Whether `l` may change what a load reads: a store, a call, or a place
/// that a jump comes to.
fn changes_memory(l: &str) -> bool {
    let op = l.trim_start_matches('\t').split('\t').next().unwrap_or("");
    !l.starts_with('\t') || op == KEEP || op.starts_with("st") || op.starts_with("bl") || op.starts_with("svc")
}

/// Where a call's argument goes ([`FnGen::call`]).
#[derive(Clone, Copy, Debug)]
enum Dest {
    /// x0-x7.
    Int(u8),
    /// v0-v7, a single (4) or a double (8).
    Fp(u8, u32),
    /// The stack area: offset and size.
    Stack(i64, i64),
    /// x8, the indirect result register: a record result's temporary.
    X8,
    /// Nowhere: a record result's temporary, filled from the result
    /// registers after the call.
    Kept,
    /// A record's bytes in integer registers: the first, how many.
    RecInt(u8, u8),
    /// An HFA record's members in floating point registers: the first,
    /// how many, each one's size.
    RecFp(u8, u8, u32),
    /// A record's bytes on the stack: offset and size.
    RecStack(i64, i64),
    /// A record's copy's address: in an integer register, or on the stack
    /// at the offset; the record's size.
    RecRef(Option<u8>, i64, i64),
}

impl Dest {
    /// Whether the argument's value is held in a register until the call.
    fn held(&self) -> bool {
        matches!(self, Dest::Int(_) | Dest::Fp(..) | Dest::X8 | Dest::Kept)
    }
}

/// The size of argument `k`'s record ([`ArgAbi::Record`]).
fn record_size(abi: Option<&dpc_ir::CallAbi>, k: usize) -> i64 {
    match abi.and_then(|a| a.args.get(k)) {
        Some(ArgAbi::Record { size, .. }) => *size as i64,
        _ => 0,
    }
}

/// Whether a record result of shape `a` comes back in registers under
/// Apple's arm64 convention (AAPCS64 B.6, C.8): a homogeneous floating
/// point aggregate of up to four members in v0-v3, any other of 16 bytes
/// or less in x0/x1; a larger one in memory at the address the caller
/// passes in x8.
fn result_in_regs(a: Aggregate) -> bool {
    matches!(a.floats, Some((n, _)) if n <= 4) || a.size <= 16
}

/// Where an operand of the floating point words is ([`FnGen::fpp`]).
#[derive(Clone, Copy, Debug)]
enum Src {
    /// In a register of the evaluation stack.
    Reg(R),
    /// Staged in the call's stack area, at this offset from sp.
    Staged(i64),
}

/// A register of the evaluation stack (or a scratch register).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R(u8);

impl R {
    fn x(self) -> String {
        format!("x{}", self.0)
    }
    fn w(self) -> String {
        format!("w{}", self.0)
    }
    /// The view of the register a value of `t` is held in.
    fn v(self, t: Scalar) -> String {
        if nbytes(t) == 8 {
            self.x()
        } else {
            self.w()
        }
    }
}

/// A memory operand being formed: a base register and a displacement.
#[derive(Clone, Copy, Debug)]
enum Base {
    /// The frame pointer, x29.
    Fp,
    /// An evaluation-stack register holding an address (pushed; the user
    /// pops it).
    Reg(R),
}

#[derive(Clone, Copy, Debug)]
struct Av {
    base: Base,
    off: i64,
    /// The known alignment of the base's address (the frame pointer 16,
    /// the unit's data and constants 8, an object reached through a
    /// pointer what its type declares, anything else [`ANY_ALIGN`]).
    align: u32,
}

impl Av {
    fn base_name(&self) -> String {
        match self.base {
            Base::Fp => "x29".into(),
            Base::Reg(r) => r.x(),
        }
    }
}

/// The module's constant cells ([`Addr::Const`]), in first-use order, each
/// with the output section it goes to: one for Mach-O (`__const`), the
/// using routine's code section for Domain/OS, as on the m68k, so that a
/// wired routine's constants are wired with it.
#[derive(Default)]
struct Pool {
    /// The section of the routine being generated.
    section: String,
    cells: Vec<(String, PoolConst)>,
    /// User code: descriptors and cells (../source
    /// docs/sau31-native-format.md, 2 and 3; docs/aarch64.md).
    user: UserPool,
}

/// What the unit's pure data hold for its calls and addresses, in first-use
/// order.
#[derive(Default)]
struct UserPool {
    /// The unit's routines with a body, by symbol: whether global.
    own: HashMap<String, bool>,
    /// Those that are not global but whose address is taken.
    taken: std::collections::BTreeSet<String>,
    /// The cells of external routines (3.1).
    calls: Vec<(String, Heading)>,
    /// The cells of routine pointers' types (3.2).
    types: Vec<Heading>,
    /// The cells of addresses (3.3): what each holds.
    addrs: Vec<String>,
    /// The signatures (2.2), in the text.
    sigs: Vec<Vec<u8>>,
}

/// The index of `x` in `v`, added if it is not there.
fn intern<T: PartialEq>(v: &mut Vec<T>, x: T) -> usize {
    v.iter().position(|y| *y == x).unwrap_or_else(|| {
        v.push(x);
        v.len() - 1
    })
}

impl UserPool {
    /// The signature's label, or 0 where every argument is a longword or an
    /// address, and then the count, else 0 (2).
    fn sig(&mut self, h: &Heading) -> (String, usize) {
        if h.args.iter().all(|&a| a == 1) {
            return ("0".into(), h.count);
        }
        let i = intern(&mut self.sigs, h.args.clone());
        (local(format!("l_dpc.sig.{i}")), 0)
    }

    /// A cell's 16 bytes (3.1, 3.2).
    fn cell(&mut self, h: &Heading, code: &str, routine: &str) -> String {
        let (sig, count) = self.sig(h);
        format!(
            "\t.word\t{code}\n\t.word\t{routine}\n\t.word\t{sig}\n\t.hword\t{}, {count}\n",
            h.result
        )
    }

    /// The label of the cell that holds the address `target`.
    fn addr(&mut self, target: String) -> String {
        local(format!("l_dpc.addr.{}", intern(&mut self.addrs, target)))
    }

    /// The descriptors and cells, at the unit's end.
    fn text(&mut self, module: &Module) -> String {
        let mut data = String::new();
        let mut nested = String::new();
        for f in &module.functions {
            if !f.global && !self.taken.contains(&f.symbol) {
                continue;
            }
            let h = f.heading.clone().unwrap_or_default();
            let (sig, count) = self.sig(&h);
            let name = sym(&f.symbol);
            if f.global {
                let _ = writeln!(data, "\t.globl\t{name}");
            }
            let _ = writeln!(data, "\t.type\t{name}, %function\n{name}:");
            let _ = writeln!(data, "\t.hword\t0xa31f, {}", h.result);
            // A nested routine that takes its static link: its descriptor
            // is only ever copied into a frame, the link after it
            // (`dpc_target::NestedPointer::Descriptor`), and x16 holds the
            // copy's address when it is called (3.4).
            let entry = match &f.nesting {
                Some(n) if n.link == StaticLink::Passed => {
                    let l = local(format!("l_dpc.nested.{}", nested.lines().count() / 3));
                    let _ = writeln!(nested, "{l}:\n\tldr\tw15, [x16, #16]\n\tb\t{}", code_sym(&f.symbol));
                    l
                }
                _ => code_sym(&f.symbol),
            };
            let _ = writeln!(data, "\t.word\t{entry}");
            let _ = writeln!(data, "\t.word\t{sig}\n\t.hword\t0, {count}");
        }
        for (i, h) in self.types.clone().iter().enumerate() {
            let _ = writeln!(data, "{}:", local(format!("l_dpc.type.{i}")));
            data.push_str(&self.cell(h, "0", "0"));
        }
        for (i, a) in self.addrs.iter().enumerate() {
            let _ = writeln!(data, "{}:\n\t.word\t{a}", local(format!("l_dpc.addr.{i}")));
        }
        let mut calls = String::new();
        for (i, (name, h)) in self.calls.clone().iter().enumerate() {
            let _ = writeln!(calls, "{}:", local(format!("l_dpc.call.{i}")));
            calls.push_str(&self.cell(h, &format!("{CALL_CELL:#x}"), &sym(name)));
        }
        let mut out = String::new();
        if !data.is_empty() {
            let _ = write!(out, "\n\t.section\t\".data\",\"aw\",@progbits\n\t.p2align\t2\n{data}");
        }
        if !calls.is_empty() {
            let _ = write!(out, "\n\t.section\t\".cells\",\"aw\",@progbits\n\t.p2align\t2\n{calls}");
        }
        if !nested.is_empty() {
            let _ = write!(out, "\n\t.text\n\t.p2align\t2\n{nested}");
        }
        if !self.sigs.is_empty() {
            out.push_str("\n\t.text\n");
            for (i, s) in self.sigs.iter().enumerate() {
                let _ = writeln!(out, "{}:", local(format!("l_dpc.sig.{i}")));
                let mut s = s.clone();
                s.push(0);
                emit_bytes(&mut out, &s);
            }
        }
        out
    }
}

/// The kernel's page (../source docs/sau31-native-format.md, 8): a call
/// through a cell, and one through a routine pointer.
const CALL_CELL: u32 = 0x3C3F_F020;
const CALL_POINTER: u32 = 0x3C3F_F040;
/// The page's counters: for a longword, a word and a byte 0x100 apart, the
/// operations ([`Change`]) 0x20.
const COUNTERS: u32 = 0x3C3F_F100;

/// A change of an object in memory by one of the page's counters: x0 the
/// object's address, w1 the operand.  They change x3, x4, x16, x17, x30 and
/// the condition codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    Add,
    /// The bits of the operand cleared.
    Clear,
    Set,
    Flip,
}

/// What an assignment of `value` to the object at `addr`, `n` bytes long,
/// does to it, when it is a sum, a difference or a bit operation of the
/// object itself: the counter and its operand.  Only the operand's low `n`
/// bytes count, so conversions that keep them are looked through.
fn change_of(addr: &Addr, value: &Expr, n: u32) -> Option<(Change, Expr)> {
    let whole = |e: &Expr| nbytes(e.ty()) >= n;
    let this = |e: &Expr| {
        let mut e = e;
        while let (Expr::Convert { value, .. }, true) = (e, whole(e)) {
            e = value;
        }
        matches!(e, Expr::Load { addr: a, ty } if a == addr && nbytes(*ty) == n)
    };
    if !whole(value) {
        return None;
    }
    let not = |e: &Expr| match e {
        Expr::Const { value, ty } => Expr::Const { value: !value, ty: *ty },
        e => Expr::Unary { op: UnOp::Not, operand: Box::new(e.clone()), ty: e.ty() },
    };
    match value {
        Expr::Convert { value, .. } => change_of(addr, value, n),
        Expr::Unary { op: UnOp::Not, operand, ty } if this(operand) => {
            Some((Change::Flip, Expr::Const { value: -1, ty: *ty }))
        }
        Expr::SetOp { op, lhs, rhs, .. } => {
            let (l, r) = (this(lhs), this(rhs));
            match op {
                SetOp::Union if l => Some((Change::Set, (**rhs).clone())),
                SetOp::Union if r => Some((Change::Set, (**lhs).clone())),
                SetOp::Diff if l => Some((Change::Clear, (**rhs).clone())),
                SetOp::Inter if l => Some((Change::Clear, not(rhs))),
                SetOp::Inter if r => Some((Change::Clear, not(lhs))),
                _ => None,
            }
        }
        Expr::Binary { op, lhs, rhs, ty } => {
            let (l, r) = (this(lhs), this(rhs));
            let bin = |op, a: Expr, b: &Expr| Expr::Binary {
                op,
                lhs: Box::new(a),
                rhs: Box::new(b.clone()),
                ty: *ty,
            };
            let zero = Expr::Const { value: 0, ty: *ty };
            match op {
                BinOp::Add if l => Some((Change::Add, (**rhs).clone())),
                BinOp::Add if r => Some((Change::Add, (**lhs).clone())),
                BinOp::Sub if l => Some((Change::Add, bin(BinOp::Sub, zero, rhs))),
                BinOp::Or if l => Some((Change::Set, (**rhs).clone())),
                BinOp::Or if r => Some((Change::Set, (**lhs).clone())),
                BinOp::And if l => Some((Change::Clear, not(rhs))),
                BinOp::And if r => Some((Change::Clear, not(lhs))),
                BinOp::Xor if l => Some((Change::Flip, (**rhs).clone())),
                BinOp::Xor if r => Some((Change::Flip, (**lhs).clone())),
                // `x + a - b`: the object first, then the rest of a sum.
                BinOp::Add | BinOp::Sub => match change_of(addr, lhs, n)? {
                    (Change::Add, d) if nbytes(d.ty()) == nbytes(*ty) => {
                        Some((Change::Add, bin(*op, d, rhs)))
                    }
                    _ => None,
                },
                _ => None,
            }
        }
        _ => None,
    }
}

/// Whether the change of the object at `addr`, `n` bytes long, is made on
/// the kernel's page: in user code, where processes share memory and one
/// may be switched in between the load and the store (../source
/// docs/sau31-native-user.md, 3.2; on the m68k it is one instruction), of a
/// volatile object (ref 3.15.1).  Not a device's; and not where the object
/// is named by a call, which is made as often as it is written.
fn on_page(addr: &Addr, n: u32) -> bool {
    user()
        && n <= 4
        && matches!(addr, Addr::Volatile { access, .. } if !access.device)
        && !dpc_ir::constprop::has_call(&Expr::AddrOf(addr.clone()))
}

/// The heading of call `c` where the lowering gives none (a run-time
/// routine's): from its arguments, the result in the data register.
fn call_heading(c: &Call) -> Heading {
    if let Some(h) = c.abi.as_ref().and_then(|a| a.heading.clone()) {
        return h;
    }
    let args: Vec<u8> = c
        .args
        .iter()
        .map(|a| match a {
            Arg::Value { value, .. } => {
                let t = value.ty();
                let signed = u8::from(t.sign == Sign::Signed);
                match nbytes(t) {
                    1 => 5 - signed,
                    2 => 3 - signed,
                    _ => 1,
                }
            }
            _ => 1,
        })
        .collect();
    Heading {
        result: 1,
        count: args.len(),
        args,
    }
}

impl Pool {
    fn label(&mut self, c: &PoolConst) -> String {
        let i = match self.cells.iter().position(|(s, x)| *s == self.section && x == c) {
            Some(i) => i,
            None => {
                self.cells.push((self.section.clone(), c.clone()));
                self.cells.len() - 1
            }
        };
        local(format!("l_dpc.const.{i}"))
    }
}

/// Compile `module` to Mach-O aarch64 assembly.
pub fn emit(module: &Module, source_name: &str, opts: &Options) -> Result<String, Vec<Diagnostic>> {
    ELF.with(|e| e.set(opts.os == crate::Os::DomainOs));
    USER.with(|u| u.set(opts.user));
    M68K_DATA.with(|m| m.set(opts.m68k_data));
    FIXUPS.with(|n| n.set(0));
    ABNORMAL.with(|a| a.borrow_mut().clone_from(&opts.abnormal));
    let elf = elf();
    let mut out = format!("// generated by dpc from {source_name}\n");
    let mut errors = Vec::new();
    // Ref 5.2, p. 5-4: "Internal routines can only be called by routines
    // within the same compilation unit".
    for (name, span) in &module.outside_internal_calls {
        errors.push(Diagnostic::error(
            *span,
            format!("`{name}` is internal to another compilation unit (ref 5.2, p. 5-4)"),
        ));
    }
    let data_labels: HashMap<String, String> = module
        .data
        .iter()
        .enumerate()
        .map(|(i, a)| (a.section.clone(), local(format!("l_dpc.data.{i}"))))
        .collect();
    // For the addresses in initial values too, so also in a module with no
    // routines.
    DATA_LABELS.with(|m| *m.borrow_mut() = data_labels.clone());
    let mut pool = Pool::default();
    if user() {
        pool.user.own = module.functions.iter().map(|f| (f.symbol.clone(), f.global)).collect();
        // Routines' addresses among the initial values.
        for i in module.data.iter().chain(&module.overlays).flat_map(|a| &a.init) {
            if let InitValue::Address(InitAddr::Symbol { name, .. }) = &i.value {
                if pool.user.own.get(name) == Some(&false) {
                    pool.user.taken.insert(name.clone());
                }
            }
        }
    }
    let dbg = opts.debug.as_ref();
    let mut subprograms = Vec::new();
    out.push_str(if elf {
        "\t.text\n"
    } else {
        "\t.section\t__TEXT,__text,regular,pure_instructions\n"
    });
    if let Some(d) = dbg {
        d.file_directives(&mut out);
        out.push_str("Ldpc_text_begin:\n");
    }
    // Domain/OS: the m68k's section names, for the kernel's linker script
    // (bead domain-pascal-zsd9).
    let mut section = "\t.text\n".to_string();
    for (i, f) in module.functions.iter().enumerate() {
        if elf {
            let s = code_directive(&code_section_name(&module.name, &f.code_section));
            if s != section {
                let _ = write!(out, "\n{s}");
                section.clone_from(&s);
            }
            pool.section = s;
        }
        let mut g = FnGen::new(f, i, &data_labels, &mut pool);
        g.dbg = dbg;
        match g.function() {
            Ok(text) => out.push_str(&text),
            Err(d) => errors.push(d),
        }
        if let Some(d) = dbg {
            let (file, line, _) = d.locate(f.span);
            subprograms.push(Subprogram {
                name: f.symbol.clone(),
                begin: format!("L{i}_begin"),
                end: format!("L{i}_end"),
                global: f.global,
                decl: (file, line),
            });
        }
    }
    if let Some(main) = &opts.main {
        out.push_str("\n\t.globl\t_main\n\t.p2align\t2\n_main:\n");
        // `-g`: the stub takes the program heading's line.
        let heading = module.functions.iter().find(|f| &f.symbol == main);
        if let (Some(d), Some(f)) = (dbg, heading) {
            let (file, line, col) = d.locate(f.span);
            let _ = writeln!(out, "Lmain_begin:\n\t.loc\t{file} {line} {col}");
            subprograms.push(Subprogram {
                name: "main".into(),
                begin: "Lmain_begin".into(),
                end: "Lmain_end".into(),
                global: true,
                decl: (file, line),
            });
        }
        out.push_str("\tstp\tx29, x30, [sp, #-16]!\n\tmov\tx29, sp\n");
        let _ = writeln!(out, "\tbl\t{}", sym(main));
        out.push_str("\tmov\tw0, #0\n\tldp\tx29, x30, [sp], #16\n\tret\n");
        if dbg.is_some() && heading.is_some() {
            out.push_str("Lmain_end:\n");
        }
    }
    if dbg.is_some() {
        out.push_str("Ldpc_text_end:\n");
    }
    for (i, a) in module.data.iter().enumerate() {
        let mut name = data_section_name(&module.name, &a.section, !a.init.is_empty());
        if a.section != DEFAULT_DATA_SECTION {
            let at = name.len() - a.section.len();
            let sect = section_case(name.split_off(at));
            name.push_str(&sect);
        }
        let _ = writeln!(out, "\n{}\n\t.p2align\t3", data_directive(&name, a));
        let _ = writeln!(out, "{}:", local(format!("l_dpc.data.{i}")));
        data_block(&mut out, a);
    }
    for a in &module.overlays {
        // Ref 3.14, p. 3-52: an overlay section is shared by name, like a
        // FORTRAN common block.  A unit that initialises or `define`s part
        // of it defines it; the others name it as a common symbol.
        let name = sym(&overlay_symbol(&a.section));
        if a.init.is_empty() && a.globals.is_empty() {
            // The alignment: a power of two's exponent on Mach-O, bytes
            // on ELF.
            let align = if elf { 8 } else { 3 };
            let _ = writeln!(out, "\n\t.comm\t{name}, {}, {align}", a.size.max(1));
        } else {
            let prefix = if a.init.is_empty() { ".bss" } else { ".data" };
            let sect = format!("{prefix}.overlay.{}", section_case(overlay_symbol(&a.section)));
            let _ = writeln!(out, "\n{}\n\t.p2align\t3", data_directive(&sect, a));
            let _ = writeln!(out, "\t.globl\t{name}\n{name}:");
            data_block(&mut out, a);
        }
    }
    if !pool.cells.is_empty() {
        if !elf {
            out.push_str("\n\t.section\t__DATA,__const\n");
        }
        // User code: no address in the text (4.5), so those cells are data.
        let data = "\t.section\t\".data\",\"aw\",@progbits\n".to_string();
        if user() {
            for (s, c) in &mut pool.cells {
                if c.symbol.is_some() {
                    s.clone_from(&data);
                }
            }
        }
        // The start-up code writes the cells of addresses.
        if m68k_data() {
            for (s, c) in &mut pool.cells {
                let k = if c.symbol.is_some() { "data" } else { "const" };
                *s = format!("\t.section\t__DATA,__{k}\n");
            }
        }
        let mut section = "";
        for (i, (s, c)) in pool.cells.iter().enumerate() {
            if s != section {
                let _ = write!(out, "\n{s}");
                section = s;
            }
            let _ = writeln!(out, "\t.p2align\t3\n{}:", local(format!("l_dpc.const.{i}")));
            match &c.symbol {
                Some((name, off)) => {
                    address_cell(&mut out, &format!("{}{:+}", sym(name), off));
                }
                None => emit_bytes(&mut out, &c.bytes),
            }
        }
    }
    if user() {
        let text = pool.user.text(module);
        out.push_str(&text);
    }
    if m68k_data() {
        fixup_list(&mut out);
    }
    if let Some(d) = dbg {
        d.sections(&mut out, &subprograms, "Ldpc_text_begin", "Ldpc_text_end");
    }
    if errors.is_empty() {
        Ok(out)
    } else {
        Err(errors)
    }
}

/// `.byte` lines for `b`.
fn emit_bytes(out: &mut String, b: &[u8]) {
    for chunk in b.chunks(16) {
        let s: Vec<String> = chunk.iter().map(|x| format!("0x{x:02x}")).collect();
        let _ = writeln!(out, "\t.byte\t{}", s.join(","));
    }
}

/// The directive for a relocated address ([`ptr_bytes`]).
fn address_directive() -> &'static str {
    if ptr_bytes() == 4 {
        ".word"
    } else {
        ".quad"
    }
}

/// A cell that holds the address `target`.  With the m68k's data model
/// ([`m68k_data`]) the assembler cannot make one: the cell holds the
/// distance from itself, and the start-up code (runtime/aarch64) makes the
/// pointer of it, from the list [`fixup_list`] writes.
fn address_cell(out: &mut String, target: &str) {
    if !m68k_data() {
        let _ = writeln!(out, "\t{}\t{target}", address_directive());
        return;
    }
    let i = FIXUPS.with(|n| n.replace(n.get() + 1));
    let _ = writeln!(out, "l_dpc.fix.{i}:\n\t.long\t{target}-l_dpc.fix.{i}");
}

/// The list of the unit's [`address_cell`]s, each entry the cell's distance
/// from the entry; and a reference that has the start-up code linked.
fn fixup_list(out: &mut String) {
    out.push_str("\n\t.section\t__DATA,__data\n\t.p2align\t3\n\t.quad\t_dpc_m68k_data_start\n");
    let n = FIXUPS.with(|n| n.get());
    if n > 0 {
        out.push_str("\n\t.section\t__DATA,__dpc_fix\n\t.p2align\t2\n");
    }
    for i in 0..n {
        let _ = writeln!(out, "l_dpc.at.{i}:\n\t.long\tl_dpc.fix.{i}-l_dpc.at.{i}");
    }
}

/// The directive for code section `name` (Domain/OS).
fn code_directive(name: &str) -> String {
    if name == DEFAULT_CODE_SECTION {
        "\t.text\n".into()
    } else {
        format!("\t.section\t\"{name}\",\"ax\",@progbits\n")
    }
}

/// The directive for the section of data block `a`: `name` for Domain/OS,
/// without contents when `a` has no initial values.
fn data_directive(name: &str, a: &DataArea) -> String {
    if !elf() {
        return "\t.section\t__DATA,__data".into();
    }
    let kind = if a.init.is_empty() { "@nobits" } else { "@progbits" };
    format!("\t.section\t\"{name}\",\"aw\",{kind}")
}

/// The contents of data area `a`: its initial values over zeros, its
/// exported variables' labels at their offsets, and its addresses as
/// relocated `.quad`s or `.word`s ([`address_directive`]).
fn data_block(out: &mut String, a: &DataArea) {
    let size = a.size as usize;
    let mut bytes = vec![0u8; size];
    let mut addrs: Vec<(usize, InitAddr)> = Vec::new();
    for init in &a.init {
        let at = init.offset as usize;
        let ptr = ptr_bytes() as usize;
        let n = init.value.size(ptr_bytes()) as usize;
        addrs.retain(|(o, _)| o + ptr <= at || *o >= at + n);
        match &init.value {
            InitValue::Int { size, value } => {
                let n = *size as usize;
                if be() {
                    // Big-endian (Domain/OS): the low-order bytes last.
                    let be = value.to_be_bytes();
                    bytes[at..at + n].copy_from_slice(&be[be.len() - n..]);
                } else {
                    let le = value.to_le_bytes();
                    bytes[at..at + n].copy_from_slice(&le[..n]);
                }
            }
            InitValue::Bytes(b) => bytes[at..at + b.len()].copy_from_slice(b),
            InitValue::Address(x) => {
                bytes[at..at + ptr].fill(0);
                addrs.push((at, x.clone()));
            }
            InitValue::Bits { bit, width, value } => {
                // Bit 0 is the most significant bit of the first byte (ref
                // 3.10.7): the language's byte image.
                for j in 0..*width {
                    let pos = (bit + j) as usize;
                    let mask = 0x80u8 >> (pos % 8);
                    if (value >> (width - 1 - j)) & 1 != 0 {
                        bytes[at + pos / 8] |= mask;
                    } else {
                        bytes[at + pos / 8] &= !mask;
                    }
                }
            }
        }
    }
    let mut labels: Vec<(usize, &str)> =
        a.globals.iter().map(|(n, o)| (*o as usize, n.as_str())).collect();
    labels.sort();
    for (_, n) in &labels {
        let _ = writeln!(out, "\t.globl\t{}", sym(n));
    }
    addrs.sort_by_key(|(o, _)| *o);
    let mut pos = 0usize;
    let mut li = 0usize;
    let mut ai = 0usize;
    while pos < size || li < labels.len() {
        while li < labels.len() && labels[li].0 <= pos {
            let _ = writeln!(out, "{}:", sym(labels[li].1));
            li += 1;
        }
        if pos >= size {
            break;
        }
        if ai < addrs.len() && addrs[ai].0 == pos {
            let target = match &addrs[ai].1 {
                InitAddr::Symbol { name, offset } => format!("{}{:+}", sym(name), offset),
                InitAddr::Static { section, offset } => {
                    format!("{}{:+}", data_label_of(section), offset)
                }
            };
            address_cell(out, &target);
            pos += ptr_bytes() as usize;
            ai += 1;
            continue;
        }
        // The run up to the next label or address.
        let next = [
            labels.get(li).map(|l| l.0),
            addrs.get(ai).map(|a| a.0),
            Some(size),
        ]
        .into_iter()
        .flatten()
        .filter(|&o| o > pos)
        .min()
        .unwrap_or(size);
        let run = &bytes[pos..next];
        if run.iter().all(|&b| b == 0) {
            let _ = writeln!(out, "\t.space\t{}", run.len());
        } else {
            emit_bytes(out, run);
        }
        pos = next;
    }
}

/// The label of the unit's data area of `section`, as [`emit`] names it.
/// An address in an initial value names its own unit's area, which
/// [`emit`] numbers in [`Module::data`] order; the block is found by name
/// through a per-module table there, so this is only used for areas
/// emitted under the same numbering.
fn data_label_of(section: &str) -> String {
    DATA_LABELS.with(|m| {
        m.borrow()
            .get(section)
            .cloned()
            .unwrap_or_else(|| local(format!("l_dpc.data.{section}")))
    })
}

thread_local! {
    static DATA_LABELS: std::cell::RefCell<HashMap<String, String>> =
        std::cell::RefCell::new(HashMap::new());
}

/// One routine's code generation.
struct FnGen<'a> {
    f: &'a Function,
    idx: usize,
    data_labels: &'a HashMap<String, String>,
    pool: &'a mut Pool,
    code: Vec<String>,
    /// How many references to volatile objects the code has so far.
    volatiles: usize,
    depth: usize,
    max_depth: usize,
    /// Rotated evaluation-stack values' frame slots used ([`Self::push`]).
    max_spill: usize,
    labels: usize,
    /// The innermost loops: (the `next` target, the `exit` target).
    loops: Vec<(String, String)>,
    /// The real frame slot of each `with` temporary (pseudo offset).
    with_slots: HashMap<i32, i64>,
    /// The frame slot holding this routine's static link (nested routines).
    link_home: i64,
    /// The offset of the area of locals beyond the frame (`big_locals`).
    big_base: i64,
    /// Bytes below x29 before the register saves.
    save_base: i64,
    /// The routine calls one that may come back twice
    /// ([`is_abnormal_call`]).
    calls_abnormal: bool,
    /// The places kept for calls that may come back twice, 8 bytes each,
    /// below everything else in the frame ([`Self::keep`]).
    kept: usize,
    /// A program's jumping code for a plain `and`/`or` with a call, and
    /// Rev 8.7.127 ([`dpc_ir::plain`]); `whole`: the next condition is one
    /// whose `and`/`or` is a value under 8.7.127.
    early: bool,
    rev_8_7_127: bool,
    whole: bool,
    /// The calls that may come back twice so far.
    twice: usize,
    /// The `for` loops around the statement: the first entries of the
    /// evaluation stack are their counts.
    counts: usize,
    /// The bytes of the stack areas of the calls whose arguments are being
    /// formed: what lies between SP and the frame.
    open: i64,
    /// A C library function was called ([`c_sym`]) that user code has no
    /// name for: `pow`.
    library: bool,
    ret: String,
    span: Span,
    /// `-g`: the source files, for `.loc` ([`crate::dwarf`]).
    dbg: Option<&'a LineInfo>,
    /// The position of the last `.loc` written.
    last_loc: Option<Loc>,
    /// The next `.loc` is the first of the routine's body: it carries
    /// `prologue_end`, where a breakpoint on the routine goes.
    prologue_end: bool,
}

impl<'a> FnGen<'a> {
    fn new(
        f: &'a Function,
        idx: usize,
        data_labels: &'a HashMap<String, String>,
        pool: &'a mut Pool,
    ) -> FnGen<'a> {
        let wbase = round(f.frame_size as i64, 8);
        let with_slots = f
            .with_temps
            .iter()
            .enumerate()
            .map(|(k, &o)| (o, -(wbase + 8 * (k as i64 + 1))))
            .collect();
        // The homes of the real parameters that arrive in floating point
        // registers are frame objects of `dpc-sema`'s.
        let nwith = f.with_temps.len() as i64;
        let link_abs = wbase + 8 * (nwith + 1);
        // A record result that goes back in registers is kept in the
        // routine's own frame, below the link slot, 16 bytes or more so
        // that whole registers load from it ([`Self::load_result_regs`]).
        let rbuf = match f.hidden_result {
            Some(h) if result_in_regs(h) => round(h.size.max(16) as i64, 16),
            _ => 0,
        };
        let link_abs = link_abs + rbuf;
        let big = round(f.big_bytes as i64, 16);
        FnGen {
            f,
            idx,
            data_labels,
            pool,
            code: Vec::new(),
            volatiles: 0,
            depth: 0,
            max_depth: 0,
            max_spill: 0,
            labels: 0,
            loops: Vec::new(),
            with_slots,
            link_home: -link_abs,
            big_base: -(link_abs + big),
            save_base: link_abs + big,
            calls_abnormal: false,
            kept: 0,
            early: f.in_program || f.compiler_revision.as_deref() == Some("8.7.127"),
            rev_8_7_127: f.compiler_revision.as_deref() == Some("8.7.127"),
            whole: false,
            twice: 0,
            counts: 0,
            open: 0,
            library: false,
            ret: local(format!("L{idx}_ret")),
            span: f.span,
            dbg: None,
            last_loc: None,
            prologue_end: false,
        }
    }

    // ---- output helpers ----

    fn e(&mut self, s: impl Into<String>) {
        self.code.push(format!("\t{}", s.into()));
    }

    fn label(&mut self, l: &str) {
        self.code.push(format!("{l}:"));
    }

    /// `-g`: a `.loc` for the code that follows, at `span`'s start, unless
    /// the last one was there already.
    fn loc(&mut self, span: Span) {
        if let Some(d) = self.dbg {
            self.loc_at(d.locate(span), "");
        }
    }

    fn loc_at(&mut self, at: Loc, flags: &str) {
        if self.last_loc == Some(at) {
            return;
        }
        self.last_loc = Some(at);
        let mut flags = flags.to_string();
        if std::mem::take(&mut self.prologue_end) {
            flags.push_str(" prologue_end");
        }
        let (file, line, col) = at;
        self.code.push(format!("\t.loc\t{file} {line} {col}{flags}"));
    }

    fn new_label(&mut self) -> String {
        self.labels += 1;
        local(format!("L{}_{}", self.idx, self.labels))
    }

    /// A new entry of the evaluation stack.  Past ten entries the stack
    /// rotates (bead domain-pascal-y6oz): entry k takes entry k-10's
    /// register, whose value goes to a frame slot of entry k's first
    /// ([`Self::spill_off`]) and comes back when entry k is popped.  The
    /// slot is in the frame, not pushed, so that `sp` stays where a call's
    /// stack arguments were placed.  Every use takes the top few entries
    /// (an operator's two, a call's register arguments: [`Self::call`]
    /// stages them when there are ten or more), which stay in distinct
    /// registers.
    fn push(&mut self) -> Res<R> {
        let n = EVAL.len();
        let r = R(EVAL[self.depth % n]);
        if self.depth >= n {
            let m = self.depth - n;
            let off = self.spill_off(m);
            self.raw_op("str", &r.x(), "x29", off, 8);
            self.max_spill = self.max_spill.max(m + 1);
        }
        self.depth += 1;
        self.max_depth = self.max_depth.max(self.depth.min(n));
        Ok(r)
    }

    fn pop(&mut self, r: R) {
        let n = EVAL.len();
        self.depth -= 1;
        debug_assert_eq!(R(EVAL[self.depth % n]), r, "evaluation stack out of order");
        if self.depth >= n {
            let off = self.spill_off(self.depth - n);
            self.raw_op("ldr", &r.x(), "x29", off, 8);
        }
    }

    /// A new place in the frame that nothing else uses (bead
    /// domain-pascal-l8rpl): what a routine needs after a call that may
    /// come back a second time, when everything else that was not in the
    /// frame, and what lay below it, may have been written over.
    fn new_kept(&mut self) -> usize {
        self.kept += 1;
        self.kept - 1
    }

    /// `op` (`str` or `ldr`) of the 64-bit `reg` and the place `slot` of
    /// [`Self::new_kept`].  Uses x16.
    fn keep(&mut self, op: &str, reg: &str, slot: usize) {
        self.e(format!("{KEEP}\t{op}\t{reg}\t{slot}"));
    }

    /// The frame slot of the evaluation stack's entry 10 + `m`'s rotated
    /// value: below the register saves' area, which holds ten at most.
    fn spill_off(&self, m: usize) -> i64 {
        -(self.save_base + 8 * EVAL.len() as i64 + 8 * (m as i64 + 1))
    }

    fn free(&mut self, av: Av) {
        if let Base::Reg(r) = av.base {
            self.pop(r);
        }
    }

    /// `reg := v` (a 32-bit view keeps the low 32 bits).
    fn mov_imm(&mut self, reg: &str, v: i64, wide: bool) {
        let n = if wide { 4 } else { 2 };
        let bits = if wide { v as u64 } else { v as u32 as u64 };
        let chunks: Vec<u16> = (0..n).map(|i| (bits >> (16 * i)) as u16).collect();
        let ones = chunks.iter().filter(|&&c| c == 0xffff).count();
        let zeros = chunks.iter().filter(|&&c| c == 0).count();
        if zeros == n {
            self.e(format!("mov\t{reg}, #0"));
            return;
        }
        if ones > zeros {
            let first = chunks.iter().position(|&c| c != 0xffff).unwrap_or(0);
            self.e(format!(
                "movn\t{reg}, #{}, lsl #{}",
                !chunks[first],
                16 * first
            ));
            for (i, &c) in chunks.iter().enumerate() {
                if i != first && c != 0xffff {
                    self.e(format!("movk\t{reg}, #{c}, lsl #{}", 16 * i));
                }
            }
        } else {
            let first = chunks.iter().position(|&c| c != 0).unwrap();
            self.e(format!("movz\t{reg}, #{}, lsl #{}", chunks[first], 16 * first));
            for (i, &c) in chunks.iter().enumerate() {
                if i != first && c != 0 {
                    self.e(format!("movk\t{reg}, #{c}, lsl #{}", 16 * i));
                }
            }
        }
    }

    /// `dst := src + imm` (64-bit; scratch x16 for a large immediate).
    fn add_imm(&mut self, dst: &str, src: &str, imm: i64) {
        if imm == 0 {
            if dst != src {
                self.e(format!("mov\t{dst}, {src}"));
            }
        } else if (0..4096).contains(&imm) {
            self.e(format!("add\t{dst}, {src}, #{imm}"));
        } else if (-4095..0).contains(&imm) {
            self.e(format!("sub\t{dst}, {src}, #{}", -imm));
        } else {
            self.mov_imm("x16", imm, true);
            self.e(format!("add\t{dst}, {src}, x16"));
        }
    }

    /// A load or store `op reg, [base, #off]` of `size` bytes, with the
    /// displacement made legal (scratch x16), `base` a frame or stack
    /// pointer (16-aligned).
    fn mem_op(&mut self, op: &str, reg: &str, base: &str, off: i64, size: u32) {
        self.mem_op_al(op, reg, base, off, size, 16);
    }

    /// [`Self::mem_op`] for a base whose address is known to be aligned to
    /// `align`: where alignment is strict ([`strict`]) and `base + off` is
    /// not known to be aligned to `size`, the access is made in pieces of
    /// the alignment it has ([`Self::split_mem`]).
    ///
    /// With the m68k's data model ([`m68k_data`]) the value is turned round,
    /// after a load in its register, before a store in x17.
    fn mem_op_al(&mut self, op: &str, reg: &str, base: &str, off: i64, size: u32, align: u32) {
        if !m68k_data() || size == 1 || reg == "xzr" || reg == "wzr" {
            return self.op_al(op, reg, base, off, size, align);
        }
        if op.starts_with("ld") {
            let signed = op == "ldrsh";
            self.op_al(if signed { "ldrh" } else { op }, reg, base, off, size, align);
            match size {
                2 if signed => {
                    self.e(format!("rev\t{0}, {0}", w_of(reg)));
                    self.e(format!("asr\t{0}, {0}, #16", w_of(reg)));
                }
                2 => self.e(format!("rev16\t{0}, {0}", w_of(reg))),
                _ => self.e(format!("rev\t{reg}, {reg}")),
            }
        } else {
            let t = if size == 8 { "x17" } else { "w17" };
            self.e(format!("{}\t{t}, {reg}", if size == 2 { "rev16" } else { "rev" }));
            self.op_al(op, t, base, off, size, align);
        }
    }

    /// [`Self::mem_op`] of what only this routine sees, in the machine's
    /// own order.
    fn raw_op(&mut self, op: &str, reg: &str, base: &str, off: i64, size: u32) {
        self.op_al(op, reg, base, off, size, 16);
    }

    fn op_al(&mut self, op: &str, reg: &str, base: &str, off: i64, size: u32, align: u32) {
        let a = eff_align(align, off);
        if strict() && size > 1 && a < size {
            self.split_mem(op, reg, base, off, size, a);
            return;
        }
        let s = size as i64;
        if off >= 0 && off % s == 0 && off / s < 4096 {
            self.e(format!("{op}\t{reg}, [{base}, #{off}]"));
        } else if (-256..256).contains(&off) {
            let u = match op {
                "ldr" => "ldur",
                "ldrb" => "ldurb",
                "ldrh" => "ldurh",
                "ldrsb" => "ldursb",
                "ldrsh" => "ldursh",
                "str" => "stur",
                "strb" => "sturb",
                "strh" => "sturh",
                _ => unreachable!("{op}"),
            };
            self.e(format!("{u}\t{reg}, [{base}, #{off}]"));
        } else {
            self.mov_imm("x16", off, true);
            self.e(format!("{op}\t{reg}, [{base}, x16]"));
        }
    }

    /// A load or store of `size` bytes at `base + off` in pieces of `piece`
    /// bytes, big-endian (the first piece the most significant), for a
    /// strictly aligned target ([`strict`]).  The address is formed in x16
    /// first (so `reg` may be the base); a later piece goes through x17.
    /// A load combines the pieces with `orr ..., lsl`, a signed one
    /// extended at the end; a store shifts each piece down.
    fn split_mem(&mut self, op: &str, reg: &str, base: &str, off: i64, size: u32, piece: u32) {
        let piece = piece.clamp(1, 4);
        let n = size / piece;
        self.add_imm("x16", base, off);
        let pop = |load: bool| match (piece, load) {
            (1, true) => "ldrb",
            (2, true) => "ldrh",
            (_, true) => "ldr",
            (1, false) => "strb",
            (2, false) => "strh",
            (_, false) => "str",
        };
        let wide = size == 8;
        let view = |r: &str| if wide { x_of(r) } else { w_of(r) };
        if op.starts_with("ld") {
            let d = view(reg);
            for i in 0..n {
                let at = i * piece;
                if i == 0 {
                    self.e(format!("{}	{}, [x16, #{at}]", pop(true), w_of(reg)));
                } else {
                    self.e(format!("{}	w17, [x16, #{at}]", pop(true)));
                    let t = if wide { "x17" } else { "w17" };
                    self.e(format!("orr	{d}, {t}, {d}, lsl #{}", 8 * piece));
                }
            }
            match op {
                "ldrsh" => self.e(format!("sxth	{0}, {0}", w_of(reg))),
                "ldrsb" => self.e(format!("sxtb	{0}, {0}", w_of(reg))),
                _ => {}
            }
        } else {
            let zero = reg == "wzr" || reg == "xzr";
            for i in 0..n {
                let at = i * piece;
                let shift = 8 * (size - piece * (i + 1));
                let src = if zero {
                    "wzr".to_string()
                } else if shift == 0 {
                    w_of(reg)
                } else {
                    let t = if wide { "x17" } else { "w17" };
                    self.e(format!("lsr	{t}, {}, #{shift}", view(reg)));
                    "w17".to_string()
                };
                self.e(format!("{}	{src}, [x16, #{at}]", pop(false)));
            }
        }
    }

    /// Load the object of type `t` at `av` into `dst`, extended to 32 bits
    /// by `t`'s sign.
    fn load(&mut self, dst: R, av: Av, t: Scalar) {
        let base = av.base_name();
        let (op, reg) = match (nbytes(t), t.sign) {
            (1, Sign::Signed) => ("ldrsb", dst.w()),
            (1, Sign::Unsigned) => ("ldrb", dst.w()),
            (2, Sign::Signed) => ("ldrsh", dst.w()),
            (2, Sign::Unsigned) => ("ldrh", dst.w()),
            (4, _) => ("ldr", dst.w()),
            _ => ("ldr", dst.x()),
        };
        self.mem_op_al(op, &reg, &base, av.off, nbytes(t), av.align);
    }

    /// Store the low `n` bytes of `src` at `av`.
    fn store(&mut self, src: &str, av: Av, n: u32) {
        let base = av.base_name();
        let (op, reg) = match n {
            1 => ("strb", w_of(src)),
            2 => ("strh", w_of(src)),
            4 => ("str", w_of(src)),
            _ => ("str", x_of(src)),
        };
        self.mem_op_al(op, &reg, &base, av.off, n, av.align);
    }

    /// Extend `r`'s 32-bit view to `t`'s canonical form (bytes and words
    /// sign- or zero-extended to 32 bits).
    fn canon(&mut self, r: R, t: Scalar) {
        let w = r.w();
        match (nbytes(t), t.sign) {
            (1, Sign::Signed) => self.e(format!("sxtb\t{w}, {w}")),
            (1, Sign::Unsigned) => self.e(format!("uxtb\t{w}, {w}")),
            (2, Sign::Signed) => self.e(format!("sxth\t{w}, {w}")),
            (2, Sign::Unsigned) => self.e(format!("uxth\t{w}, {w}")),
            _ => {}
        }
    }

    /// Clear the upper half of `r` where addresses are 4 bytes and `t` is:
    /// a longword may become an address ([`ptr_bytes`]), and this one was
    /// formed in the 64-bit view (a shift, a narrowed `integer64`) or came
    /// back from a call (AAPCS64 leaves the upper half of x0 undefined).
    fn clean(&mut self, r: R, t: Scalar) {
        if ptr_bytes() == 4 && nbytes(t) == 4 {
            self.e(format!("mov\t{0}, {0}", r.w()));
        }
    }

    /// Load (`load`) or store the real of `size` bytes in register number
    /// `v` at `base + off`: through x9 where alignment is strict
    /// ([`strict`]; the address is at least even).
    fn fp_mem(&mut self, load: bool, v: u8, base: &str, off: i64, size: u32) {
        let (f, g) = if size == 4 { ("s", "w9") } else { ("d", "x9") };
        if !strict() && !m68k_data() {
            let op = if load { "ldr" } else { "str" };
            self.mem_op(op, &format!("{f}{v}"), base, off, size);
        } else if load {
            self.mem_op_al("ldr", g, base, off, size, ANY_ALIGN);
            self.e(format!("fmov\t{f}{v}, {g}"));
        } else {
            self.e(format!("fmov\t{g}, {f}{v}"));
            self.mem_op_al("str", g, base, off, size, ANY_ALIGN);
        }
    }

    /// The canonical 32- or 64-bit pattern of constant `v` of type `t`.
    fn const_bits(v: i64, t: Scalar) -> i64 {
        match (nbytes(t), t.sign) {
            (1, Sign::Signed) => v as i8 as i32 as u32 as i64,
            (1, Sign::Unsigned) => v as u8 as i64,
            (2, Sign::Signed) => v as i16 as i32 as u32 as i64,
            (2, Sign::Unsigned) => v as u16 as i64,
            (4, _) => v as u32 as i64,
            _ => v,
        }
    }

    /// `x16 := r`'s value of type `t` as a 64-bit integer (extended by its
    /// sign), or into `dst`.
    fn ext64(&mut self, dst: &str, r: R, t: Scalar) {
        if nbytes(t) == 8 {
            self.e(format!("mov\t{dst}, {}", r.x()));
        } else if t.sign == Sign::Signed {
            self.e(format!("sxtw\t{dst}, {}", r.w()));
        } else {
            self.e(format!("mov\t{}, {}", w_of(dst), r.w()));
        }
    }

    // ---- the routine ----

    fn function(&mut self) -> Res<String> {
        let f = self.f;
        // The body first: the prologue needs the registers it used.
        let body = f.body.clone();
        self.prologue_end = true;
        self.stmts(&body)?;
        self.prologue_end = false;
        if user() && self.library {
            return Err(unsupported(f.span, "`**` of reals with --native-user (no routine of that name in ../source's native elements) is"));
        }
        let mut body_code = std::mem::take(&mut self.code);

        let nslots = arg_slots(f);
        // A record result's address has a home of its own before the
        // integer registers' (`dpc-sema`; `Target::native_record_results`).
        let hidden = i64::from(f.hidden_result.is_some());
        let nhome = (nslots as i64).min(8 + hidden);
        // With the m68k's data model the parameters on the stack are read
        // from a copy in this frame, just above the registers' homes (at
        // the offsets they have elsewhere), and the caller's words are
        // `stack_copy` bytes further up: they are never written, since a
        // call of a `variable` routine (ref 5.5.5, p. 5-17) may stop short
        // of them, and what is there is then the caller's own frame.
        let stack_copy = if m68k_data() { round(8 * (nslots as i64 - nhome), 16) } else { 0 };
        let home = round(8 * nhome, 16) + stack_copy;
        // A routine a non-local `goto` reaches saves every callee-saved
        // register it could be handed back: the frames the `goto` leaves
        // do not restore theirs, so this routine's epilogue restores its
        // caller's.
        // One declared `options(abnormal)`, and in user code one that calls
        // such a routine: those and d8-d15, for the same reason
        // (../source docs/sau31-native-format.md, 6.4).
        // The same with the m68k's data model.
        let every = is_abnormal(&f.symbol) || self.calls_abnormal;
        let nsaved = if f.nonlocal_labels.is_empty() && !every {
            // User code: those it still names ([`Tail`]).
            let named = |n: u8| {
                body_code.iter().any(|l| {
                    l.match_indices(&n.to_string()).any(|(i, m)| {
                        i > 0
                            && matches!(l.as_bytes()[i - 1], b'x' | b'w')
                            && !l[i + m.len()..].starts_with(|c: char| c.is_ascii_digit())
                    })
                })
            };
            let mut n = self.max_depth.min(EVAL.len());
            while user() && n > 0 && !named(EVAL[n - 1]) {
                n -= 1;
            }
            if user() { n as i64 } else { self.max_depth as i64 }
        } else {
            EVAL.len() as i64
        };
        let mut total = round(self.save_base + 8 * nsaved, 16);
        if self.max_spill > 0 {
            let spills = self.save_base + 8 * (EVAL.len() + self.max_spill) as i64;
            total = total.max(round(spills, 16));
        }
        // d8-d15, below everything else.
        let fp_saves = (every || ((user() || m68k_data()) && !f.nonlocal_labels.is_empty())).then(|| {
            total += 64;
            total
        });
        let kept_base = total;
        total += round(8 * self.kept as i64, 16);
        for l in &mut body_code {
            if let Some(k) = l.trim_start().strip_prefix(KEEP) {
                let k: Vec<&str> = k.trim_start().split('\t').collect();
                let slot: i64 = k[2].parse().expect("a place's number");
                let own = std::mem::take(&mut self.code);
                self.raw_op(k[0], k[1], "x29", -(kept_base + 8 * (slot + 1)), 8);
                *l = std::mem::replace(&mut self.code, own).join("\n");
            }
            if l.trim() == NLG_SP {
                *l = if total < 4096 {
                    format!("\tsub\tsp, x29, #{total}")
                } else {
                    format!("\tmov\tx16, #{total}\n\tsub\tsp, x29, x16")
                };
            }
        }

        let mut out = String::new();
        let _ = writeln!(out, "\n\t.p2align\t2");
        let name = code_sym(&f.symbol);
        if f.global {
            let _ = writeln!(out, "\t.globl\t{name}");
            if user() {
                let _ = writeln!(out, "\t.hidden\t{name}");
            }
        }
        let _ = writeln!(out, "{name}:");
        if let Some(d) = self.dbg {
            // `-g`: the prologue takes the heading's line.
            let (file, line, col) = d.locate(f.span);
            let _ = writeln!(out, "L{}_begin:\n\t.loc\t{file} {line} {col}", self.idx);
        }
        let mut pro = Vec::new();
        std::mem::swap(&mut self.code, &mut pro);
        // User code: SP moved once where both parts' size fits.
        // x29 stays a multiple of 16: ../source's unwinder relies on it.
        debug_assert!((home + 16) % 16 == 0 && total % 16 == 0);
        let once = user() && total > 0 && total <= 504 && home + 16 + total < 4096;
        if once {
            self.e(format!("sub\tsp, sp, #{}", home + 16 + total));
            self.e(format!("stp\tx29, x30, [sp, #{total}]"));
            self.e(format!("add\tx29, sp, #{total}"));
        } else {
            self.e(format!("sub\tsp, sp, #{}", home + 16));
            self.e("stp\tx29, x30, [sp]");
            self.e("mov\tx29, sp");
        }
        // The record result's address: x8, or the place in this frame of
        // a result that goes back in registers.
        match f.hidden_result {
            Some(h) if result_in_regs(h) => {
                let at = self.link_home + 8;
                self.add_imm("x9", "x29", at);
                self.e("str\tx9, [x29, #16]");
            }
            Some(_) => self.e("str\tx8, [x29, #16]"),
            None => {}
        }
        let nint = nhome - hidden;
        let at = |k: i64| 16 + 8 * (k + hidden);
        let mut k = 0;
        if m68k_data() {
            // Turned round, so that a value is where it is big-endian; and
            // those on the stack, which the caller put there in the
            // machine's order, in this frame's copy (`stack_copy`).
            for k in 0..nint {
                self.mem_op("str", &format!("x{k}"), "x29", at(k), 8);
            }
            k = nint;
            for (o, n) in stack_params(f) {
                let r = if n == 8 { "x9" } else { "w9" };
                let (ld, st) = match n {
                    1 => ("ldrb", "strb"),
                    2 => ("ldrh", "strh"),
                    _ => ("ldr", "str"),
                };
                self.raw_op(ld, r, "x29", o + stack_copy, n);
                self.mem_op(st, r, "x29", o, n);
            }
        }
        while k < nint {
            if k + 1 < nint {
                self.e(format!("stp\tx{}, x{}, [x29, #{}]", k, k + 1, at(k)));
                k += 2;
            } else {
                self.e(format!("str\tx{}, [x29, #{}]", k, at(k)));
                k += 1;
            }
        }
        for &(o, k, bytes) in &f.fp_params {
            let off = self.frame_off(o);
            self.fp_mem(false, k, "x29", off, bytes);
        }
        if !once {
            self.sub_sp(total);
        }
        self.eval_saved(true, nsaved);
        self.fp_saved("stp", fp_saves);
        if let Some(n) = &f.nesting {
            match n.link {
                StaticLink::Passed => {
                    let h = self.link_home;
                    self.mem_op("str", "x15", "x29", h, 8);
                }
                StaticLink::CallerFrame => {
                    self.e("ldr\tx9, [x29]");
                    let h = self.link_home;
                    self.mem_op("str", "x9", "x29", h, 8);
                }
            }
        }
        for &(slot, off) in &f.big_locals {
            let at = self.big_base + off as i64;
            self.add_imm("x9", "x29", at);
            let (r, n) = if ptr_bytes() == 4 { ("w9", 4) } else { ("x9", 8) };
            self.mem_op("str", r, "x29", slot as i64, n);
        }
        for c in &f.param_copies {
            let (r, n) = if ptr_bytes() == 4 { ("w9", 4) } else { ("x9", 8) };
            self.mem_op("ldr", r, "x29", c.slot as i64, n);
            self.follow("x9");
            self.add_imm("x10", "x29", c.copy as i64);
            self.copy_mem("x10", "x9", c.bytes);
        }
        for l in &self.code {
            out.push_str(l);
            out.push('\n');
        }
        for l in &body_code {
            out.push_str(l);
            out.push('\n');
        }
        self.code.clear();
        let ret = self.ret.clone();
        self.label(&ret);
        if let Some(d) = self.dbg {
            // `-g`: the epilogue takes the line of the routine's `end`,
            // when its span reaches one below the heading (a main
            // program's span is its name: its epilogue stays with the
            // last statement).
            let end = d.end_of(f.span);
            if end.1 > d.locate(f.span).1 {
                self.loc_at(end, " epilogue_begin");
            }
        }
        if let (Some(res), Some(slot)) = (f.result, f.result_slot) {
            let av = Av {
                base: Base::Fp,
                off: slot as i64,
                align: 16,
            };
            self.load(R(0), av, res.ty);
        }
        // A record result that goes back in registers, from its place.
        if let Some(h) = f.hidden_result.filter(|&h| result_in_regs(h)) {
            self.e("ldr\tx9, [x29, #16]");
            self.load_result_regs("x9", h);
        }
        // A real result goes back in s0/d0 (Apple's convention).
        match f.real_result {
            Some(4) => self.e("fmov\ts0, w0"),
            Some(_) => self.e("fmov\td0, x0"),
            None => {}
        }
        self.eval_saved(false, nsaved);
        self.fp_saved("ldp", fp_saves);
        self.e("mov\tsp, x29");
        if user() && home + 16 <= 504 {
            self.e(format!("ldp\tx29, x30, [sp], #{}", home + 16));
        } else {
            self.e("ldp\tx29, x30, [sp]");
            self.e(format!("add\tsp, sp, #{}", home + 16));
        }
        self.e("ret");
        if self.dbg.is_some() {
            let end = format!("L{}_end:", self.idx);
            self.code.push(end);
        }
        for l in &self.code {
            out.push_str(l);
            out.push('\n');
        }
        Ok(out)
    }

    /// Save (or restore) the first `n` of [`EVAL`] below `save_base`, in
    /// user code two at a time where `stp` reaches.
    fn eval_saved(&mut self, save: bool, n: i64) {
        let mut j = 0;
        while j < n {
            let off = -(self.save_base + 8 * (j + 1));
            let r = |j: i64| format!("x{}", EVAL[j as usize]);
            if user() && j + 1 < n && off % 8 == 0 && off - 8 >= -512 {
                let op = if save { "stp" } else { "ldp" };
                self.e(format!("{op}\t{}, {}, [x29, #{}]", r(j + 1), r(j), off - 8));
                j += 2;
            } else {
                self.raw_op(if save { "str" } else { "ldr" }, &r(j), "x29", off, 8);
                j += 1;
            }
        }
    }

    fn sub_sp(&mut self, n: i64) {
        if n == 0 {
        } else if n < 4096 {
            self.e(format!("sub\tsp, sp, #{n}"));
        } else {
            self.mov_imm("x16", n, true);
            self.e("sub\tsp, sp, x16");
        }
    }

    /// Copy `n` bytes from the address in `s` to the address in `d` (both
    /// advanced; scratch x11, x12): forward, a longword at a time, as the
    /// m68k's `move.l (An)+,(Am)+` does, so that an overlapping copy gives
    /// what it gives there (tests/exec/small_copies_more.pas, `overlap`).
    fn copy_mem(&mut self, d: &str, s: &str, n: u32) {
        if strict() {
            return self.copy_mem_strict(d, s, n);
        }
        let mut n = n;
        if n > 64 {
            let l = self.new_label();
            self.mov_imm("x12", (n / 4) as i64, true);
            self.label(&l);
            self.e(format!("ldr\tw11, [{s}], #4"));
            self.e(format!("str\tw11, [{d}], #4"));
            self.e("subs\tx12, x12, #1");
            self.e(format!("b.ne\t{l}"));
            n %= 4;
        }
        for (k, ld, st) in [(4, "ldr", "str"), (2, "ldrh", "strh"), (1, "ldrb", "strb")] {
            while n >= k {
                self.e(format!("{ld}\tw11, [{s}], #{k}"));
                self.e(format!("{st}\tw11, [{d}], #{k}"));
                n -= k;
            }
        }
    }

    /// [`Self::copy_mem`] where alignment is strict ([`strict`]): the same
    /// longword, word and byte chunks, read whole before they are written
    /// (an overlapping copy gives what the m68k's gives), each through
    /// byte pieces, since neither address's alignment is known (an array
    /// of char may start at an odd one).
    fn copy_mem_strict(&mut self, d: &str, s: &str, n: u32) {
        let mut n = n;
        let chunk = |me: &mut Self, k: u32| {
            let (ld, st) = match k {
                4 => ("ldr", "str"),
                2 => ("ldrh", "strh"),
                _ => ("ldrb", "strb"),
            };
            me.mem_op_al(ld, "w11", s, 0, k, 1);
            me.mem_op_al(st, "w11", d, 0, k, 1);
            me.e(format!("add	{s}, {s}, #{k}"));
            me.e(format!("add	{d}, {d}, #{k}"));
        };
        if n > 64 {
            let l = self.new_label();
            self.mov_imm("x12", (n / 4) as i64, true);
            self.label(&l);
            chunk(self, 4);
            self.e("subs	x12, x12, #1");
            self.e(format!("b.ne	{l}"));
            n %= 4;
        }
        for k in [4, 2, 1] {
            while n >= k {
                chunk(self, k);
                n -= k;
            }
        }
    }

    /// Store a record result of shape `h` that came back in registers
    /// ([`result_in_regs`]) at the address in `base`: an HFA's members
    /// from s0-s3/d0-d3, anything else from x0/x1, exactly `h.size` bytes
    /// (scratch x9).
    fn store_result_regs(&mut self, base: &str, h: Aggregate) {
        if strict() {
            return self.store_result_regs_be(base, h);
        }
        if let Some((n, s)) = h.floats.filter(|&(n, _)| n <= 4) {
            let v = if s == 4 { "s" } else { "d" };
            for j in 0..n {
                self.e(format!("str\t{v}{j}, [{base}, #{}]", j * s));
            }
            return;
        }
        let mut o = 0u32;
        while o < h.size {
            let within = o % 8;
            let left = (h.size - o).min(8 - within);
            let k = [8u32, 4, 2, 1]
                .into_iter()
                .find(|&k| k <= left && within % k == 0)
                .unwrap_or(1);
            let reg = format!("x{}", o / 8);
            let src = if within == 0 {
                reg
            } else {
                self.e(format!("lsr\tx9, {reg}, #{}", 8 * within));
                "x9".to_string()
            };
            let (op, r) = match k {
                8 => ("str", src),
                4 => ("str", w_of(&src)),
                2 => ("strh", w_of(&src)),
                _ => ("strb", w_of(&src)),
            };
            self.e(format!("{op}\t{r}, [{base}, #{o}]"));
            o += k;
        }
    }

    /// [`Self::store_result_regs`] on Domain/OS: big-endian, so a record's
    /// bytes are in x0/x1 most significant first, as an `ldr` from memory
    /// would put them (AAPCS64 C.10, B.6); the destination's alignment is
    /// not known ([`ANY_ALIGN`]; scratch x9).
    fn store_result_regs_be(&mut self, base: &str, h: Aggregate) {
        if let Some((n, s)) = h.floats.filter(|&(n, _)| n <= 4) {
            for j in 0..n {
                let (v, t) = if s == 4 { ("s", "w9") } else { ("d", "x9") };
                self.e(format!("fmov	{t}, {v}{j}"));
                self.mem_op_al("str", t, base, (j * s) as i64, s, ANY_ALIGN);
            }
            return;
        }
        let mut o = 0u32;
        while o < h.size {
            let within = o % 8;
            let left = (h.size - o).min(8 - within);
            let k = [8u32, 4, 2, 1]
                .into_iter()
                .find(|&k| k <= left && within % k == 0)
                .unwrap_or(1);
            let reg = format!("x{}", o / 8);
            // Bytes within..within+k of the register, counted from its
            // most significant.
            let shift = 64 - 8 * (within + k);
            let src = if shift == 0 {
                reg
            } else {
                self.e(format!("lsr	x9, {reg}, #{shift}"));
                "x9".to_string()
            };
            let (op, r) = match k {
                8 => ("str", src),
                4 => ("str", w_of(&src)),
                2 => ("strh", w_of(&src)),
                _ => ("strb", w_of(&src)),
            };
            self.mem_op_al(op, &r, base, o as i64, k, ANY_ALIGN);
            o += k;
        }
    }

    /// Load a record result of shape `h` that goes back in registers
    /// ([`result_in_regs`]) from the address in `base`, the routine's own
    /// result place, rounded up to 16 bytes: an HFA's members into
    /// s0-s3/d0-d3, anything else into x0/x1.
    fn load_result_regs(&mut self, base: &str, h: Aggregate) {
        if strict() {
            // Whole registers from the place (16 bytes): memory order,
            // big-endian, as AAPCS64 wants; the place's alignment unknown.
            if let Some((n, s)) = h.floats.filter(|&(n, _)| n <= 4) {
                for j in 0..n {
                    let (v, t) = if s == 4 { ("s", "w9") } else { ("d", "x9") };
                    self.mem_op_al("ldr", t, base, (j * s) as i64, s, ANY_ALIGN);
                    self.e(format!("fmov	{v}{j}, {t}"));
                }
            } else {
                for j in 0..h.size.div_ceil(8).min(2) {
                    self.mem_op_al("ldr", &format!("x{j}"), base, 8 * j as i64, 8, ANY_ALIGN);
                }
            }
            return;
        }
        if let Some((n, s)) = h.floats.filter(|&(n, _)| n <= 4) {
            let v = if s == 4 { "s" } else { "d" };
            for j in 0..n {
                self.e(format!("ldr\t{v}{j}, [{base}, #{}]", j * s));
            }
        } else if h.size > 8 {
            self.e(format!("ldp\tx0, x1, [{base}]"));
        } else {
            self.e(format!("ldr\tx0, [{base}]"));
        }
    }

    // ---- addresses ----

    /// Save (`stp`) or restore (`ldp`) d8-d15, 64 bytes from `at` below x29.
    fn fp_saved(&mut self, op: &str, at: Option<i64>) {
        let Some(at) = at else { return };
        self.add_imm("x9", "x29", -at);
        for k in 0..4 {
            self.e(format!("{op}\td{}, d{}, [x9, #{}]", 8 + 2 * k, 9 + 2 * k, 16 * k));
        }
    }

    fn frame_off(&self, o: i32) -> i64 {
        self.with_slots.get(&o).copied().unwrap_or(o as i64)
    }

    fn data_label(&self, section: &str) -> Res<String> {
        self.data_labels
            .get(section)
            .cloned()
            .ok_or_else(|| Diagnostic::error(self.span, format!("no data area for `{section}`")))
    }

    /// Form address `a`.
    fn addr(&mut self, a: &Addr) -> Res<Av> {
        Ok(match a {
            Addr::Frame(o) => Av {
                base: Base::Fp,
                off: self.frame_off(*o),
                align: 16,
            },
            Addr::Enclosing(o) => {
                let r = self.push()?;
                let h = self.link_home;
                self.mem_op("ldr", &r.x(), "x29", h, 8);
                Av {
                    base: Base::Reg(r),
                    off: *o as i64,
                    align: 16,
                }
            }
            Addr::Symbol { name, offset } => {
                let r = self.push()?;
                let s = sym(name);
                if user() {
                    // The unit's own routines' descriptors, and labels in
                    // its text, lie at a fixed distance; anything else is
                    // reached through a cell (3.3).
                    let own = self.pool.user.own.get(name).copied();
                    if own == Some(false) {
                        self.pool.user.taken.insert(name.clone());
                    }
                    if own.is_some() || name.starts_with(".Lnlg.") {
                        for l in adr_lines(&r.x(), &s) {
                            self.e(l);
                        }
                    } else {
                        self.load_cell(r, s);
                    }
                } else if elf() {
                    // Freestanding and not position-independent: the
                    // address itself, as clang's `-fno-pic` code forms it.
                    for l in adr_lines(&r.x(), &s) {
                        self.e(l);
                    }
                } else {
                    self.e(format!("adrp\t{}, {s}@GOTPAGE", r.x()));
                    self.e(format!("ldr\t{0}, [{0}, {s}@GOTPAGEOFF]", r.x()));
                }
                Av {
                    base: Base::Reg(r),
                    off: *offset as i64,
                    align: ANY_ALIGN,
                }
            }
            Addr::Const(c) => {
                let l = self.pool.label(c);
                let r = self.push()?;
                for line in adr_lines(&r.x(), &l) {
                    self.e(line);
                }
                Av {
                    base: Base::Reg(r),
                    off: 0,
                    align: 8,
                }
            }
            Addr::Static(o) => {
                let l = self.data_label(&self.f.data_section.clone())?;
                self.static_av(&l, *o, !user() || pure(&self.f.data_section))?
            }
            Addr::OtherStatic { section, offset } => {
                let l = self.data_label(section)?;
                self.static_av(&l, *offset, !user() || pure(section))?
            }
            Addr::Indirect { base, offset } => {
                let r = self.expr(base)?;
                if !matches!(**base, Expr::AddrOf(_)) {
                    self.follow(&r.x());
                }
                Av {
                    base: Base::Reg(r),
                    off: *offset as i64,
                    // The type pointed to may declare more (ref 3.15.6.7,
                    // p. 3-75; `dpc-ir` `pointing_at`).
                    align: u32::from(base.ty().points_at).max(ANY_ALIGN),
                }
            }
            Addr::Index {
                base,
                index,
                scale,
                offset,
            } => {
                let b = self.addr(base)?;
                // The element's address: as aligned as the base and the
                // scale both are.
                let align = eff_align(b.align, b.off).min(1 << scale.trailing_zeros().min(4));
                let rb = self.materialize(b)?;
                let ri = self.expr(index)?;
                // By the sign of its 32 bits whatever its type: an element
                // before the array (`w[k + 1]`, k below -1, the sum typed
                // unsigned by the array's bounds) is there on the m68k,
                // whose addresses are formed in 32 bits, and no array has
                // 2**31 elements (Reported by ../source; exec test
                // `index_before`).
                let ext = "sxtw";
                let it = index.ty();
                if nbytes(it) == 8 {
                    return Err(unsupported(self.span, "a pointer as an array index is"));
                }
                if scale.is_power_of_two() && scale.trailing_zeros() <= 4 {
                    self.e(format!(
                        "add\t{0}, {0}, {1}, {ext} #{2}",
                        rb.x(),
                        ri.w(),
                        scale.trailing_zeros()
                    ));
                } else {
                    self.e(format!("{ext}\t{0}, {1}", ri.x(), ri.w()));
                    self.mov_imm("x16", *scale as i64, true);
                    self.e(format!("madd\t{0}, {1}, x16, {0}", rb.x(), ri.x()));
                }
                self.pop(ri);
                Av {
                    base: Base::Reg(rb),
                    off: *offset as i64,
                    align,
                }
            }
            Addr::Volatile { addr, .. } => {
                self.volatiles += 1;
                self.addr(addr)?
            }
        })
    }

    /// Make the pointer in `x` an address ([`m68k_data`]); an address stays
    /// one.
    fn follow(&mut self, x: &str) {
        if m68k_data() {
            self.e(format!("orr\t{x}, {x}, {LOW}"));
        }
    }

    /// User code: the address `target` into `r`, from its cell (3.3).
    fn load_cell(&mut self, r: R, target: String) {
        let cell = self.pool.user.addr(target);
        self.e(format!("adrp\t{}, {cell}", r.x()));
        self.e(format!("ldr\t{}, [{}, :lo12:{cell}]", r.w(), r.x()));
    }

    fn static_av(&mut self, label: &str, off: i32, pure: bool) -> Res<Av> {
        let r = self.push()?;
        if pure {
            for line in adr_lines(&r.x(), label) {
                self.e(line);
            }
        } else {
            self.load_cell(r, label.to_string());
        }
        Ok(Av {
            base: Base::Reg(r),
            off: off as i64,
            align: 8,
        })
    }

    /// The address `av` in a register of the evaluation stack.
    fn materialize(&mut self, av: Av) -> Res<R> {
        match av.base {
            Base::Reg(r) => {
                self.add_imm(&r.x(), &r.x(), av.off);
                Ok(r)
            }
            Base::Fp => {
                let r = self.push()?;
                self.add_imm(&r.x(), "x29", av.off);
                Ok(r)
            }
        }
    }

    /// A register for the result of a load from `av`: its base register
    /// when it has one, else a new one.
    fn load_reg(&mut self, av: Av) -> Res<R> {
        match av.base {
            Base::Reg(r) => Ok(r),
            Base::Fp => self.push(),
        }
    }

    // ---- expressions ----

    fn expr(&mut self, e: &Expr) -> Res<R> {
        match e {
            Expr::Const { value, ty } => {
                let r = self.push()?;
                let bits = Self::const_bits(*value, *ty);
                self.mov_imm(&r.v(*ty), bits, nbytes(*ty) == 8);
                Ok(r)
            }
            Expr::Load { addr, ty } => {
                let av = self.addr(addr)?;
                let r = self.load_reg(av)?;
                self.load(r, av, *ty);
                Ok(r)
            }
            Expr::Bits { addr, field, ty } => {
                let av = self.addr(addr)?;
                let r = self.load_reg(av)?;
                self.load(r, av, Scalar::unsigned(field.unit));
                self.unit_order(r, field.unit);
                if *ty == Scalar::BOOLEAN && field.width == 1 {
                    self.e(format!("sbfx\t{0}, {0}, #{1}, #1", r.w(), field.shift));
                } else {
                    self.e(format!(
                        "ubfx\t{0}, {0}, #{1}, #{2}",
                        r.w(),
                        field.shift,
                        field.width
                    ));
                    self.canon(r, *ty);
                }
                Ok(r)
            }
            Expr::BitElem {
                array, index, lo, ..
            } => {
                let b = self.addr(array)?;
                let rb = self.materialize(b)?;
                let ri = self.expr(index)?;
                self.bit_elem_locate(rb, ri, *lo);
                self.e(format!("ldrb\tw9, [{}]", rb.x()));
                self.e(format!("lsr\tw9, w9, {}", ri.w()));
                self.pop(ri);
                self.e(format!("sbfx\t{}, w9, #0, #1", rb.w()));
                Ok(rb)
            }
            Expr::SetMember {
                elem,
                set,
                set_width,
                guard,
            } => {
                let s = self.expr(set)?;
                let k = self.expr(elem)?;
                if *guard {
                    // An element outside the set's bits is no member (ref
                    // 3.9.3); the shift takes its count modulo 32.
                    self.e(format!("cmp\t{}, #{}", k.w(), 8 * set_width.bytes() - 1));
                    self.e(format!("csel\t{0}, {0}, wzr, ls", s.w()));
                }
                self.e(format!("lsr\t{0}, {0}, {1}", s.w(), k.w()));
                self.pop(k);
                self.e(format!("sbfx\t{0}, {0}, #0, #1", s.w()));
                Ok(s)
            }
            Expr::SetMemberAt { elem, set, bytes, .. } => {
                let b = self.addr(set)?;
                let rb = self.materialize(b)?;
                let k = self.expr(elem)?;
                // A member beyond the set's bits is not in it (ref 3.9.3);
                // its byte is not read (byte 0 is, and the bit dropped),
                // since a condition's operands may both be evaluated
                // (`Cond::And`) even where the other one guards it.
                self.mov_imm("w16", (bytes * 8 - 1) as i64, false);
                self.e(format!("cmp\t{}, w16", k.w()));
                self.e("cset\tw17, ls");
                self.e(format!("sub\tw16, w16, {}", k.w()));
                self.e("lsr\tw16, w16, #3");
                self.e("csel\tw16, w16, wzr, ls");
                self.e(format!("add\t{0}, {0}, w16, uxtw", rb.x()));
                self.e(format!("ldrb\tw9, [{}]", rb.x()));
                self.e(format!("and\tw10, {}, #7", k.w()));
                self.e("lsr\tw9, w9, w10");
                self.e("and\tw9, w9, w17");
                self.pop(k);
                self.e(format!("sbfx\t{}, w9, #0, #1", rb.w()));
                Ok(rb)
            }
            Expr::SetOp { op, lhs, rhs, ty } => {
                let l = self.expr(lhs)?;
                let r = self.expr(rhs)?;
                let m = match op {
                    SetOp::Union => "orr",
                    SetOp::Inter => "and",
                    SetOp::Diff => "bic",
                };
                self.e(format!("{m}\t{0}, {0}, {1}", l.w(), r.w()));
                self.pop(r);
                self.canon(l, *ty);
                Ok(l)
            }
            Expr::SetOf { elem, ty, built } => {
                let k = self.expr(elem)?;
                // Empty for a member beyond the set (`built`).
                if built.is_some() {
                    self.e(format!("cmp\t{}, #{}", k.w(), ty.width.bytes() * 8));
                }
                self.e("mov\tw9, #1");
                self.e(format!("lsl\t{0}, w9, {0}", k.w()));
                if built.is_some() {
                    self.e(format!("csel\t{0}, {0}, wzr, lo", k.w()));
                }
                self.canon(k, *ty);
                Ok(k)
            }
            Expr::AddrOf(a) => {
                let av = self.addr(a)?;
                self.materialize(av)
            }
            Expr::Binary { op, lhs, rhs, ty } => self.binary(*op, lhs, rhs, *ty),
            Expr::Unary { op, operand, ty } => {
                let r = self.expr(operand)?;
                let v = r.v(*ty);
                match op {
                    UnOp::Neg => self.e(format!("neg\t{v}, {v}")),
                    UnOp::Not => self.e(format!("mvn\t{v}, {v}")),
                    UnOp::Abs => {
                        self.e(format!("cmp\t{v}, #0"));
                        self.e(format!("cneg\t{v}, {v}, mi"));
                    }
                    UnOp::Sqr => self.e(format!("mul\t{v}, {v}, {v}")),
                }
                self.canon(r, *ty);
                Ok(r)
            }
            Expr::Convert {
                value,
                ty,
                in_place,
            } => {
                if *in_place {
                    if let Expr::Load { addr, .. } = &**value {
                        // The low-order bytes: at the object's own address
                        // little-endian, at its end big-endian.
                        let mut av = self.addr(addr)?;
                        if be() {
                            av.off += nbytes(value.ty()) as i64 - nbytes(*ty) as i64;
                        }
                        let r = self.load_reg(av)?;
                        self.load(r, av, *ty);
                        return Ok(r);
                    }
                }
                let from = value.ty();
                let r = self.expr(value)?;
                // A word product is left at 32 bits ([`Self::binary`]):
                // `integer(x * y)` widened is its low word (ref p. 4-198;
                // bead domain-pascal-3rzu).
                if matches!(**value, Expr::Binary { op: BinOp::Mul, .. })
                    && nbytes(from) < nbytes(*ty)
                {
                    self.canon(r, from);
                }
                if nbytes(*ty) == 8 && nbytes(from) < 8 {
                    self.ext64(&r.x(), r, from);
                } else {
                    self.canon(r, *ty);
                    if nbytes(from) == 8 {
                        self.clean(r, *ty);
                    }
                }
                Ok(r)
            }
            Expr::Call { call, ty, .. } => {
                self.call(call)?;
                let r = self.push()?;
                self.e(format!("mov\t{}, x0", r.x()));
                self.canon(r, *ty);
                self.clean(r, *ty);
                Ok(r)
            }
            // As a value, both operands are evaluated (/lib/tfp 0xF998
            // `or.b (d,A6),D0; and.b D2,D0`, codegen-patterns 7.1).
            Expr::Test(c) if matches!(&**c, Cond::And(_, b) | Cond::Or(_, b) if cond_makes_call(b)) => {
                let (Cond::And(a, b) | Cond::Or(a, b)) = &**c else {
                    unreachable!()
                };
                self.join(a, b, matches!(**c, Cond::Or(..)), false)
            }
            Expr::Test(c) => {
                let f = self.new_label();
                let done = self.new_label();
                self.jump_if(c, false, &f)?;
                let r = self.push()?;
                self.e(format!("mov\t{}, #-1", r.w()));
                self.e(format!("b\t{done}"));
                self.label(&f);
                self.e(format!("mov\t{}, #0", r.w()));
                self.label(&done);
                Ok(r)
            }
            // `set_sr` (ref Appendix E, p. E-5), Domain/OS only: the word is
            // the 68010's status register in supervisor mode with one
            // interrupt level, PSTATE's I bit: 16#2700 masked, 16#2000
            // not.  Of the new word only the level (bits 10..8) counts,
            // nonzero masking; the other masks (D, A, F) are kept (the
            // layout agreed with ../source for SAU 31; bead
            // domain-pascal-gjfx).
            Expr::SetSr(x) if elf() => {
                let r = self.expr(x)?;
                self.e("mrs\tx16, daif");
                self.e(format!("tst\t{}, #0x700", r.w()));
                self.e("cset\tw17, ne");
                self.e(format!("ubfx\t{}, x16, #7, #1", r.x()));
                self.e("bfi\tx16, x17, #7, #1");
                self.e("msr\tdaif, x16");
                self.e("mov\tw16, #0x2000");
                self.e("mov\tw17, #0x2700");
                self.e(format!("cmp\t{}, #0", r.w()));
                self.e(format!("csel\t{}, w17, w16, ne", r.w()));
                Ok(r)
            }
            Expr::SetSr(_) => Err(unsupported(
                self.span,
                "`set_sr` (ref Appendix E, a supervisor instruction) is",
            )),
        }
    }

    /// Reverse the bytes of a unit of a packed record read from memory, so
    /// that its bits are numbered as the reference lays them out (ref
    /// 3.10.7; the module comment).  Applied twice it restores memory order.
    /// Big-endian (Domain/OS), memory order is already the reference's.
    fn unit_order(&mut self, r: R, unit: Width) {
        if be() {
            return;
        }
        match unit {
            Width::Word => self.e(format!("rev16\t{0}, {0}", r.w())),
            Width::Long => self.e(format!("rev\t{0}, {0}", r.w())),
            _ => {}
        }
    }

    /// The call of the page's counter `c` for the `n` bytes at `av`, the
    /// operand in w1.
    fn counter(&mut self, c: Change, av: Av, n: u32) {
        let base = av.base_name();
        self.add_imm("x0", &base, av.off);
        self.count(c, n);
    }

    /// The call of the page's counter `c` for the `n` bytes at x0.
    fn count(&mut self, c: Change, n: u32) {
        let size = match n {
            4 => 0,
            2 => 1,
            _ => 2,
        };
        let op = match c {
            Change::Add => 0,
            Change::Clear => 1,
            Change::Set => 2,
            Change::Flip => 3,
        };
        self.mov_imm("x16", (COUNTERS + size * 0x100 + op * 0x20) as i64, false);
        self.e("blr\tx16");
    }

    /// `x := x + a` and its like of a volatile object: by the kernel's page
    /// ([`on_page`]).  `false`: another assignment, nothing emitted.
    fn changed_on_page(&mut self, addr: &Addr, value: &Expr) -> Res<bool> {
        let n = nbytes(value.ty());
        if !on_page(addr, n) {
            return Ok(false);
        }
        let Some((c, by)) = change_of(addr, value, n) else {
            return Ok(false);
        };
        let v = self.expr(&by)?;
        let av = self.addr(addr)?;
        self.e(format!("mov\tw1, {}", v.w()));
        self.counter(c, av, n);
        self.free(av);
        self.pop(v);
        Ok(true)
    }

    /// The register whose low bits go into the packed field `field` for
    /// `value`, held in `v`.  A boolean's bit is the byte's bit 7, as a
    /// condition tests it and as the m68k has it (`lsr.b #7`), not bit 0:
    /// a C caller's 1 is false in both (bead domain-pascal-z0rnc).  One
    /// formed here is 0 or 16#FF.  `mask`: an integer that may lie outside
    /// the field ([`StmtKind::StoreBits`]), never a boolean, though a
    /// signed byte has a boolean's scalar type.
    fn field_value(&mut self, v: R, field: dpc_ir::BitField, value: &Expr, mask: bool) -> String {
        let formed = matches!(value, Expr::Const { .. } | Expr::Test(_) | Expr::Bits { .. });
        if mask || formed || field.width != 1 || value.ty() != Scalar::BOOLEAN {
            return v.w();
        }
        self.e(format!("lsr\tw16, {}, #7", v.w()));
        "w16".to_string()
    }

    /// A store into a packed field of a volatile object: its bits alone, as
    /// the m68k's `bset`, `bclr`, or `and` and then `or` have it.
    fn field_on_page(&mut self, addr: &Addr, field: dpc_ir::BitField, value: &Expr, mask_value: bool) -> Res<()> {
        let n = field.unit.bytes();
        let ones = (1i64 << field.width) - 1;
        let mask = ones << field.shift;
        let this = |e: &Expr| matches!(e, Expr::Bits { addr: a, field: f, .. }
            if a.unwrap_volatile().0 == addr.unwrap_volatile().0 && *f == field);
        // The field itself with bits set or cleared.
        let (value, same) = match value {
            Expr::Binary { op: BinOp::Or, lhs, rhs, .. } if this(lhs) => (&**rhs, Some(Change::Set)),
            Expr::Binary { op: BinOp::And, lhs, rhs, .. } if this(lhs) => (&**rhs, Some(Change::Clear)),
            v => (v, None),
        };
        if let Expr::Const { value, .. } = value {
            let set = (value & ones) << field.shift;
            let clear = mask & !set;
            let av = self.addr(addr)?;
            for (c, bits) in [(Change::Clear, clear), (Change::Set, set)] {
                if bits != 0 && same.map_or(true, |s| s == c) {
                    self.mov_imm("w1", bits, false);
                    self.counter(c, av, n);
                }
            }
            self.free(av);
            return Ok(());
        }
        let v = self.expr(value)?;
        let av = self.addr(addr)?;
        let place = |s: &mut Self| {
            let (sh, w) = (field.shift, field.width);
            let bits = s.field_value(v, field, value, mask_value);
            s.e(format!("ubfiz\tw1, {bits}, #{sh}, #{w}"));
        };
        match same {
            Some(Change::Clear) => {
                place(self);
                self.mov_imm("w3", mask, false);
                self.e("eor\tw1, w1, w3");
                self.counter(Change::Clear, av, n);
            }
            _ => {
                if same.is_none() {
                    self.mov_imm("w1", mask, false);
                    self.counter(Change::Clear, av, n);
                }
                place(self);
                self.counter(Change::Set, av, n);
            }
        }
        self.free(av);
        self.pop(v);
        Ok(())
    }

    /// For a packed array of booleans: `rb += (index - lo) div 8` and
    /// `ri := 7 - (index - lo) mod 8` (ref 3.11.4.2, 3.15.5).
    fn bit_elem_locate(&mut self, rb: R, ri: R, lo: i64) {
        self.mov_imm("w16", lo, false);
        self.e(format!("sub\t{0}, {0}, w16", ri.w()));
        self.e(format!("lsr\tw17, {}, #3", ri.w()));
        self.e(format!("add\t{0}, {0}, w17, uxtw", rb.x()));
        self.e(format!("and\t{0}, {0}, #7", ri.w()));
        self.e("mov\tw17, #7");
        self.e(format!("sub\t{0}, w17, {0}", ri.w()));
    }

    fn binary(&mut self, op: BinOp, lhs: &Expr, rhs: &Expr, ty: Scalar) -> Res<R> {
        let l = self.expr(lhs)?;
        if let (Some(k), BinOp::Add | BinOp::Sub) = (small(rhs), op) {
            let up = (op == BinOp::Add) == (k >= 0);
            let a = if nbytes(ty) == 8 { l.x() } else { l.w() };
            self.e(format!("{}\t{a}, {a}, #{}", if up { "add" } else { "sub" }, k.abs()));
            self.canon(l, ty);
            return Ok(l);
        }
        let r = self.expr(rhs)?;
        let wide = nbytes(ty) == 8;
        let (a, b) = if wide {
            (l.x(), r.x())
        } else {
            (l.w(), r.w())
        };
        let signed = ty.sign == Sign::Signed;
        // A division by zero gives 0 here and faults on the m68k: `brk` with
        // the m68k's vector, which the kernel turns into its status
        // (../source docs/sau31-native-format.md, 7.3); a trap with the
        // m68k's data model.
        if (user() || m68k_data())
            && matches!(op, BinOp::Div | BinOp::Mod)
            && !matches!(rhs, Expr::Const { value, .. } if *value != 0)
        {
            let ok = self.new_label();
            self.e(format!("cbnz\t{b}, {ok}"));
            self.e("brk\t#5");
            self.label(&ok);
        }
        match op {
            BinOp::Add => self.e(format!("add\t{a}, {a}, {b}")),
            BinOp::Sub => self.e(format!("sub\t{a}, {a}, {b}")),
            BinOp::Mul => self.e(format!("mul\t{a}, {a}, {b}")),
            BinOp::Div => self.e(format!(
                "{}\t{a}, {a}, {b}",
                if signed { "sdiv" } else { "udiv" }
            )),
            BinOp::Mod => {
                let t = if wide { "x9" } else { "w9" };
                self.e(format!(
                    "{}\t{t}, {a}, {b}",
                    if signed { "sdiv" } else { "udiv" }
                ));
                self.e(format!("msub\t{a}, {t}, {b}, {a}"));
            }
            BinOp::And => self.e(format!("and\t{a}, {a}, {b}")),
            BinOp::Or => self.e(format!("orr\t{a}, {a}, {b}")),
            BinOp::Xor => self.e(format!("eor\t{a}, {a}, {b}")),
            BinOp::Shl | BinOp::Shr | BinOp::Ashr => {
                // The count is any integer.  The m68k takes a register
                // count mod 64, so a shift of 32 or more of a longword
                // gives 0 (or the sign): the shift is done in the 64-bit
                // view, whose count is mod 64, on the operand extended to
                // 64 bits (zero-extended for a logical right shift, from
                // its own width).
                if !wide {
                    match (op, nbytes(ty)) {
                        (BinOp::Shr, 1) => self.e(format!("uxtb\t{a}, {a}")),
                        (BinOp::Shr, 2) => self.e(format!("uxth\t{a}, {a}")),
                        (BinOp::Shr, _) => self.e(format!("mov\t{a}, {a}")),
                        (BinOp::Ashr, _) => self.e(format!("sxtw\t{}, {a}", l.x())),
                        _ => {}
                    }
                }
                let m = match op {
                    BinOp::Shl => "lsl",
                    BinOp::Shr => "lsr",
                    _ => "asr",
                };
                self.e(format!("{m}\t{0}, {0}, {1}", l.x(), r.x()));
                self.clean(l, ty);
            }
            BinOp::Min | BinOp::Max => {
                self.e(format!("cmp\t{a}, {b}"));
                let cc = match (op, signed) {
                    (BinOp::Min, true) => "lt",
                    (BinOp::Min, false) => "lo",
                    (_, true) => "gt",
                    (_, false) => "hi",
                };
                self.e(format!("csel\t{a}, {a}, {b}, {cc}"));
            }
        }
        self.pop(r);
        // An operation of a word type wraps at 16 bits (lowering widens
        // the operands where ref 4.3.1, p. 4-5, wants 32), except a
        // product: a word `*` is the m68k's `muls.w`/`mulu.w`, whose
        // product is 32 bits (codegen-patterns 8; tests/exec/abs_more.pas,
        // `abs(w * 1000)`); it is narrowed where it is stored or converted.
        if op != BinOp::Mul {
            self.canon(l, ty);
        }
        Ok(l)
    }

    // ---- conditions ----

    /// The value of a plain `and`/`or`, both operands evaluated, the right
    /// one first if `right_first`.
    fn join(&mut self, a: &Cond, b: &Cond, is_or: bool, right_first: bool) -> Res<R> {
        let (p, q) = if right_first { (b, a) } else { (a, b) };
        let x = self.expr(&Expr::Test(Box::new(p.clone())))?;
        let y = self.expr(&Expr::Test(Box::new(q.clone())))?;
        let m = if is_or { "orr" } else { "and" };
        self.e(format!("{m}\t{0}, {0}, {1}", x.w(), y.w()));
        self.pop(y);
        Ok(x)
    }

    /// Branch to `target` when `c` is `sense`; fall through otherwise.
    fn jump_if(&mut self, c: &Cond, sense: bool, target: &str) -> Res<()> {
        // Under Rev 8.7.127 a program's jumping code is not that of an
        // `and`/`or` under `not`, of one of booleans alone, nor of one that
        // is not the last member of an `and then`/`or else` (the m68k
        // backend's `branch`).
        let whole = std::mem::take(&mut self.whole);
        let value = whole
            || self.rev_8_7_127 && !has_comparison(c) && !has_block(c);
        match c {
            Cond::Compare { op, lhs, rhs } => {
                let t = lhs.ty();
                let l = self.expr(lhs)?;
                let op = if sense { *op } else { op.negate() };
                let wide = nbytes(t) == 8 || nbytes(rhs.ty()) == 8;
                let a = if wide { l.x() } else { l.w() };
                if let Some(k) = small(rhs) {
                    self.pop(l);
                    if k == 0 && matches!(op, Rel::Eq | Rel::Ne) {
                        let i = if op == Rel::Eq { "cbz" } else { "cbnz" };
                        self.e(format!("{i}\t{a}, {target}"));
                        return Ok(());
                    }
                    self.e(format!("{}\t{a}, #{}", if k < 0 { "cmn" } else { "cmp" }, k.abs()));
                } else {
                    let r = self.expr(rhs)?;
                    self.e(format!("cmp\t{a}, {}", if wide { r.x() } else { r.w() }));
                    self.pop(r);
                    self.pop(l);
                }
                let signed = t.sign == Sign::Signed && !t.pointer;
                let cc = match (op, signed) {
                    (Rel::Eq, _) => "eq",
                    (Rel::Ne, _) => "ne",
                    (Rel::Lt, true) => "lt",
                    (Rel::Le, true) => "le",
                    (Rel::Gt, true) => "gt",
                    (Rel::Ge, true) => "ge",
                    (Rel::Lt, false) => "lo",
                    (Rel::Le, false) => "ls",
                    (Rel::Gt, false) => "hi",
                    (Rel::Ge, false) => "hs",
                };
                self.e(format!("b.{cc}\t{target}"));
            }
            Cond::Test(e) => {
                // True is 0xFF (ref 3.5.3, p. 3-11): the sign bit of the
                // byte, as the m68k's `tst.b; bmi` reads it.
                let r = self.expr(e)?;
                self.e(format!("tst\t{}, #0x80", r.w()));
                self.pop(r);
                self.e(format!("b.{}\t{target}", if sense { "ne" } else { "eq" }));
            }
            Cond::Not(c) => {
                self.whole = self.rev_8_7_127 && matches!(**c, Cond::And(..) | Cond::Or(..));
                self.jump_if(c, !sense, target)?;
                self.whole = false;
            }
            Cond::AndThen(a, b) => {
                if sense {
                    let skip = self.new_label();
                    self.whole = self.rev_8_7_127;
                    self.jump_if(a, false, &skip)?;
                    self.whole = whole;
                    self.jump_if(b, true, target)?;
                    self.whole = false;
                    self.label(&skip);
                } else {
                    self.whole = self.rev_8_7_127;
                    self.jump_if(a, false, target)?;
                    self.whole = whole;
                    self.jump_if(b, false, target)?;
                    self.whole = false;
                }
            }
            Cond::OrElse(a, b) => {
                if sense {
                    self.whole = self.rev_8_7_127;
                    self.jump_if(a, true, target)?;
                    self.whole = whole || self.rev_8_7_127 && matches!(**b, Cond::Or(..));
                    self.jump_if(b, true, target)?;
                    self.whole = false;
                } else {
                    let skip = self.new_label();
                    self.whole = self.rev_8_7_127;
                    self.jump_if(a, true, &skip)?;
                    self.whole = whole || self.rev_8_7_127 && matches!(**b, Cond::Or(..));
                    self.jump_if(b, false, target)?;
                    self.whole = false;
                    self.label(&skip);
                }
            }
            // Which operands are evaluated is Apollo's compiler's choice,
            // the m68k backend's too ([`dpc_ir::plain`]).
            Cond::And(a, b) | Cond::Or(a, b) => {
                let is_or = matches!(c, Cond::Or(..));
                let mut ops: Vec<&Cond> = Vec::new();
                match plain_form(c, self.early && !value, &cond_makes_call) {
                    PlainForm::Chain => same_kind_ops(c, is_or, &mut ops),
                    PlainForm::LeftFirst => ops.extend([&**a, &**b]),
                    // Not Apollo's compiler's choice (it joins), but
                    // nothing is lost, and the left operand may guard the
                    // right one: `(p <> nil) and (p^.n = 3)`, `(k <> 0)
                    // and (tab[k] >= 3)`, `(n <> 0) and (x div n > 3)`.  A
                    // volatile read is lost only behind a nil pointer.
                    _ if !has_effects(b)
                        || !cond_makes_call(b) && reads_tested_pointer(a, b) =>
                    {
                        ops.extend([&**a, &**b])
                    }
                    f => {
                        let r = self.join(a, b, is_or, f == PlainForm::CallFirst)?;
                        self.e(format!("tst\t{}, #0x80", r.w()));
                        self.pop(r);
                        self.e(format!("b.{}\t{target}", if sense { "ne" } else { "eq" }));
                        return Ok(());
                    }
                }
                // An operand that is `is_or` settles the whole.
                let skip = self.new_label();
                let last = ops.pop().expect("two operands");
                for o in ops {
                    self.jump_if(o, is_or, if sense == is_or { target } else { &skip })?;
                }
                self.jump_if(last, sense, target)?;
                if sense != is_or {
                    self.label(&skip);
                }
            }
            Cond::Odd(e) => {
                let r = self.expr(e)?;
                self.e(format!("tst\t{}, #1", r.w()));
                self.pop(r);
                self.e(format!("b.{}\t{target}", if sense { "ne" } else { "eq" }));
            }
            Cond::Block { op, lhs, rhs, size } => {
                let a = self.addr(lhs)?;
                let ra = self.materialize(a)?;
                let b = self.addr(rhs)?;
                let rb = self.materialize(b)?;
                let ne = self.new_label();
                let done = self.new_label();
                let top = self.new_label();
                self.mov_imm("x12", *size as i64, true);
                self.label(&top);
                self.e(format!("ldrb\tw9, [{}], #1", ra.x()));
                self.e(format!("ldrb\tw10, [{}], #1", rb.x()));
                self.e("cmp\tw9, w10");
                self.e(format!("b.ne\t{ne}"));
                self.e("subs\tx12, x12, #1");
                self.e(format!("b.ne\t{top}"));
                self.pop(rb);
                self.pop(ra);
                // An ordering (two arrays of `char`): equal here, and at
                // `ne` the flags of the first differing bytes, unsigned.
                if !matches!(op, Rel::Eq | Rel::Ne) {
                    let (on_equal, cc) = match op {
                        Rel::Lt => (false, "lo"),
                        Rel::Le => (true, "lo"),
                        Rel::Gt => (false, "hi"),
                        _ => (true, "hi"),
                    };
                    let (on_equal, cc) = if sense {
                        (on_equal, cc)
                    } else {
                        (!on_equal, if cc == "lo" { "hs" } else { "ls" })
                    };
                    if on_equal {
                        self.e(format!("b\t{target}"));
                    } else {
                        self.e(format!("b\t{done}"));
                    }
                    self.label(&ne);
                    self.e(format!("b.{cc}\t{target}"));
                    self.label(&done);
                    return Ok(());
                }
                // Equal here, different at `ne`.
                let want_eq = (*op == Rel::Eq) == sense;
                if want_eq {
                    self.e(format!("b\t{target}"));
                    self.label(&ne);
                } else {
                    self.e(format!("b\t{done}"));
                    self.label(&ne);
                    self.e(format!("b\t{target}"));
                }
                self.label(&done);
            }
            Cond::SetEmpty { set, size } => {
                let a = self.addr(set)?;
                let ra = self.materialize(a)?;
                let top = self.new_label();
                self.e("mov\tw9, #0");
                self.mov_imm("x12", *size as i64, true);
                self.label(&top);
                self.e(format!("ldrb\tw10, [{}], #1", ra.x()));
                self.e("orr\tw9, w9, w10");
                self.e("subs\tx12, x12, #1");
                self.e(format!("b.ne\t{top}"));
                self.pop(ra);
                self.e("cmp\tw9, #0");
                self.e(format!("b.{}\t{target}", if sense { "eq" } else { "ne" }));
            }
        }
        Ok(())
    }

    // ---- calls ----

    fn call(&mut self, c: &Call) -> Res<()> {
        if !is_abnormal_call(c) {
            return self.plain_call(c);
        }
        // The values held in registers are not there when it comes back a
        // second time, and what is below the frame (the areas of the calls
        // this one is an argument of) or in a slot of the evaluation stack
        // may be another's: each call keeps them in places of its own.  The
        // counts of the loops around it have theirs ([`Self::for_loop`]).
        self.calls_abnormal = true;
        self.twice += 1;
        let n = EVAL.len();
        let from = self.depth.saturating_sub(n);
        let live: Vec<(usize, usize)> =
            (from.max(self.counts)..self.depth).map(|j| (j % n, self.new_kept())).collect();
        let spilled: Vec<(usize, usize)> =
            (self.counts..from).map(|m| (m, self.new_kept())).collect();
        let area: Vec<usize> = (0..self.open / 8).map(|_| self.new_kept()).collect();
        for &(j, k) in &live {
            self.keep("str", &format!("x{}", EVAL[j]), k);
        }
        for &(m, k) in &spilled {
            self.raw_op("ldr", "x17", "x29", self.spill_off(m), 8);
            self.keep("str", "x17", k);
        }
        for (j, &k) in area.iter().enumerate() {
            self.e(format!("ldr\tx17, [sp, #{}]", 8 * j));
            self.keep("str", "x17", k);
        }
        self.plain_call(c)?;
        for (j, &k) in area.iter().enumerate() {
            self.keep("ldr", "x17", k);
            self.e(format!("str\tx17, [sp, #{}]", 8 * j));
        }
        for &(m, k) in &spilled {
            self.keep("ldr", "x17", k);
            self.raw_op("str", "x17", "x29", self.spill_off(m), 8);
        }
        for &(j, k) in &live {
            self.keep("ldr", &format!("x{}", EVAL[j]), k);
        }
        Ok(())
    }

    /// [`Self::call`] without what a second return needs of the values
    /// held around it.
    fn plain_call(&mut self, c: &Call) -> Res<()> {
        let n = c.args.len();
        let fpp = matches!(c.callee, Callee::Fpp { .. });
        // Where each argument goes, under Apple's arm64 convention: the
        // integer and pointer arguments in x0-x7 and the reals the callee
        // takes in floating point registers in v0-v7 ([`dpc_ir::CallAbi`];
        // bead domain-pascal-s6tc), each class in order; the others on the
        // stack, each at its natural size and alignment, packed (AAPCS64
        // on Domain/OS: one 8-byte slot each, see below) (`dpc-sema`
        // lays the callee's parameters out the same way,
        // `Target::packed_stack_args`; bead domain-pascal-z796), the area
        // rounded to 16.  It is reserved first, and each stack argument
        // stored as soon as it is computed, so that no more than the
        // register arguments are held.
        // A record result's temporary, the first argument, goes in x8, or
        // for a result in registers is kept to store them into after the
        // call (`dpc_ir::CallAbi::hidden`; Apple's convention, owner
        // 2026-11-27).  A call through a routine pointer carries its
        // reals and result as a routine's call does.
        let abi = c.abi.as_ref();
        let hidden = abi.and_then(|a| a.hidden);
        let mut dest = Vec::with_capacity(n);
        let (mut int_i, mut fp_i, mut off) = (0u8, 0u8, 0i64);
        for (k, a) in c.args.iter().enumerate() {
            if fpp {
                dest.push(Dest::Int(0));
                continue;
            }
            if k == 0 {
                if let Some(h) = hidden {
                    dest.push(if result_in_regs(h) {
                        Dest::Kept
                    } else {
                        Dest::X8
                    });
                    continue;
                }
            }
            let how = abi
                .and_then(|s| s.args.get(k).copied())
                .unwrap_or(ArgAbi::Plain);
            // A record under `c_param` ([`ArgAbi::Record`]; AAPCS64
            // C.10-C.15, as `dpc-sema` lays the callee's parameters out):
            // its bytes copied into the stack area, then loaded into its
            // registers right before the call; on the stack itself when
            // they do not fit; or a copy's address.
            if let ArgAbi::Record { size, class } = how {
                let size = size as i64;
                match class {
                    RecordArg::IntRegs(units) if int_i as u32 + units <= 8 => {
                        dest.push(Dest::RecInt(int_i, units as u8));
                        int_i += units as u8;
                    }
                    RecordArg::FpRegs { count, size: m } if fp_i as u32 + count <= 8 => {
                        dest.push(Dest::RecFp(fp_i, count as u8, m));
                        fp_i += count as u8;
                    }
                    RecordArg::IntRegs(_) => {
                        int_i = 8;
                        off = round(off, 8);
                        dest.push(Dest::RecStack(off, size));
                        off += round(size, 8);
                    }
                    RecordArg::FpRegs { size: m, .. } => {
                        fp_i = 8;
                        if elf() {
                            // AAPCS64 (C.12): 8-byte aligned, the size
                            // rounded up to 8.
                            off = round(off, 8);
                            dest.push(Dest::RecStack(off, size));
                            off += round(size, 8);
                        } else {
                            off = round(off, m as i64);
                            dest.push(Dest::RecStack(off, size));
                            off += size;
                        }
                    }
                    RecordArg::Reference if int_i < 8 => {
                        dest.push(Dest::RecRef(Some(int_i), size, 0));
                        int_i += 1;
                    }
                    RecordArg::Reference => {
                        off = round(off, 8);
                        dest.push(Dest::RecRef(None, size, off));
                        off += 8;
                    }
                }
                continue;
            }
            let fp = match how {
                ArgAbi::Fp(sz) => Some(sz),
                _ => None,
            };
            match fp {
                Some(sz) if fp_i < 8 => {
                    dest.push(Dest::Fp(fp_i, sz));
                    fp_i += 1;
                    continue;
                }
                None if int_i < 8 => {
                    dest.push(Dest::Int(int_i));
                    int_i += 1;
                    continue;
                }
                _ => {}
            }
            let size = match (fp, a) {
                (Some(sz), _) => sz as i64,
                (None, Arg::Value { value, .. }) => nbytes(value.ty()) as i64,
                (None, Arg::Call { value: Some(ty), .. }) => nbytes(*ty) as i64,
                _ => ptr_bytes() as i64,
            };
            if elf() {
                // AAPCS64 without Apple's packing (C.12-C.16): one 8-byte
                // slot each, a smaller value in its least significant
                // bytes, at the slot's top big-endian (clang
                // aarch64_be-none-elf: `strh w10, [sp, #6]` for a short,
                // `str w8, [sp, #4]` for a float in slot 0), as `dpc-sema`
                // places the callee's parameters
                // (`Target::small_arg_offset_in_slot`).  The whole
                // register is stored: the value lands there, and above a
                // 4-byte address are the zeros a C callee with 8-byte
                // pointers reads.
                off = round(off, 8);
                dest.push(Dest::Stack(off, 8));
                off += 8;
            } else {
                off = round(off, size);
                dest.push(Dest::Stack(off, size));
                off += size;
            }
        }
        // The copies of the records that go in registers or by reference,
        // in the stack area past the stack arguments.
        let mut copies = vec![None; n];
        for (k, d) in dest.iter().enumerate() {
            let bytes = match *d {
                Dest::RecInt(_, units) => 8 * units as i64,
                Dest::RecFp(_, count, m) => round(count as i64 * m as i64, 8),
                Dest::RecRef(_, size, _) => round(size, 8),
                _ => continue,
            };
            off = round(off, 8);
            copies[k] = Some(off);
            off += bytes;
        }
        // Ten or more arguments for registers would not stay in distinct
        // registers of the evaluation stack ([`Self::push`]): each is
        // then staged in the stack area as it is computed, 8 bytes, and
        // loaded into its register right before the call.
        let nheld = dest.iter().filter(|d| d.held()).count();
        let ptr_reg = usize::from(matches!(c.callee, Callee::Pointer(_)));
        let staged = nheld + ptr_reg >= EVAL.len();
        let mut stage = vec![None; n];
        if staged {
            off = round(off, 8);
            for (k, d) in dest.iter().enumerate() {
                if d.held() {
                    stage[k] = Some(off);
                    off += 8;
                }
            }
        }
        let stack = round(off, 16);
        if stack > 0 {
            self.e(format!("sub\tsp, sp, #{stack}"));
            self.open += stack;
        }
        // Right to left, as the m68k pushes them (an argument's temporary
        // or call is formed where it would be pushed).
        let mut regs: Vec<Option<R>> = vec![None; n];
        // User code: the arguments whose last instructions may form them in
        // their own registers instead (bead domain-pascal-2952t).
        let mut tails: Vec<(usize, Tail)> = Vec::new();
        for i in (0..n).rev() {
            let (from, volatiles) = (self.code.len(), self.volatiles);
            let r = self.arg(&c.args[i])?;
            if let Some(slot) = copies[i] {
                // A record's bytes, from the address the argument gives.
                let size = match dest[i] {
                    Dest::RecInt(_, units) => (8 * units as i64).min(record_size(abi, i)),
                    Dest::RecFp(_, count, m) => count as i64 * m as i64,
                    Dest::RecRef(_, size, _) => size,
                    _ => unreachable!("a copy for another argument"),
                };
                self.e(format!("mov\tx9, {}", r.x()));
                self.add_imm("x10", "sp", slot);
                self.copy_mem("x10", "x9", size as u32);
                if let Dest::RecRef(None, _, at) = dest[i] {
                    self.add_imm("x9", "sp", slot);
                    self.e(format!("str\tx9, [sp, #{at}]"));
                }
                self.pop(r);
            } else if let Dest::RecStack(at, size) = dest[i] {
                self.e(format!("mov\tx9, {}", r.x()));
                self.add_imm("x10", "sp", at);
                self.copy_mem("x10", "x9", size as u32);
                self.pop(r);
            } else if let Dest::Stack(at, size) = dest[i] {
                let (op, reg) = match size {
                    1 => ("strb", r.w()),
                    2 => ("strh", r.w()),
                    4 => ("str", r.w()),
                    _ => ("str", r.x()),
                };
                self.e(format!("{op}\t{reg}, [sp, #{at}]"));
                self.pop(r);
            } else if let Some(at) = stage[i] {
                self.e(format!("str\t{}, [sp, #{at}]", r.x()));
                self.pop(r);
            } else {
                regs[i] = Some(r);
                if user() && matches!(dest[i], Dest::Int(_)) {
                    if let Some(t) = tail_of(&self.code[from..], &r) {
                        if !(t.loads && volatiles != self.volatiles) {
                            tails.push((i, Tail { from: from + t.from, ..t }));
                        }
                    }
                }
            }
        }
        let held: Vec<(usize, R)> = regs
            .iter()
            .enumerate()
            .filter_map(|(k, r)| r.map(|r| (k, r)))
            .collect();
        if let Callee::Fpp { words, .. } = &c.callee {
            // The m68k's floating point interpreter's words, done in the
            // floating point registers ([`Self::fpp`]).
            let srcs: Vec<Src> = (0..n)
                .map(|k| match (regs[k], stage[k]) {
                    (Some(r), _) => Src::Reg(r),
                    (None, Some(at)) => Src::Staged(at),
                    (None, None) => unreachable!("an operand neither held nor staged"),
                })
                .collect();
            let res = self.fpp(words, &srcs);
            if stack > 0 {
                self.e(format!("add\tsp, sp, #{stack}"));
                self.open -= stack;
            }
            for (_, r) in held {
                self.pop(r);
            }
            return res;
        }
        let ptr = match &c.callee {
            Callee::Pointer(e) => Some(self.expr(e)?),
            _ => None,
        };
        // Those that read memory only where nothing after them changes it.
        // The later ones stand first in the code.
        let mut formed: Vec<(usize, Vec<String>)> = Vec::new();
        tails.retain(|(_, t)| !t.loads || !self.code[t.from + t.len..].iter().any(|l| changes_memory(l)));
        for (k, t) in tails.iter().rev() {
            formed.push((*k, self.code.drain(t.from..t.from + t.len).collect()));
        }
        for &(k, r) in &held {
            if let (Dest::Int(i), Some((_, lines))) = (dest[k], formed.iter().find(|f| f.0 == k)) {
                for l in lines {
                    self.code.push(rename(l, &r, i));
                }
                continue;
            }
            match dest[k] {
                Dest::Int(i) => self.e(format!("mov\tx{i}, {}", r.x())),
                Dest::Fp(i, 4) => self.e(format!("fmov\ts{i}, {}", r.w())),
                Dest::Fp(i, _) => self.e(format!("fmov\td{i}, {}", r.x())),
                Dest::X8 => self.e(format!("mov\tx8, {}", r.x())),
                Dest::Kept => {}
                _ => unreachable!("stored above"),
            }
        }
        for (k, slot) in copies.iter().enumerate() {
            let Some(slot) = *slot else { continue };
            match dest[k] {
                Dest::RecInt(i, units) => {
                    for j in 0..units as i64 {
                        self.e(format!("ldr\tx{}, [sp, #{}]", i as i64 + j, slot + 8 * j));
                    }
                }
                Dest::RecFp(i, count, m) => {
                    let v = if m == 4 { "s" } else { "d" };
                    for j in 0..count as i64 {
                        let at = slot + j * m as i64;
                        self.e(format!("ldr\t{v}{}, [sp, #{at}]", i as i64 + j));
                    }
                }
                Dest::RecRef(Some(i), _, _) => self.add_imm(&format!("x{i}"), "sp", slot),
                _ => {}
            }
        }
        for (k, at) in stage.iter().enumerate() {
            let Some(at) = at else { continue };
            match dest[k] {
                Dest::Int(i) => self.e(format!("ldr\tx{i}, [sp, #{at}]")),
                // Staged as a whole register: a single is its low half.
                Dest::Fp(i, 4) => {
                    let at = at + if elf() { 4 } else { 0 };
                    self.e(format!("ldr\ts{i}, [sp, #{at}]"))
                }
                Dest::Fp(i, _) => self.e(format!("ldr\td{i}, [sp, #{at}]")),
                Dest::X8 => self.e(format!("ldr\tx8, [sp, #{at}]")),
                Dest::Kept => {}
                _ => unreachable!("not staged"),
            }
        }
        match c.link {
            None => {}
            Some(LinkArg::OwnFrame) => self.e("mov\tx15, x29"),
            Some(LinkArg::OwnLink) => {
                let h = self.link_home;
                self.mem_op("ldr", "x15", "x29", h, 8);
            }
            Some(LinkArg::Outer(k)) => {
                let h = self.link_home;
                self.mem_op("ldr", "x15", "x29", h, 8);
                for _ in 1..k {
                    // The outer routine's link slot (`dpc-ir`'s
                    // `link_slot`: pointer-sized, right below the frame
                    // pointer).
                    if m68k_data() {
                        self.mem_op("ldr", "w15", "x15", -4, 4);
                        self.follow("x15");
                        continue;
                    }
                    let r = if ptr_bytes() == 4 { "w15" } else { "x15" };
                    self.e(format!("ldur\t{r}, [x15, #-{}]", ptr_bytes()));
                }
            }
        }
        // The address of a record result that comes back in registers, for a
        // second return.
        let again = (is_abnormal_call(c) && hidden.is_some_and(result_in_regs)).then(|| {
            let k = self.new_kept();
            if let Some(at) = stage[0] {
                self.e(format!("ldr\tx17, [sp, #{at}]"));
                self.keep("str", "x17", k);
            } else if let Some(&(0, t)) = held.first() {
                self.keep("str", &t.x(), k);
            }
            k
        });
        match &c.callee {
            Callee::External(s) if user() && !self.pool.user.own.contains_key(s) => {
                let i = intern(&mut self.pool.user.calls, (s.clone(), call_heading(c)));
                for l in adr_lines("x16", &local(format!("l_dpc.call.{i}"))) {
                    self.e(l);
                }
                self.e("ldr\tw17, [x16]");
                self.e("blr\tx17");
            }
            Callee::Local(s) | Callee::External(s) | Callee::Section(s) => {
                self.e(format!("bl\t{}", code_sym(s)))
            }
            Callee::Pointer(_) if user() => {
                let i = intern(&mut self.pool.user.types, call_heading(c));
                self.e(format!("mov\tw17, {}", ptr.unwrap().w()));
                for l in adr_lines("x16", &local(format!("l_dpc.type.{i}"))) {
                    self.e(l);
                }
                self.mov_imm("x11", CALL_POINTER as i64, false);
                self.e("blr\tx11");
            }
            // The kernel's: an address of code, no other.
            Callee::Pointer(_) if elf() => self.e(format!("blr\t{}", ptr.unwrap().x())),
            // An address of code, or, with its lowest bit set, of a nested
            // routine's address and static link
            // (`dpc_target::NestedPointer::Tagged`).
            Callee::Pointer(_) => {
                let p = ptr.unwrap();
                let plain = self.new_label();
                self.follow(&p.x());
                self.e(format!("tbz\t{}, #0, {plain}", p.x()));
                if m68k_data() {
                    self.mem_op("ldr", "w15", &p.x(), 3, 4);
                    self.follow("x15");
                    self.mem_op("ldr", &p.w(), &p.x(), -1, 4);
                    self.follow(&p.x());
                } else {
                    self.mem_op("ldr", "x15", &p.x(), 7, 8);
                    self.mem_op("ldr", &p.x(), &p.x(), -1, 8);
                }
                self.label(&plain);
                self.e(format!("blr\t{}", p.x()));
            }
            Callee::Fpp { .. } => unreachable!("taken above"),
        }
        // A real result in s0/d0, where the IR reads it from x0.
        match abi.and_then(|s| s.real_result) {
            Some(4) => self.e("fmov\tw0, s0"),
            Some(_) => self.e("fmov\tx0, d0"),
            None => {}
        }
        // A record result in registers, stored into its temporary, byte
        // for byte (the temporary is the result's size).
        if let Some(h) = hidden.filter(|&h| result_in_regs(h)) {
            if let Some(k) = again {
                self.keep("ldr", "x10", k);
                self.store_result_regs("x10", h);
            } else if let Some(at) = stage[0] {
                self.e(format!("ldr\tx10, [sp, #{at}]"));
                self.store_result_regs("x10", h);
            } else if let Some(&(0, t)) = held.first() {
                self.store_result_regs(&t.x(), h);
            }
        }
        if stack > 0 {
            self.e(format!("add\tsp, sp, #{stack}"));
            self.open -= stack;
        }
        if let Some(p) = ptr {
            self.pop(p);
        }
        for (_, r) in held {
            self.pop(r);
        }
        Ok(())
    }

    /// Real arithmetic: the operation words of a call of the m68k's
    /// floating point interpreter ([`Callee::Fpp`]; `dpc-ir`'s
    /// `lower/real.rs`), each done in the floating point registers: SA (the
    /// single accumulator) in s16, DA (the double) in d17, an operand in
    /// s18/d18.  The operands are `regs`, in use order: a real's address
    /// (`_a` words, a native little-endian single or double) or a value
    /// (`_v`: an integer, or a single's bits); `_i` words' constants
    /// follow in `words`, big-endian as the m68k reads them.  A `ret` word
    /// ends the sequence; a conversion to an integer or a compare leaves
    /// its result in w0, as the interpreter leaves it in D0 (the sign of
    /// the compare: -1, 0 or 1).  The library functions are libm's, both
    /// accumulators kept on the stack around the call.  Semantics as the
    /// m68k exec runner's emulation (tools/exectest/runner.c, run_fpp);
    /// owner 2026-11-26, bead domain-pascal-s6tc.
    fn fpp(&mut self, words: &[u8], regs: &[Src]) -> Res<()> {
        let mut pc = 0usize;
        let mut next = 0usize;
        // A staged operand ([`Self::call`]) is loaded into x10 for its use.
        let mut operand = |me: &mut Self| -> Res<R> {
            let r = regs.get(next).copied().ok_or_else(|| {
                Diagnostic::error(me.span, "internal: a floating point word without its operand")
            })?;
            next += 1;
            Ok(match r {
                Src::Reg(r) => r,
                Src::Staged(at) => {
                    me.e(format!("ldr\tx10, [sp, #{at}]"));
                    R(10)
                }
            })
        };
        let take = |pc: &mut usize, n: usize| -> u64 {
            let mut v = 0u64;
            for k in 0..n {
                v = (v << 8) | u64::from(*words.get(*pc + k).unwrap_or(&0));
            }
            *pc += n;
            v
        };
        // Whether the value computed last is a double: the interpreter keeps
        // SA and DA in the same registers, so `stest` and `sabs` work on
        // either (bead domain-pascal-uz5e).
        let mut double = false;
        loop {
            if pc + 2 > words.len() {
                return Err(Diagnostic::error(
                    self.span,
                    "internal: floating point words without a final operation",
                ));
            }
            let w = take(&mut pc, 2) as u16;
            let was_double = double;
            if !matches!(w, 0xFFD0 | 0x0070 | 0x006C) {
                double = matches!(w, 0x0074 | 0x0078 | 0x0084..=0x00C4 | 0x00D8 | 0x00E0 | 0x00E8
                    | 0x00F0 | 0x00F8 | 0x0100 | 0x0110 | 0x0148 | 0x014C | 0x015C | 0x0180 | 0x01D8);
            }
            // A single operand from memory or inline, into s18; a double's
            // into d18.
            macro_rules! s_mem {
                () => {{
                    let r = operand(self)?;
                    self.fp_mem(true, 18, &r.x(), 0, 4);
                }};
            }
            macro_rules! s_inl {
                () => {{
                    let b = take(&mut pc, 4);
                    self.mov_imm("w9", b as i64, false);
                    self.e("fmov\ts18, w9");
                }};
            }
            macro_rules! s_val {
                () => {{
                    let r = operand(self)?;
                    self.e(format!("fmov\ts18, {}", r.w()));
                }};
            }
            macro_rules! d_mem {
                () => {{
                    let r = operand(self)?;
                    self.fp_mem(true, 18, &r.x(), 0, 8);
                }};
            }
            macro_rules! d_inl {
                () => {{
                    let b = take(&mut pc, 8);
                    self.mov_imm("x9", b as i64, true);
                    self.e("fmov\td18, x9");
                }};
            }
            let lib = |me: &mut Self, f: &str, double: bool, two: bool| {
                me.e("stp\td16, d17, [sp, #-16]!");
                // User code: static routines ../source links into each
                // native element, a double in d0 and out of it (its answer
                // of 2026-12-24; bead domain-pascal-3wmki).
                let native = match f {
                    _ if !user() => None,
                    "exp" | "expf" => Some("native_$exp"),
                    "log" | "logf" => Some("native_$ln"),
                    "sin" | "sinf" => Some("native_$sin"),
                    "cos" | "cosf" => Some("native_$cos"),
                    "atan" | "atanf" => Some("native_$arctan"),
                    _ => {
                        me.library = true;
                        None
                    }
                };
                if let Some(f) = native {
                    me.e(if double { "fmov\td0, d17" } else { "fcvt\td0, s16" });
                    me.e(format!("bl\t{}", sym(f)));
                    me.e("ldp\td16, d17, [sp], #16");
                    me.e(if double { "fmov\td17, d0" } else { "fcvt\ts16, d0" });
                    return;
                }
                if double {
                    me.e("fmov\td0, d17");
                    if two {
                        me.e("fmov\td1, d18");
                    }
                } else {
                    me.e("fmov\ts0, s16");
                    if two {
                        me.e("fmov\ts1, s18");
                    }
                }
                me.e(format!("bl\t{}", c_sym(f)));
                me.e("ldp\td16, d17, [sp], #16");
                me.e(if double { "fmov\td17, d0" } else { "fmov\ts16, s0" });
            };
            let sign = |me: &mut Self| {
                me.e("cset\tw0, gt");
                me.e("csinv\tw0, w0, wzr, ge");
            };
            match w {
                0xFF8A => {
                    let r = operand(self)?;
                    self.fp_mem(true, 16, &r.x(), 0, 4);
                }
                0xFF6A => {
                    let r = operand(self)?;
                    self.e(format!("fmov\ts16, {}", r.w()));
                }
                // sload_i: an inline single.
                0xFFAA => {
                    s_inl!();
                    self.e("fmov\ts16, s18");
                }
                // stest: the sign of SA in w0 (-1, 0 or 1).
                0xFF34 => {
                    self.e(if was_double { "fcmp\td17, #0.0" } else { "fcmp\ts16, #0.0" });
                    sign(self);
                    return Ok(());
                }
                // sfltu32_v: an unsigned longword converted.
                0x01D4 => {
                    let r = operand(self)?;
                    self.e(format!("ucvtf\ts16, {}", r.w()));
                }
                // dfltu32_v: the same to a double.
                0x01D8 => {
                    let r = operand(self)?;
                    self.e(format!("ucvtf\td17, {}", r.w()));
                }
                // The `_v` words (a single's bits as a value) and the
                // reversed words (`x - SA`, `x / SA`) of every form.
                0x0000 | 0x000C | 0x0024 | 0x0030 | 0x0018 | 0x003C | 0x001C | 0x0020 | 0x0040
                | 0x0044 => {
                    match w {
                        0x001C | 0x0040 => s_mem!(),
                        0x0020 | 0x0044 => s_inl!(),
                        _ => s_val!(),
                    }
                    let (op, rev) = match w {
                        0x0000 => ("fadd", false),
                        0x000C => ("fsub", false),
                        0x0024 => ("fmul", false),
                        0x0030 => ("fdiv", false),
                        0x0018 | 0x001C | 0x0020 => ("fsub", true),
                        _ => ("fdiv", true),
                    };
                    if rev {
                        self.e(format!("{op}\ts16, s18, s16"));
                    } else {
                        self.e(format!("{op}\ts16, s16, s18"));
                    }
                }
                0x0048 => {
                    s_val!();
                    self.e("fcmp\ts16, s18");
                    sign(self);
                    return Ok(());
                }
                0x0130 => {
                    s_val!();
                    lib(self, "powf", false, true);
                }
                0xFFD0 | 0xFF3E => {
                    let r = operand(self)?;
                    self.fp_mem(false, 16, &r.x(), 0, 4);
                    if w == 0xFF3E {
                        return Ok(());
                    }
                }
                0x005C => {
                    let r = operand(self)?;
                    self.e(format!("scvtf\ts16, {}", r.w()));
                }
                0x0068 => {
                    self.e("fcvtzs\tw0, s16");
                    return Ok(());
                }
                0x006C | 0x00C8 => {
                    // Negated, a zero kept positive (as the interpreter).
                    let r = if was_double { "d17" } else { "s16" };
                    let l = self.new_label();
                    self.e(format!("fcmp\t{r}, #0.0"));
                    self.e(format!("b.eq\t{l}"));
                    self.e(format!("fneg\t{r}, {r}"));
                    self.label(&l);
                }
                0x0070 => self.e(if was_double { "fabs\td17, d17" } else { "fabs\ts16, s16" }),
                0x0154 => self.e("frinta\ts16, s16"),
                0x0004 | 0x0008 | 0x0010 | 0x0014 | 0x0028 | 0x002C | 0x0034 | 0x0038 => {
                    if matches!(w, 0x0008 | 0x0014 | 0x002C | 0x0038) {
                        s_inl!();
                    } else {
                        s_mem!();
                    }
                    let op = match w {
                        0x0004 | 0x0008 => "fadd",
                        0x0010 | 0x0014 => "fsub",
                        0x0028 | 0x002C => "fmul",
                        _ => "fdiv",
                    };
                    self.e(format!("{op}\ts16, s16, s18"));
                }
                0x004C | 0x0050 => {
                    if w == 0x004C {
                        s_mem!();
                    } else {
                        s_inl!();
                    }
                    self.e("fcmp\ts16, s18");
                    sign(self);
                    return Ok(());
                }
                0x0074 => {
                    let r = operand(self)?;
                    self.fp_mem(true, 17, &r.x(), 0, 8);
                }
                0x0078 => {
                    d_inl!();
                    self.e("fmov\td17, d18");
                }
                0x007C | 0x0080 => {
                    let r = operand(self)?;
                    self.fp_mem(false, 17, &r.x(), 0, 8);
                    if w == 0x0080 {
                        return Ok(());
                    }
                }
                0x0084 | 0x0088 | 0x008C | 0x0090 | 0x009C | 0x00A0 | 0x00A4 | 0x00A8 => {
                    if matches!(w, 0x0088 | 0x0090 | 0x00A0 | 0x00A8) {
                        d_inl!();
                    } else {
                        d_mem!();
                    }
                    let op = match w {
                        0x0084 | 0x0088 => "fadd",
                        0x008C | 0x0090 => "fsub",
                        0x009C | 0x00A0 => "fmul",
                        _ => "fdiv",
                    };
                    self.e(format!("{op}\td17, d17, d18"));
                }
                0x0098 => {
                    d_inl!();
                    self.e("fsub\td17, d18, d17");
                }
                // drsub_a, drdiv_a.
                0x0094 | 0x00AC => {
                    d_mem!();
                    self.e(if w == 0x0094 { "fsub\td17, d18, d17" } else { "fdiv\td17, d18, d17" });
                }
                0x00B4 | 0x00B8 => {
                    if w == 0x00B4 {
                        d_mem!();
                    } else {
                        d_inl!();
                    }
                    self.e("fcmp\td17, d18");
                    sign(self);
                    return Ok(());
                }
                0x00C4 => {
                    let r = operand(self)?;
                    self.e(format!("scvtf\td17, {}", r.w()));
                }
                // sflt16_v, dflt16_v: a signed word.
                0x0054 | 0x00BC => {
                    let r = operand(self)?;
                    self.e(format!("sxth\tw9, {}", r.w()));
                    self.e(if w == 0x0054 { "scvtf\ts16, w9" } else { "scvtf\td17, w9" });
                }
                0x00D0 => {
                    self.e("fcvtzs\tw0, d17");
                    return Ok(());
                }
                0x00D4 => self.e("fcvt\ts16, d17"),
                0x00D8 => self.e("fcvt\td17, s16"),
                0x015C => self.e("frinta\td17, d17"),
                0x0180 => {
                    d_mem!();
                    self.e("fcmp\td17, d18");
                    self.e("fcsel\td17, d17, d18, gt");
                }
                0x012C | 0x0134 => {
                    if w == 0x012C {
                        s_mem!();
                    } else {
                        s_inl!();
                    }
                    lib(self, "powf", false, true);
                }
                0x0148 | 0x014C => {
                    if w == 0x0148 {
                        d_mem!();
                    } else {
                        d_inl!();
                    }
                    lib(self, "pow", true, true);
                }
                0x00DC => self.e("fsqrt\ts16, s16"),
                0x00E0 => self.e("fsqrt\td17, d17"),
                0x00E4 => lib(self, "expf", false, false),
                0x00E8 => lib(self, "exp", true, false),
                0x00EC => lib(self, "logf", false, false),
                0x00F0 => lib(self, "log", true, false),
                0x00F4 => lib(self, "sinf", false, false),
                0x00F8 => lib(self, "sin", true, false),
                0x00FC => lib(self, "cosf", false, false),
                0x0100 => lib(self, "cos", true, false),
                0x010C => lib(self, "atanf", false, false),
                0x0110 => lib(self, "atan", true, false),
                _ => {
                    return Err(unsupported(
                        self.span,
                        format!("the floating point operation word 0x{w:04X} on aarch64 is"),
                    ))
                }
            }
        }
    }

    /// Evaluate one argument into a new register: the value, or the
    /// address passed.
    fn arg(&mut self, a: &Arg) -> Res<R> {
        match a {
            Arg::Value { value, .. } => {
                let r = self.expr(value)?;
                Ok(r)
            }
            Arg::Address { addr, .. } => {
                let av = self.addr(addr)?;
                self.materialize(av)
            }
            Arg::Temp { value, offset, low, .. } => {
                let r = self.expr(value)?;
                let av = Av {
                    base: Base::Fp,
                    off: *offset as i64,
                    align: 16,
                };
                self.store(&r.x(), av, nbytes(value.ty()));
                self.add_imm(&r.x(), "x29", (*offset + *low) as i64);
                Ok(r)
            }
            Arg::Call { call, value, .. } => {
                self.call(call)?;
                // The temporary: a hidden result's is the call's first
                // argument; a real computed for a parameter (`dpc-ir`'s
                // `real::arg`) is stored to its last, the `store_ret`
                // word's operand.
                let temp = match call.callee {
                    Callee::Fpp { .. } => call.args.last(),
                    _ => call.args.first(),
                };
                let Some(Arg::Address { addr, .. }) = temp else {
                    return Err(Diagnostic::error(
                        self.span,
                        "internal: a hidden-result call without its temporary",
                    ));
                };
                // A real by value: loaded from its temporary.
                if let Some(ty) = value {
                    return self.expr(&Expr::Load {
                        addr: addr.clone(),
                        ty: *ty,
                    });
                }
                let av = self.addr(addr)?;
                self.materialize(av)
            }
        }
    }

    // ---- statements ----

    /// A statement sequence; values below it on the evaluation stack (a
    /// `for` loop's bound) stay there.
    fn stmts(&mut self, body: &[Stmt]) -> Res<()> {
        let base = self.depth;
        for s in body {
            self.span = s.span;
            self.loc(s.span);
            self.stmt(s)?;
            debug_assert_eq!(self.depth, base, "a statement left values on the stack");
        }
        Ok(())
    }

    fn stmt(&mut self, s: &Stmt) -> Res<()> {
        match &s.kind {
            StmtKind::SetResult(e) => {
                let r = self.expr(e)?;
                match (self.f.result_slot, self.f.result) {
                    (Some(slot), Some(res)) => {
                        let av = Av {
                            base: Base::Fp,
                            off: slot as i64,
                            align: 16,
                        };
                        self.store(&r.x(), av, nbytes(res.ty));
                    }
                    _ => self.e(format!("mov\tx0, {}", r.x())),
                }
                self.pop(r);
            }
            StmtKind::Store { addr, value } if self.changed_on_page(addr, value)? => {}
            StmtKind::Store { addr, value } => {
                let v = self.expr(value)?;
                let av = self.addr(addr)?;
                self.store(&v.x(), av, nbytes(value.ty()));
                self.free(av);
                self.pop(v);
            }
            StmtKind::StoreBits {
                addr, field, value, mask,
            } if on_page(addr, field.unit.bytes()) => self.field_on_page(addr, *field, value, *mask)?,
            StmtKind::StoreBits {
                addr, field, value, mask,
            } => {
                let v = self.expr(value)?;
                let av = self.addr(addr)?;
                let t = self.push()?;
                self.load(t, av, Scalar::unsigned(field.unit));
                self.unit_order(t, field.unit);
                let bits = self.field_value(v, *field, value, *mask);
                self.e(format!(
                    "bfi\t{}, {}, #{}, #{}",
                    t.w(),
                    bits,
                    field.shift,
                    field.width
                ));
                self.unit_order(t, field.unit);
                self.store(&t.x(), av, field.unit.bytes());
                self.pop(t);
                self.free(av);
                self.pop(v);
            }
            StmtKind::StoreBitElem {
                array,
                index,
                lo,
                value,
                ..
            } => {
                let b = self.addr(array)?;
                let rb = self.materialize(b)?;
                let ri = self.expr(index)?;
                self.bit_elem_locate(rb, ri, *lo);
                self.e("mov\tw10, #1");
                self.e(format!("lsl\tw10, w10, {}", ri.w()));
                self.e(format!("ldrb\tw9, [{}]", rb.x()));
                self.e(format!(
                    "{}\tw9, w9, w10",
                    if *value { "orr" } else { "bic" }
                ));
                self.e(format!("strb\tw9, [{}]", rb.x()));
                self.pop(ri);
                self.pop(rb);
            }
            StmtKind::StoreSetMember {
                set,
                bytes,
                elem,
                value,
                only,
                guard,
            } => {
                let b = self.addr(set)?;
                let rb = self.materialize(b)?;
                if *only {
                    self.zero(rb, *bytes);
                }
                let k = self.expr(elem)?;
                let end = self.new_label();
                if *guard {
                    self.mov_imm("w16", (bytes * 8 - 1) as i64, false);
                    self.e(format!("cmp\t{}, w16", k.w()));
                    self.e(format!("b.hi\t{end}"));
                }
                self.set_bit(rb, k, *bytes, *value, on_page(set, 1));
                if *guard {
                    self.label(&end);
                }
                self.pop(k);
                self.pop(rb);
            }
            StmtKind::StoreSetRange {
                set,
                bytes,
                lo,
                hi,
                value,
                clear,
            } => {
                let b = self.addr(set)?;
                let rb = self.materialize(b)?;
                if *clear {
                    self.zero(rb, *bytes);
                }
                let h = self.expr(hi)?;
                let l = self.expr(lo)?;
                self.mov_imm("w16", (bytes * 8 - 1) as i64, false);
                self.e(format!("cmp\t{}, w16", h.w()));
                self.e(format!("csel\t{0}, {0}, w16, ls", h.w()));
                let top = self.new_label();
                let end = self.new_label();
                self.e(format!("cmp\t{}, {}", l.w(), h.w()));
                self.e(format!("b.hi\t{end}"));
                self.label(&top);
                self.set_bit(rb, l, *bytes, *value, on_page(set, 1));
                self.e(format!("cmp\t{}, {}", l.w(), h.w()));
                self.e(format!("b.hs\t{end}"));
                self.e(format!("add\t{0}, {0}, #1", l.w()));
                self.e(format!("b\t{top}"));
                self.label(&end);
                self.pop(l);
                self.pop(h);
                self.pop(rb);
            }
            StmtKind::StoreSetConst { set, bits } => {
                let b = self.addr(set)?;
                let rb = self.materialize(b)?;
                let mut off = 0i64;
                for chunk in bits.chunks(8) {
                    if chunk.len() == 8 {
                        // The bytes in memory order: the first the least
                        // significant little-endian, the most big-endian.
                        let v = if be() {
                            chunk.iter().fold(0u64, |v, &x| (v << 8) | x as u64)
                        } else {
                            chunk
                                .iter()
                                .rev()
                                .fold(0u64, |v, &x| (v << 8) | x as u64)
                        };
                        self.mov_imm("x9", v as i64, true);
                        self.mem_op_al("str", "x9", &rb.x(), off, 8, ANY_ALIGN);
                        off += 8;
                    } else {
                        for &x in chunk {
                            self.mov_imm("w9", x as i64, false);
                            self.mem_op("strb", "w9", &rb.x(), off, 1);
                            off += 1;
                        }
                    }
                }
                self.pop(rb);
            }
            StmtKind::Copy {
                dst,
                src,
                bytes,
                chars,
            } => {
                // A string constant assigned to an array of char: its text,
                // then blanks (ref p. 4-204, "unassigned chars are padded
                // with spaces").  The cell's trailing null (a string of odd
                // length takes one, to an even count) is not text, as the
                // m68k's `string_store` reads it.
                let (n, pad) = match src {
                    Addr::Const(c) if c.symbol.is_none() && *chars => {
                        let mut t = (c.bytes.len() as u32).min(*bytes);
                        if let Some(n) = c.text {
                            // A text ending in a NUL (`PoolConst::text`).
                            t = n.min(*bytes);
                        } else if c.bytes.last() == Some(&0) && t == c.bytes.len() as u32 {
                            t -= 1;
                        }
                        (t, *bytes - t)
                    }
                    _ => (*bytes, 0),
                };
                let s = self.addr(src)?;
                let rs = self.materialize(s)?;
                let d = self.addr(dst)?;
                let rd = self.materialize(d)?;
                self.copy_mem(&rd.x(), &rs.x(), n);
                if pad > 0 {
                    let mut pad = pad;
                    if user() && pad >= 2 {
                        // Eight at a time: any address will do.
                        self.e("mov\tx11, #0x2020202020202020");
                        if pad > 64 {
                            let l = self.new_label();
                            self.mov_imm("x12", (pad / 8) as i64, true);
                            self.label(&l);
                            self.e(format!("str\tx11, [{}], #8", rd.x()));
                            self.e("subs\tx12, x12, #1");
                            self.e(format!("b.ne\t{l}"));
                            pad %= 8;
                        }
                        for (k, st, r) in [(8, "str", "x11"), (4, "str", "w11"), (2, "strh", "w11")] {
                            while pad >= k {
                                self.e(format!("{st}\t{r}, [{}], #{k}", rd.x()));
                                pad -= k;
                            }
                        }
                    } else {
                        self.e("mov\tw11, #0x20");
                    }
                    for _ in 0..pad {
                        self.e(format!("strb\tw11, [{}], #1", rd.x()));
                    }
                }
                self.pop(rd);
                self.pop(rs);
            }
            // `varying := varying` (ref p. 4-205): the length word, the
            // current length's characters and the trailing null, byte by
            // byte (bead domain-pascal-gttw).
            StmtKind::VaryingCopy { dst, src, .. } => {
                let s = self.addr(src)?;
                let rs = self.materialize(s)?;
                let d = self.addr(dst)?;
                let rd = self.materialize(d)?;
                let top = self.new_label();
                self.mem_op("ldrh", "w12", &rs.x(), 0, 2);
                self.e("add\tx12, x12, #3");
                self.label(&top);
                self.e(format!("ldrb\tw11, [{}], #1", rs.x()));
                self.e(format!("strb\tw11, [{}], #1", rd.x()));
                self.e("subs\tx12, x12, #1");
                self.e(format!("b.ne\t{top}"));
                self.pop(rd);
                self.pop(rs);
            }
            StmtKind::Call(c) => self.call(c)?,
            StmtKind::Fill {
                start,
                count,
                value,
            } => {
                let v = self.expr(value)?;
                let a = self.addr(start)?;
                let ra = self.materialize(a)?;
                let n = nbytes(value.ty());
                if m68k_data() && n > 1 {
                    let r = if n == 8 { v.x() } else { v.w() };
                    self.e(format!("{}\t{r}, {r}", if n == 2 { "rev16" } else { "rev" }));
                }
                let top = self.new_label();
                self.mov_imm("x12", *count as i64, true);
                self.label(&top);
                let (op, reg) = match n {
                    1 => ("strb", v.w()),
                    2 => ("strh", v.w()),
                    4 => ("str", v.w()),
                    _ => ("str", v.x()),
                };
                self.e(format!("{op}\t{reg}, [{}], #{n}", ra.x()));
                self.e("subs\tx12, x12, #1");
                self.e(format!("b.ne\t{top}"));
                self.pop(ra);
                self.pop(v);
            }
            StmtKind::If { cond, then_, else_ } => {
                let other = self.new_label();
                self.jump_if(cond, false, &other)?;
                self.stmts(then_)?;
                if else_.is_empty() {
                    self.label(&other);
                } else {
                    let end = self.new_label();
                    self.e(format!("b\t{end}"));
                    self.label(&other);
                    self.stmts(else_)?;
                    self.label(&end);
                }
            }
            StmtKind::Repeat { body, until } => {
                let top = self.new_label();
                let test = self.new_label();
                let exit = self.new_label();
                self.label(&top);
                self.loops.push((test.clone(), exit.clone()));
                self.stmts(body)?;
                self.loops.pop();
                self.label(&test);
                // `-g`: the test takes the line the statement ends on,
                // its `until` condition's.
                if let Some(d) = self.dbg {
                    self.loc_at(d.end_of(s.span), "");
                }
                match until {
                    Some(c) => self.jump_if(c, false, &top)?,
                    None => self.e(format!("b\t{top}")),
                }
                self.label(&exit);
            }
            StmtKind::While { cond, body } => {
                let top = self.new_label();
                let test = self.new_label();
                let exit = self.new_label();
                self.e(format!("b\t{test}"));
                self.label(&top);
                self.loops.push((test.clone(), exit.clone()));
                self.stmts(body)?;
                self.loops.pop();
                self.label(&test);
                // `-g`: the test takes the `while`'s line again.
                self.loc(s.span);
                self.jump_if(cond, true, &top)?;
                self.label(&exit);
            }
            StmtKind::For(l) => self.for_loop(l)?,
            StmtKind::Exit => {
                let (_, exit) = self.loops.last().cloned().ok_or_else(|| {
                    Diagnostic::error(self.span, "internal: `exit` outside a loop")
                })?;
                self.e(format!("b\t{exit}"));
            }
            StmtKind::Next => {
                let (next, _) = self.loops.last().cloned().ok_or_else(|| {
                    Diagnostic::error(self.span, "internal: `next` outside a loop")
                })?;
                self.e(format!("b\t{next}"));
            }
            StmtKind::Case {
                selector,
                arms,
                otherwise,
            } => {
                let t = selector.ty();
                let s = self.expr(selector)?;
                let end = self.new_label();
                let other = self.new_label();
                let arm_labels: Vec<String> = arms.iter().map(|_| self.new_label()).collect();
                for (arm, l) in arms.iter().zip(&arm_labels) {
                    for &v in &arm.labels {
                        let bits = Self::const_bits(v, t);
                        self.cmp_imm(s, bits, t);
                        self.e(format!("b.eq\t{l}"));
                    }
                }
                self.pop(s);
                self.e(format!("b\t{other}"));
                for (arm, l) in arms.iter().zip(&arm_labels) {
                    self.label(l);
                    self.stmts(&arm.body)?;
                    self.e(format!("b\t{end}"));
                }
                self.label(&other);
                if let Some(o) = otherwise {
                    self.stmts(o)?;
                }
                self.label(&end);
            }
            StmtKind::Return => {
                let r = self.ret.clone();
                self.e(format!("b\t{r}"));
            }
            // Domain/OS: PSTATE's I bit, as `set_sr` above.
            StmtKind::Disable if elf() => self.e("msr\tdaifset, #2"),
            StmtKind::Enable if elf() => self.e("msr\tdaifclr, #2"),
            StmtKind::Disable | StmtKind::Enable => {
                return Err(unsupported(
                    self.span,
                    "`disable`/`enable` (ref Appendix E, supervisor instructions) are",
                ))
            }
            StmtKind::Discard(e) => {
                let r = self.expr(e)?;
                self.pop(r);
            }
            StmtKind::Label(n) => {
                let l = local(format!("L{}_g{n}", self.idx));
                self.label(&l);
                if self.f.nonlocal_labels.contains(n) {
                    // A non-local `goto`'s target (ref "Goto", p. 4-97):
                    // the run time's PAS_$NLG2 arrives with x29 the
                    // routine's frame; the stack pointer is set back from
                    // it (the frame's size, known after the body: patched
                    // in [`Self::function`]).
                    let s = sym(&dpc_ir::nonlocal_label_symbol(&self.f.symbol, *n));
                    self.label(&s);
                    self.e(NLG_SP);
                }
            }
            StmtKind::Goto(n) => {
                let l = local(format!("L{}_g{n}", self.idx));
                self.e(format!("b\t{l}"));
            }
        }
        Ok(())
    }

    /// `cmp r, #bits` for a value of type `t`.
    fn cmp_imm(&mut self, r: R, bits: i64, t: Scalar) {
        let v = r.v(t);
        if (0..4096).contains(&bits) {
            self.e(format!("cmp\t{v}, #{bits}"));
        } else {
            let tmp = if nbytes(t) == 8 { "x16" } else { "w16" };
            self.mov_imm(tmp, bits, nbytes(t) == 8);
            self.e(format!("cmp\t{v}, {tmp}"));
        }
    }

    /// Clear `bytes` bytes at the address in `rb`.
    fn zero(&mut self, rb: R, bytes: u32) {
        let mut off = 0i64;
        let end = bytes as i64;
        while off + 8 <= end {
            self.mem_op_al("str", "xzr", &rb.x(), off, 8, ANY_ALIGN);
            off += 8;
        }
        while off < end {
            self.mem_op("strb", "wzr", &rb.x(), off, 1);
            off += 1;
        }
    }

    /// Set (`value`) or clear member `k` of the set of `bytes` bytes at the
    /// address in `rb` (ref 3.9.3 Figure 3-6).  `page`: by the kernel's
    /// page ([`on_page`]), its byte the operand's.
    fn set_bit(&mut self, rb: R, k: R, bytes: u32, value: bool, page: bool) {
        self.mov_imm("w16", (bytes * 8 - 1) as i64, false);
        self.e(format!("sub\tw16, w16, {}", k.w()));
        self.e("lsr\tw16, w16, #3");
        if page {
            self.e(format!("add\tx0, {}, w16, uxtw", rb.x()));
            self.e(format!("and\tw17, {}, #7", k.w()));
            self.e("mov\tw1, #1");
            self.e("lsl\tw1, w1, w17");
            let c = if value { Change::Set } else { Change::Clear };
            self.count(c, 1);
            return;
        }
        self.e(format!("add\tx16, {}, w16, uxtw", rb.x()));
        self.e("ldrb\tw9, [x16]");
        self.e(format!("and\tw17, {}, #7", k.w()));
        self.e("mov\tw10, #1");
        self.e("lsl\tw10, w10, w17");
        self.e(format!(
            "{}\tw9, w9, w10",
            if value { "orr" } else { "bic" }
        ));
        self.e("strb\tw9, [x16]");
    }

    /// A `for` loop (ref "For", pp. 4-88..4-90; [`ForLoop`]): `from` and
    /// `to` evaluated once; the guard and the number of passes computed in
    /// 64 bits on the values extended by their own signs, so a bound
    /// outside the index's type gives the passes it names (as the m68k's
    /// `dbf` count does; tests/exec/for_ubound.pas); the index stepped
    /// after each pass, so after the loop ends normally it is one past
    /// `to`, at its own width.
    /// A `for` bound as a 64-bit integer: its value extended by its own
    /// sign, a bound converted to the index's type only by sign keeping
    /// its own, and a word or byte sum, difference or negation computed on
    /// the operands so extended, so that it keeps a value outside the word
    /// (ref 4.3.1, p. 4-5: operands smaller than 32 bits computed with 32
    /// bits of precision "when necessary to achieve correct arithmetic";
    /// reference-clarifications 47; tests/exec-a64/for_exact.pas).
    fn bound64(&mut self, e: &Expr) -> Res<R> {
        fn peel(e: &Expr) -> &Expr {
            match e {
                Expr::Convert { value, ty, .. } if nbytes(value.ty()) == nbytes(*ty) => peel(value),
                e => e,
            }
        }
        let e = peel(e);
        match e {
            Expr::Binary {
                op: op @ (BinOp::Add | BinOp::Sub),
                lhs,
                rhs,
                ty,
            } if nbytes(*ty) <= 2 && !ty.pointer => {
                let l = self.bound64(lhs)?;
                let r = self.bound64(rhs)?;
                let m = if *op == BinOp::Add { "add" } else { "sub" };
                self.e(format!("{m}\t{0}, {0}, {1}", l.x(), r.x()));
                self.pop(r);
                Ok(l)
            }
            Expr::Unary {
                op: UnOp::Neg,
                operand,
                ty,
            } if nbytes(*ty) <= 2 && !ty.pointer => {
                let r = self.bound64(operand)?;
                self.e(format!("neg\t{0}, {0}", r.x()));
                Ok(r)
            }
            _ => {
                let r = self.expr(e)?;
                self.ext64(&r.x(), r, e.ty());
                Ok(r)
            }
        }
    }

    /// [`Self::bound64`]; `signed`: a longword, widened by its sign
    /// whatever its type ([`Self::for_loop`]).
    fn for_bound(&mut self, e: &Expr, signed: bool) -> Res<R> {
        if !signed {
            return self.bound64(e);
        }
        let r = self.expr(e)?;
        self.ext64(&r.x(), r, Scalar::signed(Width::Long));
        Ok(r)
    }

    fn for_loop(&mut self, l: &ForLoop) -> Res<()> {
        let at = self.span;
        let ity = l.index.ty;
        let idx = l.home.clone().unwrap_or(Addr::Frame(l.index.offset));
        // A signed longword and one of `0..2147483647`: both widened by the
        // sign.  No value of the subrange changes; one outside it, the same
        // bits in both bounds, gives one pass as on the m68k, not 2**32 + 1
        // (Reported by ../source: /etc/chuvol's `badspot_$read_lv`, a
        // damaged label; bead domain-pascal-vhiay).  Two unsigned bounds
        // compare unsigned, as there.
        let long = |e: &Expr, sign| {
            nbytes(e.ty()) == 4 && e.ty().sign == sign && !matches!(e, Expr::Const { .. })
        };
        let mixed = long(&l.from, Sign::Signed) && long(&l.to, Sign::Unsigned)
            || long(&l.from, Sign::Unsigned) && long(&l.to, Sign::Signed);
        let vf = self.for_bound(&l.from, mixed)?;
        // A local index is set before the guard ([`ForLoop`]); one kept in
        // memory elsewhere only when the loop runs, so an empty range
        // leaves it as it was (RINGLOG_$CNTL's nested 0xE721EC `bmi`
        // before 0xE721F0 `move.w #1,(-2,A2)`; tests/exec/for_home.pas).
        if l.home.is_none() {
            let av = self.addr(&idx)?;
            self.store(&vf.x(), av, nbytes(ity));
            self.free(av);
        }
        let vt = self.for_bound(&l.to, mixed)?;
        let exit = self.new_label();
        let top = self.new_label();
        let step = self.new_label();
        self.e(format!("mov\tx9, {}", vf.x()));
        self.e(format!("mov\tx10, {}", vt.x()));
        self.e("cmp\tx9, x10");
        self.e(format!("b.{}\t{exit}", if l.down { "lt" } else { "gt" }));
        if l.home.is_some() {
            let av = self.addr(&idx)?;
            self.store(&vf.x(), av, nbytes(ity));
            self.free(av);
        }
        // The passes after the first, in `vf`'s register for the loop.
        if l.down {
            self.e(format!("sub\t{}, x9, x10", vf.x()));
        } else {
            self.e(format!("sub\t{}, x10, x9", vf.x()));
        }
        self.pop(vt);
        let (start, twice) = (self.code.len(), self.twice);
        self.counts += 1;
        self.label(&top);
        self.loops.push((step.clone(), exit.clone()));
        self.stmts(&l.body)?;
        self.loops.pop();
        self.counts -= 1;
        // With a call that may come back twice in the body, the count is in
        // the frame: a cleanup handler finds how many passes are left when
        // it runs, not when it was set (bead domain-pascal-l8rpl; as in
        // Apollo's code, Reported by ../source: /lib/awslib
        // uet_$static_cleanup).  `dpc-ir` does the same for a body that a
        // nested routine's `goto` reaches.
        let left = (self.twice != twice).then(|| self.new_kept());
        if let Some(k) = left {
            self.keep("str", &vf.x(), k);
            let store = self.code.pop().expect("just made");
            self.code.insert(start, store);
        }
        self.label(&step);
        // `-g`: the step takes the `for`'s line again.
        self.loc(at);
        let av = self.addr(&idx)?;
        let t = self.load_reg(av)?;
        self.load(t, av, ity);
        let w = t.w();
        self.e(format!("{}\t{w}, {w}, #1", if l.down { "sub" } else { "add" }));
        // The address again: a register base was overwritten by the load.
        let av = self.addr(&idx)?;
        self.store(&t.x(), av, nbytes(ity));
        self.free(av);
        self.pop(t);
        if let Some(k) = left {
            self.keep("ldr", &vf.x(), k);
        }
        self.e(format!("cbz\t{}, {exit}", vf.x()));
        self.e(format!("sub\t{0}, {0}, #1", vf.x()));
        if let Some(k) = left {
            self.keep("str", &vf.x(), k);
        }
        self.e(format!("b\t{top}"));
        self.label(&exit);
        self.pop(vf);
        Ok(())
    }
}

/// The 32-bit view of register name `r` (`x9` -> `w9`).
fn w_of(r: &str) -> String {
    match r.strip_prefix('x') {
        Some(n) => format!("w{n}"),
        None => r.to_string(),
    }
}

/// The 64-bit view of register name `r`.
fn x_of(r: &str) -> String {
    match r.strip_prefix('w') {
        Some(n) => format!("x{n}"),
        None => r.to_string(),
    }
}

/// The parameters on the stack, by value or the address of one: frame
/// offset and size.
fn stack_params(f: &Function) -> Vec<(i64, u32)> {
    let mut v: Vec<(i64, u32)> = f
        .value_params
        .iter()
        .map(|p| (p.offset as i64, nbytes(p.ty)))
        .chain(f.address_params.iter().map(|&o| (o as i64, 4)))
        .chain(f.param_copies.iter().map(|c| (c.slot as i64, 4)))
        .filter(|&(o, _)| o >= 16 + 8 * 8)
        .collect();
    v.sort();
    v.dedup();
    v
}

/// The argument slots routine `f` uses (8 bytes each from x29+16): those
/// of its parameters and of everything its body and its nested routines
/// read above the frame record.
fn arg_slots(f: &Function) -> u32 {
    let mut max = 0i64;
    let mut note = |o: i64| {
        if o >= 16 {
            max = max.max((o - 16) / 8 + 1);
        }
    };
    for p in &f.value_params {
        note(p.offset as i64);
    }
    for &o in &f.address_params {
        note(o as i64);
    }
    for c in &f.param_copies {
        note(c.slot as i64);
    }
    for &(o, _) in &f.uplevel_refs {
        note(o as i64);
    }
    if let Some(o) = f.result_slot {
        note(o as i64);
    }
    let mut frames = Vec::new();
    for s in &f.body {
        stmt_frames(s, &mut frames);
    }
    for o in frames {
        note(o as i64);
    }
    max as u32
}

fn stmt_frames(s: &Stmt, out: &mut Vec<i32>) {
    match &s.kind {
        StmtKind::SetResult(e) | StmtKind::Discard(e) => expr_frames(e, out),
        StmtKind::Store { addr, value } | StmtKind::StoreBits { addr, value, .. } => {
            addr_frames(addr, out);
            expr_frames(value, out);
        }
        StmtKind::StoreBitElem { array, index, .. } => {
            addr_frames(array, out);
            expr_frames(index, out);
        }
        StmtKind::StoreSetMember { set, elem, .. } => {
            addr_frames(set, out);
            expr_frames(elem, out);
        }
        StmtKind::StoreSetRange { set, lo, hi, .. } => {
            addr_frames(set, out);
            expr_frames(lo, out);
            expr_frames(hi, out);
        }
        StmtKind::StoreSetConst { set, .. } => addr_frames(set, out),
        StmtKind::Copy { dst, src, .. } | StmtKind::VaryingCopy { dst, src, .. } => {
            addr_frames(dst, out);
            addr_frames(src, out);
        }
        StmtKind::Call(c) => call_frames(c, out),
        StmtKind::Fill { start, value, .. } => {
            addr_frames(start, out);
            expr_frames(value, out);
        }
        StmtKind::If { cond, then_, else_ } => {
            cond_frames(cond, out);
            then_.iter().chain(else_).for_each(|s| stmt_frames(s, out));
        }
        StmtKind::Repeat { body, until } => {
            body.iter().for_each(|s| stmt_frames(s, out));
            if let Some(c) = until {
                cond_frames(c, out);
            }
        }
        StmtKind::While { cond, body } => {
            cond_frames(cond, out);
            body.iter().for_each(|s| stmt_frames(s, out));
        }
        StmtKind::For(l) => {
            out.push(l.index.offset);
            if let Some(h) = &l.home {
                addr_frames(h, out);
            }
            expr_frames(&l.from, out);
            expr_frames(&l.to, out);
            l.body.iter().for_each(|s| stmt_frames(s, out));
        }
        StmtKind::Case {
            selector,
            arms,
            otherwise,
        } => {
            expr_frames(selector, out);
            arms.iter()
                .flat_map(|a| &a.body)
                .chain(otherwise.iter().flatten())
                .for_each(|s| stmt_frames(s, out));
        }
        StmtKind::Exit
        | StmtKind::Next
        | StmtKind::Return
        | StmtKind::Disable
        | StmtKind::Enable
        | StmtKind::Label(_)
        | StmtKind::Goto(_) => {}
    }
}

fn call_frames(c: &Call, out: &mut Vec<i32>) {
    for a in &c.args {
        match a {
            Arg::Value { value, .. } => expr_frames(value, out),
            Arg::Address { addr, .. } => addr_frames(addr, out),
            Arg::Temp { value, offset, .. } => {
                out.push(*offset);
                expr_frames(value, out);
            }
            Arg::Call { call, .. } => call_frames(call, out),
        }
    }
    if let Callee::Pointer(e) = &c.callee {
        expr_frames(e, out);
    }
}

fn cond_frames(c: &Cond, out: &mut Vec<i32>) {
    match c {
        Cond::Compare { lhs, rhs, .. } => {
            expr_frames(lhs, out);
            expr_frames(rhs, out);
        }
        Cond::Test(e) | Cond::Odd(e) => expr_frames(e, out),
        Cond::Not(c) => cond_frames(c, out),
        Cond::AndThen(a, b) | Cond::OrElse(a, b) | Cond::And(a, b) | Cond::Or(a, b) => {
            cond_frames(a, out);
            cond_frames(b, out);
        }
        Cond::Block { lhs, rhs, .. } => {
            addr_frames(lhs, out);
            addr_frames(rhs, out);
        }
        Cond::SetEmpty { set, .. } => addr_frames(set, out),
    }
}

fn expr_frames(e: &Expr, out: &mut Vec<i32>) {
    match e {
        Expr::Const { .. } => {}
        Expr::Load { addr, .. } | Expr::Bits { addr, .. } | Expr::AddrOf(addr) => {
            addr_frames(addr, out)
        }
        Expr::BitElem { array, index, .. } => {
            addr_frames(array, out);
            expr_frames(index, out);
        }
        Expr::SetMember { elem, set, .. } => {
            expr_frames(elem, out);
            expr_frames(set, out);
        }
        Expr::SetMemberAt { elem, set, .. } => {
            expr_frames(elem, out);
            addr_frames(set, out);
        }
        Expr::SetOp { lhs, rhs, .. } | Expr::Binary { lhs, rhs, .. } => {
            expr_frames(lhs, out);
            expr_frames(rhs, out);
        }
        Expr::SetOf { elem: x, .. }
        | Expr::Unary { operand: x, .. }
        | Expr::Convert { value: x, .. }
        | Expr::SetSr(x) => expr_frames(x, out),
        Expr::Call { call, .. } => call_frames(call, out),
        Expr::Test(c) => cond_frames(c, out),
    }
}

fn addr_frames(a: &Addr, out: &mut Vec<i32>) {
    match a {
        Addr::Frame(o) => out.push(*o),
        Addr::Indirect { base, .. } => expr_frames(base, out),
        Addr::Index { base, index, .. } => {
            addr_frames(base, out);
            expr_frames(index, out);
        }
        Addr::Volatile { addr, .. } => addr_frames(addr, out),
        Addr::Enclosing(_)
        | Addr::Symbol { .. }
        | Addr::Const(_)
        | Addr::Static(_)
        | Addr::OtherStatic { .. } => {}
    }
}
