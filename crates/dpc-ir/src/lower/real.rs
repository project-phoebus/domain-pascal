//! Real arithmetic (ref 3.3, 4.3; no kernel site): every real computation
//! is a call of the Pascal run time's software floating point interpreter,
//! syslib's fpp.asm of SR10.2 ([`Callee::Fpp`]): `jsr fpp_$` and the
//! operation words after it, the operands pushed before, last-used first
//! (../source evidence/lib/syslib/fpp.codegen.md, "The interpreter"; the
//! words of fpp_ops.tsv there).  The interpreter has two accumulators, SA
//! (a single) and DA (a double).  The words are given here in their
//! canonical form: a sequence that begins by loading SA (`sload_a`,
//! `sload_v`, `sload_i`) keeps that word, which the m68k selector folds
//! into the entries fpp_$esla, fpp_$eslv and fpp_$eslc (`dpc-m68k`'s
//! `isel.rs`, `call`).
//!
//! **Single precision (`real`): the forms of the SR10.2 /com Pascal
//! programs** (bead domain-pascal-m1i5; codegen-patterns 8.9, "Real
//! arithmetic"; the survey of every /com binary importing fpp_$: lst,
//! lvolfs, db's vol_subs.pas, prf's prf_dia.pas, with the FORTRAN programs
//! dcalc, ed, fmt, fserr and macro for the shared back end):
//!
//! - Operands: a single variable is pushed by value and used with the
//!   `_v` word (/com/lst 0x8946 `sadd_v`, 0x91FC `smul_v`, 0x9200
//!   `srsub_v`, 0x92E6 `sdiv_v`; /com/db 0x24530 `srdiv_v`); a frame
//!   temporary by address with the `_a` word (/com/lst 0x89AA `sdiv_a`,
//!   /com/lvolfs 0x88F0); a constant inline as a 4-byte single with the
//!   `_i` word (/com/lvolfs 0x88EA `smul_i 0x42C80000`, /com/db 0x24608).
//!   An integer is pushed by value and converted, `sfltu32_v` when its
//!   value is unsigned (a `linteger`, a sum or product of them: /com/lst
//!   0x8944, 0x93D6; /com/db 0x24512), else `sflt32_v` (/com/lvolfs
//!   0x8210, /com/prf 0xCAEA).
//! - Order: in `l op r`, a variable or constant `r` is the operand of
//!   `op` after `l` is loaded; a computed `r` with a variable or constant
//!   `l` is loaded first and `l` taken by the reversed word (`srsub`,
//!   `srdiv`; `sadd`, `smul` as they are: /com/lst 0x8946, 0x9200, /com/db
//!   0x24530); two computed operands: one first into a temporary
//!   (`sstore_a`), then the other, then `op_a` of the temporary: `l` of
//!   `+` and `*` (/lib/gprlib gsr_text 0x3E164) unless only `r` converts
//!   an integer, and is no more than that (0x3EE8C), `r` of `-` and `/`
//!   (0x3E1A6, 0x3E32C; /com/lst 0x89A4..0x89AA).
//! - A function's result is stored into a temporary before the sequence
//!   (`move.l D0,(-8,A6)`), the calls in the order of the operands'
//!   evaluation, and loaded from it (/com/lvolfs 0x88C2..0x88E4: the
//!   right operand's call first, at -8, the left's at -12).
//! - An assignment computes into a temporary (`sstore_a_ret`) and copies
//!   it to the variable with `move.l` (/com/lst 0x894A, 0x89AE, 0x9162;
//!   /com/lvolfs 0x88F4; /com/db 0x24516; /com/prf 0xCAEE, 0xBDDA); a
//!   function's result goes from the temporary to the result's frame
//!   home and from there to D0 (/com/lvolfs 0x8214..0x821A).
//! - The temporaries are 4-byte frame slots below the frame's other
//!   objects, allocated as the sequence uses them, the result's last, and
//!   freed at the end of the statement, the last freed reused first
//!   (/com/lst fu_$list_tree: -200 and -204 alternating, 0x893E..0x8B1A).
//! - `x > 0.0` and the other relations against 0.0: `stest`, its
//!   condition codes branched on (/com/lst 0x92CA `eslv; stest; ble`).
//! - `round(x)`: `sanint; sfix32` (/com/prf 0xAAC2).
//! - An integer quotient `i / j` is a single (`dpc-sema`; /com/lst 0x899E);
//!   a real constant with a single is a single (ref 3.3.3, p. 3-7).
//!
//! Not seen in those programs, best effort with a warning: a constant
//! loaded first (`sload_i`, fpp_$eslc, which no /com program imports), a
//! constant as the reversed operand, `**`, negation, `abs`, `sqr` and the
//! functions other than `sqrt`, a 16- or 8-bit integer converted (FORTRAN's
//! /com/fserr 0x8628 pushes a word for `sflt16_v`; not seen in Pascal),
//! a compare with anything but 0.0 (`scmp`), a plain copy of one single
//! variable to another, a single function's result inside a condition or
//! an argument (no statement to store it before: pushed as a value for
//! `sload_v`), a real computed for a by-address parameter.
//!
//! **Double precision**: `d := s` (`eslv; stod; dstore_a_ret` into an
//! 8-byte temporary, copied with `lea; move.l (A0)+` twice: /com/prf
//! 0xA87E..0xA88C) and `s := d` (`dload_a; dtos`, /com/prf 0xBDD2) are
//! seen; the rest is best effort, the DOMAIN C compiler's forms (Pascal
//! Rev 8.89, as domain-c reported them): a double variable by address
//! (`dload_a`, `d<op>_a`), constants as 8-byte doubles (`dload_i`,
//! `d<op>_i`), a computed right operand through a temporary.

use super::*;
use std::cell::RefCell;

/// The accumulator a value is in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Prec {
    S,
    D,
}

/// The operation words (fpp_ops.tsv's `op`).
pub(super) mod op {
    pub const S_LOAD_A: u16 = 0xFF8A;
    pub const S_LOAD_V: u16 = 0xFF6A;
    pub const S_LOAD_I: u16 = 0xFFAA;
    pub const S_STORE_A: u16 = 0xFFD0;
    pub const S_STORE_RET: u16 = 0xFF3E;
    pub const S_TEST: u16 = 0xFF34;
    pub const S_FLT16_V: u16 = 0x0054;
    pub const D_FLT16_V: u16 = 0x00BC;
    pub const S_FLT32_V: u16 = 0x005C;
    pub const S_FLTU32_V: u16 = 0x01D4;
    pub const S_FIX32: u16 = 0x0068;
    pub const S_NEG: u16 = 0x006C;
    pub const S_ABS: u16 = 0x0070;
    pub const S_ANINT: u16 = 0x0154;
    pub const D_LOAD_A: u16 = 0x0074;
    pub const D_LOAD_I: u16 = 0x0078;
    pub const D_STORE_A: u16 = 0x007C;
    pub const D_STORE_RET: u16 = 0x0080;
    pub const D_FLT32_V: u16 = 0x00C4;
    pub const D_FLTU32_V: u16 = 0x01D8;
    pub const D_FIX32: u16 = 0x00D0;
    pub const D_ANINT: u16 = 0x015C;
    pub const DTOS: u16 = 0x00D4;
    pub const STOD: u16 = 0x00D8;
}

/// A single operation's `_v`, `_a` and `_i` words (fpp_ops.tsv).
fn s_words(op: BinOp) -> Option<[u16; 3]> {
    Some(match op {
        BinOp::Add => [0x0000, 0x0004, 0x0008],
        BinOp::Sub => [0x000C, 0x0010, 0x0014],
        BinOp::Mul => [0x0024, 0x0028, 0x002C],
        BinOp::RealDiv => [0x0030, 0x0034, 0x0038],
        // `**`: spow_v/spow_a/spow_i (`exp(x * ln SA)`).
        BinOp::Pow => [0x0130, 0x012C, 0x0134],
        _ => return None,
    })
}

/// The words of `op` with its operands exchanged (`x op SA`): `sadd` and
/// `smul` themselves, `srsub`, `srdiv`.
fn s_reversed(op: BinOp) -> Option<[u16; 3]> {
    Some(match op {
        BinOp::Add | BinOp::Mul => s_words(op)?,
        BinOp::Sub => [0x0018, 0x001C, 0x0020],
        BinOp::RealDiv => [0x003C, 0x0040, 0x0044],
        _ => return None,
    })
}

/// The `_a` word of the operation whose `_a` word is `w` with its operands
/// exchanged.
pub(super) fn s_reversed_word(w: u16) -> Option<u16> {
    [BinOp::Add, BinOp::Mul, BinOp::Sub, BinOp::RealDiv]
        .into_iter()
        .find_map(|b| {
            let (x, y) = (s_words(b)?[1], s_reversed(b)?[1]);
            (w == x).then_some(y).or((w == y).then_some(x))
        })
}

/// The entry of a sequence whose first word is `first`, as the selector
/// names it.
pub(super) fn entry_of(entry: &str, first: u16) -> String {
    match first {
        op::S_LOAD_A => format!("{entry}ESLA"),
        op::S_LOAD_V => format!("{entry}ESLV"),
        op::S_LOAD_I => format!("{entry}ESLC"),
        _ => entry.to_string(),
    }
}

/// scmp_v, scmp_a, scmp_i.
const S_CMP: [u16; 3] = [0x0048, 0x004C, 0x0050];

/// `+ - * /` and `**` in double: the `_a` and `_i` words.
fn d_words(op: BinOp) -> Option<(u16, u16)> {
    Some(match op {
        BinOp::Add => (0x0084, 0x0088),
        BinOp::Sub => (0x008C, 0x0090),
        BinOp::Mul => (0x009C, 0x00A0),
        BinOp::RealDiv => (0x00A4, 0x00A8),
        BinOp::Pow => (0x0148, 0x014C),
        _ => return None,
    })
}

/// The precision of a real type, `None` for another type.
pub(super) fn prec_of(p: &Program, ty: TypeId) -> Option<Prec> {
    match p.types.kind(p.types.canon(ty)) {
        TypeKind::Real { size: 4 } => Some(Prec::S),
        TypeKind::Real { .. } => Some(Prec::D),
        _ => None,
    }
}

/// The precision a compare of `a` and `b` is done in: a single when one
/// is a single and the other is not a double variable or expression (a
/// real constant takes the single's precision, ref 3.3.3, p. 3-7), else
/// a double.
fn common(p: &Program, a: &SExpr, b: &SExpr) -> Prec {
    let double = |e: &SExpr| prec_of(p, e.ty) == Some(Prec::D) && number(e).is_none();
    let single = |e: &SExpr| prec_of(p, e.ty) == Some(Prec::S);
    if !double(a) && !double(b) && (single(a) || single(b)) {
        Prec::S
    } else {
        Prec::D
    }
}

// ---- the temporaries ----

/// The pseudo frame offset of the first floating point temporary
/// ([`place_temps`]): outside any frame, below the result temporaries'.
pub(super) const REAL_TEMP_BASE: i32 = -0x7000_0000;

/// The floating point temporaries of the routine being lowered: their
/// slots (size, distance of the slot's bottom from the pool's top), the
/// free ones (the last freed last) and those in use by the statement.
#[derive(Default)]
struct Pool {
    slots: Vec<(u32, u32)>,
    free: Vec<usize>,
    busy: Vec<usize>,
    bytes: u32,
}

thread_local! {
    static POOL: RefCell<Pool> = RefCell::new(Pool::default());
}

/// A new routine: no temporaries.
pub(super) fn reset_temps() {
    POOL.with(|p| *p.borrow_mut() = Pool::default());
}

/// The end of a statement: its temporaries freed, in the order they were
/// taken, so that the last one taken is reused first (/com/lst
/// fu_$list_tree: `per_file := fstore / nfiles` takes -200 for the
/// divisor and -204 for the result, the next statement's result is -204,
/// 0x899E, 0x89D6; and so on alternating to 0x8B1A).
pub(super) fn end_stmt() {
    POOL.with(|p| {
        let mut p = p.borrow_mut();
        let busy = std::mem::take(&mut p.busy);
        p.free.extend(busy);
    });
}

/// A temporary of `bytes` bytes for the statement being lowered: the free
/// slot of that size freed last, or a new one below the others.
pub(super) fn pool_temp(bytes: u32) -> Addr {
    POOL.with(|p| {
        let mut p = p.borrow_mut();
        let k = match p.free.iter().rposition(|&k| p.slots[k].0 == bytes) {
            Some(i) => p.free.remove(i),
            None => {
                p.bytes += bytes;
                let at = p.bytes;
                p.slots.push((bytes, at));
                p.slots.len() - 1
            }
        };
        p.busy.push(k);
        Addr::Frame(REAL_TEMP_BASE - k as i32)
    })
}

/// The sizes of the routine's temporaries, by number.
pub(super) fn temp_sizes() -> Vec<u32> {
    POOL.with(|p| p.borrow().slots.iter().map(|s| s.0).collect())
}

/// Other slots for the routine's temporaries ([`super::keep`]).
pub(super) fn set_slots(slots: Vec<(u32, u32)>) {
    POOL.with(|p| p.borrow_mut().slots = slots);
}

/// Give the floating point temporaries their frame offsets, right below
/// the frame of `frame` bytes (its locals, result and `with` slots),
/// longword aligned, and return the frame size with them (`frame` when
/// there are none).  The image's temporaries lie below the frame's other
/// objects (/com/lst fu_$list_tree `link #-204`, the locals to -194, the
/// temporaries at -200 and -204; /com/lvolfs's body, a word at -2, the
/// temporaries at -8, -12 and -16; /com/lst's body, a `with` element slot
/// at -4, the temporaries from -8).
pub(super) fn place_temps(body: &mut [Stmt], frame: u32) -> u32 {
    let slots = POOL.with(|p| std::mem::take(&mut p.borrow_mut().slots));
    if slots.is_empty() {
        return frame;
    }
    // Word slots alone (a program's `or` of calls, `lower`'s
    // `or_of_calls`): right below the frame's last word (/com/acl
    // dolist_subs `link #-280`, the locals to -278, the slot at -280).
    let align = if slots.iter().all(|s| s.0 == 2) { 2 } else { 4 };
    let top = frame.div_ceil(align) * align;
    let total = slots.iter().map(|s| s.1).max().unwrap_or(0);
    for s in body.iter_mut() {
        frames_mut(s, &mut |o| {
            if *o <= REAL_TEMP_BASE && *o > REAL_TEMP_BASE - 0x1000_0000 {
                let k = (REAL_TEMP_BASE - *o) as usize;
                *o = -((top + slots[k].1) as i32);
            }
        });
    }
    top + total
}

/// Visit every frame offset of `s` and the statements in it.
pub(super) fn frames_mut(s: &mut Stmt, f: &mut dyn FnMut(&mut i32)) {
    frames_in(s, true, f, &mut |_| {});
}

/// [`frames_mut`], the statements in `s` only when `nested`; `g` is given
/// each call before its operands are visited.
pub(super) fn frames_in(
    s: &mut Stmt,
    nested: bool,
    f: &mut dyn FnMut(&mut i32),
    g: &mut dyn FnMut(&mut Call),
) {
    fn addr(a: &mut Addr, f: &mut dyn FnMut(&mut i32), g: &mut dyn FnMut(&mut Call)) {
        match a {
            Addr::Frame(o) => f(o),
            Addr::Enclosing(_)
            | Addr::Static(_)
            | Addr::OtherStatic { .. }
            | Addr::Symbol { .. }
            | Addr::Const(_) => {}
            Addr::Volatile { addr: a, .. } => addr(a, f, g),
            Addr::Indirect { base, .. } => expr(base, f, g),
            Addr::Index { base, index, .. } => {
                addr(base, f, g);
                expr(index, f, g);
            }
        }
    }
    fn expr(e: &mut Expr, f: &mut dyn FnMut(&mut i32), g: &mut dyn FnMut(&mut Call)) {
        match e {
            Expr::Const { .. } => {}
            Expr::Load { addr: a, .. } | Expr::Bits { addr: a, .. } | Expr::AddrOf(a) => addr(a, f, g),
            Expr::SetMember { elem, set, .. } => {
                expr(elem, f, g);
                expr(set, f, g);
            }
            Expr::SetMemberAt { elem, set: a, .. }
            | Expr::BitElem {
                index: elem,
                array: a,
                ..
            } => {
                expr(elem, f, g);
                addr(a, f, g);
            }
            Expr::Binary { lhs, rhs, .. } | Expr::SetOp { lhs, rhs, .. } => {
                expr(lhs, f, g);
                expr(rhs, f, g);
            }
            Expr::Unary { operand: x, .. }
            | Expr::Convert { value: x, .. }
            | Expr::SetSr(x) => expr(x, f, g),
            Expr::SetOf { elem, built, .. } => {
                expr(elem, f, g);
                if let Some(a) = built {
                    addr(a, f, g);
                }
            }
            Expr::Call { call: c, .. } => call(c, f, g),
            Expr::Test(c) => cond(c, f, g),
        }
    }
    fn call(c: &mut Call, f: &mut dyn FnMut(&mut i32), g: &mut dyn FnMut(&mut Call)) {
        g(c);
        for a in &mut c.args {
            match a {
                Arg::Value { value, .. } | Arg::Temp { value, .. } => expr(value, f, g),
                Arg::Address { addr: a, .. } => addr(a, f, g),
                Arg::Call { call: c, .. } => call(c, f, g),
            }
        }
        if let Some(x) = c.pointer_mut() {
            expr(x, f, g);
        }
    }
    fn cond(c: &mut Cond, f: &mut dyn FnMut(&mut i32), g: &mut dyn FnMut(&mut Call)) {
        match c {
            Cond::Compare { lhs, rhs, .. } => {
                expr(lhs, f, g);
                expr(rhs, f, g);
            }
            Cond::Test(e) | Cond::Odd(e) => expr(e, f, g),
            Cond::Not(x) => cond(x, f, g),
            Cond::AndThen(a, b) | Cond::OrElse(a, b) | Cond::And(a, b) | Cond::Or(a, b) => {
                cond(a, f, g);
                cond(b, f, g);
            }
            Cond::Block { lhs, rhs, .. } => {
                addr(lhs, f, g);
                addr(rhs, f, g);
            }
            Cond::SetEmpty { set, .. } => addr(set, f, g),
        }
    }
    fn body(b: &mut [Stmt], f: &mut dyn FnMut(&mut i32), g: &mut dyn FnMut(&mut Call)) {
        for s in b {
            frames_in(s, true, f, g);
        }
    }
    let body = |b: &mut [Stmt], f: &mut dyn FnMut(&mut i32), g: &mut dyn FnMut(&mut Call)| {
        if nested {
            body(b, f, g);
        }
    };
    match &mut s.kind {
        StmtKind::SetResult(e) | StmtKind::Discard(e) => expr(e, f, g),
        StmtKind::Store { addr: a, value }
        | StmtKind::StoreBits { addr: a, value, .. }
        | StmtKind::StoreBitElem {
            array: a,
            index: value,
            ..
        }
        | StmtKind::StoreSetMember {
            set: a,
            elem: value,
            ..
        } => {
            addr(a, f, g);
            expr(value, f, g);
        }
        StmtKind::StoreSetConst { set: a, .. } => addr(a, f, g),
        StmtKind::StoreSetRange { set: a, lo, hi, .. } => {
            addr(a, f, g);
            expr(lo, f, g);
            expr(hi, f, g);
        }
        StmtKind::Copy { dst, src, .. } | StmtKind::VaryingCopy { dst, src, .. } => {
            addr(dst, f, g);
            addr(src, f, g);
        }
        StmtKind::Call(c) => call(c, f, g),
        StmtKind::Fill { start, value, .. } => {
            addr(start, f, g);
            expr(value, f, g);
        }
        StmtKind::If {
            cond: c,
            then_,
            else_,
        } => {
            cond(c, f, g);
            body(then_, f, g);
            body(else_, f, g);
        }
        StmtKind::Repeat { body: b, until } => {
            body(b, f, g);
            if let Some(u) = until {
                cond(u, f, g);
            }
        }
        StmtKind::While { cond: c, body: b } => {
            cond(c, f, g);
            body(b, f, g);
        }
        StmtKind::For(l) => {
            if let Some(h) = &mut l.home {
                addr(h, f, g);
            }
            expr(&mut l.from, f, g);
            expr(&mut l.to, f, g);
            body(&mut l.body, f, g);
        }
        StmtKind::Case {
            selector,
            arms,
            otherwise,
        } => {
            expr(selector, f, g);
            for a in arms.iter_mut() {
                body(&mut a.body, f, g);
            }
            if let Some(o) = otherwise {
                body(o, f, g);
            }
        }
        StmtKind::Return
        | StmtKind::Disable
        | StmtKind::Enable
        | StmtKind::Exit
        | StmtKind::Next
        | StmtKind::Label(_)
        | StmtKind::Goto(_) => {}
    }
}

// ---- a sequence ----

/// An interpreter call being formed: its arguments in use order, the
/// words after the `jsr`, the statements that must come before it (the
/// functions' results stored into temporaries), and the first form used
/// that the images do not show, if any.
struct Seq {
    args: Vec<Arg>,
    words: Vec<u8>,
    pre: Vec<Stmt>,
    span: Span,
    /// Whether a function's result may be stored before the sequence (a
    /// statement; not a condition or an argument).
    hoist: bool,
    unseen: Option<&'static str>,
}

impl Seq {
    fn new(span: Span, hoist: bool) -> Seq {
        Seq {
            args: Vec::new(),
            words: Vec::new(),
            pre: Vec::new(),
            span,
            hoist,
            unseen: None,
        }
    }

    fn op(&mut self, w: u16) {
        self.words.extend(w.to_be_bytes());
    }

    fn imm(&mut self, p: Prec, v: f64) {
        match p {
            Prec::S => self.words.extend((v as f32).to_bits().to_be_bytes()),
            Prec::D => self.words.extend(v.to_bits().to_be_bytes()),
        }
    }

    fn addr(&mut self, a: Addr, writable: bool) {
        self.args.push(Arg::Address {
            addr: a,
            slot: 4,
            writable,
            held: crate::HeldArg::default(),
        });
    }

    fn value(&mut self, value: Expr) {
        self.args.push(Arg::Value { value, slot: 4 });
    }

    /// A word pushed for a `_v` operation word, with no pad.
    fn word(&mut self, value: Expr) {
        self.args.push(Arg::Value { value, slot: 2 });
    }

    /// A form the images do not show: the warning given when the sequence
    /// is finished.
    fn unseen(&mut self, what: &'static str) {
        self.unseen.get_or_insert(what);
    }

    /// The statements before the call and the call, after the warning of
    /// an unseen form.
    fn finish(self) -> Res<(Vec<Stmt>, Call)> {
        if let Some(what) = self.unseen {
            best_effort(
                self.span,
                format!(
                    "{what} (real arithmetic through the Pascal run time's floating point \
                     interpreter, `jsr fpp_$`: a form the SR10.2 /com programs do not show; \
                     codegen-patterns 8.9) is"
                ),
            )?;
        }
        // In a position-independent unit, the entry's cell (the entry as
        // the selector names it from the first word).
        let entry = "FPP_$".to_string();
        let first = self.words.get(..2).map_or(0, |w| u16::from_be_bytes([w[0], w[1]]));
        let sym = entry_of(&entry, first);
        let cell = super::pic_cell_offset(&sym);
        Ok((
            self.pre,
            Call {
                callee: Callee::Fpp {
                    entry,
                    words: self.words,
                    cell,
                },
                args: self.args,
                pad: 0,
                link: None,
                abi: None,
                nosave: false,
            },
        ))
    }
}

/// The value of a numeric constant, if `e` is one.
fn number(e: &SExpr) -> Option<f64> {
    e.value.as_ref().and_then(|v| v.number())
}

/// Whether `e` is a real variable (a designator, not volatile) of
/// precision `p`.
fn real_var(p: &Program, e: &SExpr, prec: Prec) -> bool {
    e.value.is_none()
        && e.is_designator()
        && prec_of(p, e.ty) == Some(prec)
        && volatile_access(p, e).is_none()
}

/// A single's longword at `a`.
fn bits(a: Addr) -> Expr {
    Expr::Load {
        addr: a,
        ty: Scalar::unsigned(Width::Long),
    }
}

/// Load `e` into the accumulator of precision `want`.
fn load(p: &Program, s: &mut Seq, e: &SExpr, want: Prec) -> Res<()> {
    match want {
        Prec::S if prec_of(p, e.ty) == Some(Prec::D) && number(e).is_none() && !loose(p, e) => {
            d_load(p, s, e)?;
            s.op(op::DTOS);
            Ok(())
        }
        Prec::S => s_load(p, s, e),
        Prec::D => d_load(p, s, e),
    }
}

/// Whether `e`, a double by `dpc-sema`, is computed from integers and
/// constants alone: wanted as a single, it is computed as one, the
/// constants rounded to it (Reported by ../source: /lib/gprlib gdm_debug
/// 0x46AB6 `sflt16_v; smul_i 0x3F317218; sexp` for `scale := exp(shift *
/// ln_2)`, gap 172, bead domain-pascal-ewu0; gsr_text 0x3E6C6 `sfltu32_v;
/// srdiv_i 1.0` for `1.0 / lshft(1, n)`, and 0x3E70C, 0x3F030, 0x3F464).
fn loose(p: &Program, e: &SExpr) -> bool {
    if number(e).is_some() || p.types.is_integer(e.ty) {
        return true;
    }
    prec_of(p, e.ty) == Some(Prec::D)
        && match &e.kind {
            ExprKind::Binary { lhs, rhs, .. } => loose(p, lhs) && loose(p, rhs),
            ExprKind::Unary { operand, .. } => loose(p, operand),
            ExprKind::Builtin { args, .. } => args.iter().all(|x| loose(p, x)),
            _ => false,
        }
}

// ---- single precision ----

/// A single operand that needs no computation: a constant (inline), a
/// single variable (its value pushed).
enum Form {
    I(f64),
    V(Addr),
}

fn s_simple(p: &Program, e: &SExpr) -> Res<Option<Form>> {
    if let Some(v) = number(e) {
        return Ok(Some(Form::I(v)));
    }
    if real_var(p, e, Prec::S) {
        return Ok(Some(Form::V(addr_of(p, e)?)));
    }
    Ok(None)
}

/// The operand `f` taken by the `_v` or `_i` word of `w`.
fn s_operand(s: &mut Seq, f: Form, w: [u16; 3]) {
    match f {
        Form::V(a) => {
            s.value(bits(a));
            s.op(w[0]);
        }
        Form::I(v) => {
            s.op(w[2]);
            s.imm(Prec::S, v);
        }
    }
}

/// A single function's result: stored into a temporary before the
/// sequence (/com/lvolfs 0x88C8 `move.l D0,(-8,A6)`), whose address is
/// returned; `None` where no statement can come before (a condition, an
/// argument).
fn s_hoist(p: &Program, s: &mut Seq, e: &SExpr) -> Res<Option<Addr>> {
    if !s.hoist {
        return Ok(None);
    }
    let value = value_of(p, e)?;
    let t = pool_temp(4);
    s.pre.push(Stmt {
        kind: StmtKind::Store {
            addr: t.clone(),
            value,
        },
        span: e.span,
    });
    Ok(Some(t))
}

/// Load `e` (a single, an integer or a constant) into SA.
fn s_load(p: &Program, s: &mut Seq, e: &SExpr) -> Res<()> {
    match s_simple(p, e)? {
        Some(Form::I(v)) => {
            s.unseen("a real constant loaded first (`sload_i`, fpp_$eslc)");
            s.op(op::S_LOAD_I);
            s.imm(Prec::S, v);
            return Ok(());
        }
        // /com/lst 0x92C6..0x92CA `move.l (40,A5),-(SP); jsr fpp_$eslv`.
        Some(Form::V(a)) => {
            s.value(bits(a));
            s.op(op::S_LOAD_V);
            return Ok(());
        }
        None => {}
    }
    let Some(q) = prec_of(p, e.ty) else {
        if !p.types.is_integer(e.ty) {
            return Err(unsupported(e.span, "this operand of real arithmetic is"));
        }
        // An integer: its value as a longword, converted unsigned
        // (`sfltu32_v`) when it is unsigned (/com/lst 0x8944, 0x93D6;
        // /com/db 0x24512), else signed (/com/lvolfs 0x8210, /com/prf
        // 0xCAEA).
        // `lshft(1, n)` too (/lib/gprlib gsr_text 0x3E6B2).
        let unsigned = unsigned_operand(p, e) || shifted_constant(e);
        let long = p.types.size(e.ty) >= 4;
        if let Some(v) = signed_word(p, e)? {
            s.word(v);
            s.op(op::S_FLT16_V);
            return Ok(());
        }
        if !long {
            s.unseen("an unsigned or computed 16-bit integer converted to a real");
        }
        let ty = if unsigned {
            Scalar::unsigned(Width::Long)
        } else {
            Scalar::signed(Width::Long)
        };
        s.value(convert(value_of(p, e)?, ty));
        s.op(if unsigned && long {
            op::S_FLTU32_V
        } else {
            op::S_FLT32_V
        });
        return Ok(());
    };
    if q == Prec::D && !loose(p, e) {
        return load(p, s, e, Prec::S);
    }
    match &e.kind {
        ExprKind::Call(_) => {
            if let Some(t) = s_hoist(p, s, e)? {
                s.addr(t, false);
                s.op(op::S_LOAD_A);
            } else {
                // Its value pushed (`sload_v`; the DOMAIN C compiler's
                // dbl_to_real returns its single in D0, reported: cc.m68k
                // 0x0ACDC2, domain-c's gap 19).
                s.unseen("a single function's result in a condition or an argument");
                s.value(value_of(p, e)?);
                s.op(op::S_LOAD_V);
            }
            Ok(())
        }
        ExprKind::Binary { op, lhs, rhs } => s_arith(p, s, *op, lhs, rhs),
        ExprKind::Unary {
            op: UnOp::Plus,
            operand,
        } => s_load(p, s, operand),
        ExprKind::Unary {
            op: UnOp::Neg,
            operand,
        } => {
            s.unseen("a negation");
            s_load(p, s, operand)?;
            s.op(op::S_NEG);
            Ok(())
        }
        ExprKind::Builtin {
            builtin: Builtin::Abs,
            args,
        } => {
            s.unseen("`abs`");
            s_load(p, s, &args[0])?;
            s.op(op::S_ABS);
            Ok(())
        }
        ExprKind::Builtin {
            builtin: Builtin::Sqr,
            args,
        } => {
            s.unseen("`sqr`");
            let x = &args[0];
            match s_simple(p, x)? {
                Some(f @ Form::V(_)) => {
                    s_load(p, s, x)?;
                    s_operand(s, f, s_words(BinOp::Mul).unwrap());
                }
                _ => {
                    let t = s_temp(p, s, x)?;
                    s.addr(t.clone(), false);
                    s.op(op::S_LOAD_A);
                    s.addr(t, false);
                    s.op(s_words(BinOp::Mul).unwrap()[1]);
                }
            }
            Ok(())
        }
        // The real functions: the argument loaded, then the function's
        // word (fpp_ops.tsv: ssqrt, sexp, slog, ssin, scos, satan).
        // `sqrt`: /com/lst 0x9204.
        ExprKind::Builtin { builtin, args }
            if matches!(
                builtin,
                Builtin::Sqrt
                    | Builtin::Sin
                    | Builtin::Cos
                    | Builtin::Exp
                    | Builtin::Ln
                    | Builtin::Arctan
            ) =>
        {
            if *builtin != Builtin::Sqrt {
                s.unseen("a real function other than `sqrt`");
            }
            s_load(p, s, &args[0])?;
            s.op(match builtin {
                Builtin::Sqrt => 0x00DC,
                Builtin::Exp => 0x00E4,
                Builtin::Ln => 0x00EC,
                Builtin::Sin => 0x00F4,
                Builtin::Cos => 0x00FC,
                _ => 0x010C,
            });
            Ok(())
        }
        // A volatile single variable: its value pushed.
        _ if e.is_designator() => {
            s.unseen("a volatile single variable");
            s.value(value_of(p, e)?);
            s.op(op::S_LOAD_V);
            Ok(())
        }
        _ => Err(unsupported(e.span, "this real expression is")),
    }
}

/// `x` (a single, an integer or a constant) computed into a new
/// temporary, whose address is returned: a function's result stored
/// before the sequence ([`s_hoist`]), anything else loaded and stored
/// (`sstore_a`, /com/lst 0x89A6).
fn s_temp(p: &Program, s: &mut Seq, x: &SExpr) -> Res<Addr> {
    if matches!(x.kind, ExprKind::Call(_)) && prec_of(p, x.ty) == Some(Prec::S) {
        if let Some(t) = s_hoist(p, s, x)? {
            return Ok(t);
        }
    }
    s_load(p, s, x)?;
    let t = pool_temp(4);
    s.addr(t.clone(), true);
    s.op(op::S_STORE_A);
    Ok(t)
}

/// Whether computing `e` converts an integer.
fn converts(p: &Program, e: &SExpr) -> bool {
    if e.value.is_some() {
        return false;
    }
    match &e.kind {
        _ if prec_of(p, e.ty).is_none() => true,
        ExprKind::Binary { lhs, rhs, .. } => converts(p, lhs) || converts(p, rhs),
        ExprKind::Unary { operand, .. } => converts(p, operand),
        ExprKind::Builtin { args, .. } => args.iter().any(|a| converts(p, a)),
        _ => false,
    }
}

/// `l op r` in SA (the order above).
fn s_arith(p: &Program, s: &mut Seq, op: BinOp, l: &SExpr, r: &SExpr) -> Res<()> {
    let Some(w) = s_words(op) else {
        return Err(unsupported(l.span, "this real operator is"));
    };
    if op == BinOp::Pow {
        s.unseen("`**`");
    }
    if let Some(f) = s_simple(p, r)? {
        s_load(p, s, l)?;
        s_operand(s, f, w);
        return Ok(());
    }
    if let Some(rw) = s_reversed(op) {
        if let Some(f) = s_simple(p, l)? {
            if matches!(f, Form::I(_)) {
                s.unseen("a constant left operand of a computed right one");
            }
            s_load(p, s, r)?;
            s_operand(s, f, rw);
            return Ok(());
        }
    }
    // Two computed operands: the right one first, into the temporary
    // (/lib/gprlib gsr_text 0x3E1A6, 0x3E32C; /com/lst 0x89A4; of `+` and
    // `*` too: /lib/gprlib spline gpr_$$dtau 0x7665C `dy * dy + dx * dx`,
    // 0x7424A `w2 * b[k] + (dx + dx_prev)`, gsr_text 0x3EE8C `s * h + n`,
    // 0x3F060 `scale * dx + m.tx`), but of `+` and `*` the left one when
    // it converts an integer (0x3E164 `path.x * up_y + path.y * up_x`,
    // 0x3E77E).
    let (first, second) = match op {
        BinOp::Add | BinOp::Mul if converts(p, l) => (l, r),
        _ => (r, l),
    };
    let t = s_temp(p, s, first)?;
    s_load(p, s, second)?;
    s.addr(t, false);
    s.op(w[1]);
    Ok(())
}

// ---- double precision ----

/// The value of an integer whose type fits a signed word, as a word: pushed
/// as 2 bytes, with no pad, for `sflt16_v` and `dflt16_v` (Reported by
/// ../source: /lib/gprlib gsr_text 0x3F10E `pea (-36,A6); move.w
/// (A2),-(SP)`, tri_decomp 0x70CC6 `move.w (12,A2),-(SP)`; gaps 88 and 152,
/// beads domain-pascal-77nh and domain-pascal-untr; FORTRAN's /com/fserr
/// 0x8628).  A `0..65535` is not one, nor a computed value: it is formed
/// in longwords (ref 4.3.1, p. 4-5) and converted as one, `dflt32_v`
/// (tri_decomp 0x70C6A `sub.l (-60,A6),D0; pea (-68,A6); move.l
/// D0,-(SP)`).
fn signed_word(p: &Program, e: &SExpr) -> Res<Option<Expr>> {
    let size = p.types.size(e.ty);
    if !(e.is_designator() || matches!(e.kind, ExprKind::Call(_))) {
        return Ok(None);
    }
    if size >= 4 || (size == 2 && sign_of(&p.types, e.ty) == Sign::Unsigned) {
        return Ok(None);
    }
    Ok(Some(convert(value_of(p, e)?, Scalar::signed(Width::Word))))
}

/// Whether `e` is an `lshft` of a constant that is not negative.
fn shifted_constant(e: &SExpr) -> bool {
    matches!(&e.kind, ExprKind::Builtin { builtin: Builtin::Lshft, args }
        if args[0].value.as_ref().and_then(|v| v.ordinal()).is_some_and(|n| n >= 0))
}

/// Load `e` into DA (best effort but for a double variable or a single:
/// the DOMAIN C compiler's forms).
fn d_load(p: &Program, s: &mut Seq, e: &SExpr) -> Res<()> {
    if let Some(v) = number(e) {
        s.unseen("a double constant");
        s.op(op::D_LOAD_I);
        s.imm(Prec::D, v);
        return Ok(());
    }
    let Some(q) = prec_of(p, e.ty) else {
        if !p.types.is_integer(e.ty) {
            return Err(unsupported(e.span, "this operand of real arithmetic is"));
        }
        s.unseen("an integer converted to a double");
        if let Some(v) = signed_word(p, e)? {
            s.word(v);
            s.op(op::D_FLT16_V);
            return Ok(());
        }
        // An unsigned longword by `dfltu32_v`, as a single's by
        // `sfltu32_v` (Reported by ../source: /usr/apollo/bin/scrto
        // 0x831C, an `integer32` there 0x837C `dflt32_v`;
        // /com/audit_report 0x8BA2; bead domain-pascal-r7eoj).
        if (unsigned_operand(p, e) || shifted_constant(e)) && p.types.size(e.ty) >= 4 {
            s.value(convert(value_of(p, e)?, Scalar::unsigned(Width::Long)));
            s.op(op::D_FLTU32_V);
        } else {
            s.value(convert(value_of(p, e)?, Scalar::signed(Width::Long)));
            s.op(op::D_FLT32_V);
        }
        return Ok(());
    };
    // A single widened: /com/prf 0xA87E `eslv; stod`.
    if q == Prec::S {
        s_load(p, s, e)?;
        s.op(op::STOD);
        return Ok(());
    }
    // /com/prf 0xBDD2 `pea (1368,A5); jsr fpp_$; dload_a`.
    if real_var(p, e, Prec::D) {
        s.addr(addr_of(p, e)?, false);
        s.op(op::D_LOAD_A);
        return Ok(());
    }
    s.unseen("double arithmetic");
    match &e.kind {
        ExprKind::Unary {
            op: UnOp::Plus,
            operand,
        } => d_load(p, s, operand),
        // `sneg`, SA and DA being the same registers (/etc/netmain 0x13468
        // `006C`; the interpreter keeps a zero positive; bead
        // domain-pascal-6zibl).
        ExprKind::Unary {
            op: UnOp::Neg,
            operand,
        } => {
            d_load(p, s, operand)?;
            s.op(op::S_NEG);
            Ok(())
        }
        ExprKind::Binary { op, lhs, rhs } => d_arith(p, s, *op, lhs, rhs),
        // `sabs`: SA and DA are the same registers (Reported by ../source:
        // /lib/gprlib circle find_center 0x541FE `dload_a; sabs; dcmp_i
        // 32767.5`; gap 122, bead domain-pascal-uz5e).
        ExprKind::Builtin {
            builtin: Builtin::Abs,
            args,
        } => {
            d_load(p, s, &args[0])?;
            s.op(op::S_ABS);
            Ok(())
        }
        ExprKind::Builtin {
            builtin: Builtin::Sqr,
            args,
        } => {
            let x = &args[0];
            let (mul_a, _) = d_words(BinOp::Mul).expect("a multiply");
            if real_var(p, x, Prec::D) {
                d_load(p, s, x)?;
                s.addr(addr_of(p, x)?, false);
            } else {
                let t = d_temp(p, s, x)?;
                s.addr(t.clone(), false);
                s.op(op::D_LOAD_A);
                s.addr(t, false);
            }
            s.op(mul_a);
            Ok(())
        }
        ExprKind::Builtin { builtin, args }
            if matches!(
                builtin,
                Builtin::Sqrt
                    | Builtin::Sin
                    | Builtin::Cos
                    | Builtin::Exp
                    | Builtin::Ln
                    | Builtin::Arctan
            ) =>
        {
            d_load(p, s, &args[0])?;
            s.op(match builtin {
                Builtin::Sqrt => 0x00E0,
                Builtin::Exp => 0x00E8,
                Builtin::Ln => 0x00F0,
                Builtin::Sin => 0x00F8,
                Builtin::Cos => 0x0100,
                _ => 0x0110,
            });
            Ok(())
        }
        // A double function's result (aarch64, in d0, read back into x0;
        // `dpc-sema` `result_reg`): stored into a frame temporary as the
        // argument is formed, then loaded from there (`dload_a`).
        ExprKind::Call(_) if p.double_values => {
            s.args.push(Arg::Temp {
                value: value_of(p, e)?,
                offset: 0,
                slot: p.pointer_size,
                low: 0,
            });
            s.op(op::D_LOAD_A);
            Ok(())
        }
        // A double function's result through its hidden address (m68k): in a
        // statement the call first, then its temporary loaded (Reported by
        // ../source: SR10.2 /lib/syslib lib_$cvfp_io 0x8640..0x8666 `pea
        // (-40,A6); movea.l (-100,A5),A0; jsr (A0); lea (12,SP),SP; pea
        // (-48,A6); pea (-24,A6); pea (-40,A6); jsr fpp_$; dload_a, dmul_a`,
        // `cvfp_$e61(..) * r`; bead domain-pascal-jpbco).  Where no
        // statement can come before (a condition, `trunc`), the call is
        // made as the argument is pushed ([`Arg::Call`]; not seen).
        ExprKind::Call(c) if super::hidden_call(p, e).is_some() => {
            let call = super::call(p, c, e.span)?;
            if s.hoist {
                let Some(Arg::Address { addr: tmp, .. }) = call.args.first().cloned() else {
                    unreachable!("`call` passes a hidden-address result's temporary first")
                };
                s.pre.push(Stmt {
                    kind: StmtKind::Call(call),
                    span: e.span,
                });
                s.addr(tmp, false);
            } else {
                s.args.push(Arg::Call {
                    call: Box::new(call),
                    slot: 4,
                    value: None,
                });
            }
            s.op(op::D_LOAD_A);
            Ok(())
        }
        ExprKind::Call(_) => Err(unsupported(
            e.span,
            "a function returning double used in an expression (only assigned to a double \
             variable or passed by address) is",
        )),
        _ => Err(unsupported(e.span, "this real expression is")),
    }
}

/// `x` computed in double into a new temporary, its address returned
/// (`dstore_a`).
fn d_temp(p: &Program, s: &mut Seq, x: &SExpr) -> Res<Addr> {
    d_load(p, s, x)?;
    let t = pool_temp(8);
    s.addr(t.clone(), true);
    s.op(op::D_STORE_A);
    Ok(t)
}

/// `l op r` in DA: a double variable or a constant as the right operand,
/// anything else through a temporary first.
fn d_arith(p: &Program, s: &mut Seq, op: BinOp, l: &SExpr, r: &SExpr) -> Res<()> {
    let Some((w_a, w_i)) = d_words(op) else {
        return Err(unsupported(l.span, "this real operator is"));
    };
    // `x - c` adds the negated constant, and a double variable on the left
    // of a computed operand is the reversed operation's, as a single's
    // (Reported by ../source: /lib/gprlib tri_decomp rows 1212 and 1202,
    // `dadd_i -100000.0`, `drdiv_a num`; gap 88, bead domain-pascal-77nh).
    let reversed = match op {
        BinOp::Add | BinOp::Mul => Some(w_a),
        BinOp::Sub => Some(0x0094),
        BinOp::RealDiv => Some(0x00AC),
        _ => None,
    };
    if let Some(v) = number(r) {
        d_load(p, s, l)?;
        let (w, v) = match (op, d_words(BinOp::Add)) {
            (BinOp::Sub, Some((_, add))) if v != 0.0 => (add, -v),
            _ => (w_i, v),
        };
        s.op(w);
        s.imm(Prec::D, v);
    } else if real_var(p, r, Prec::D) {
        d_load(p, s, l)?;
        s.addr(addr_of(p, r)?, false);
        s.op(w_a);
    } else if let Some(w) = reversed.filter(|_| real_var(p, l, Prec::D)) {
        d_load(p, s, r)?;
        s.addr(addr_of(p, l)?, false);
        s.op(w);
    } else {
        let t = d_temp(p, s, r)?;
        d_load(p, s, l)?;
        s.addr(t, false);
        s.op(w_a);
    }
    Ok(())
}

// ---- the uses ----

/// The statements before the sequence and the sequence's call.
fn stmts(pre: Vec<Stmt>, call: Call, span: Span) -> Vec<Stmt> {
    let mut out = pre;
    out.push(Stmt {
        kind: StmtKind::Call(call),
        span,
    });
    out
}

/// `target := value` for a real target.
pub(super) fn assign(p: &Program, st: &SStmt, target: &SExpr, value: &SExpr) -> Res<Vec<Stmt>> {
    let q = prec_of(p, target.ty).expect("a real target");
    let dst = addr_of(p, target)?;
    assign_at(p, st, dst, q, value)
}

/// `value` of precision `q` stored at `dst`: [`assign`]'s work, for a
/// destination that is not a designator (a double function's result
/// through its hidden address).
pub(super) fn assign_at(p: &Program, st: &SStmt, dst: Addr, q: Prec, value: &SExpr) -> Res<Vec<Stmt>> {
    // A constant: its bits stored (/com/lst 0x8916 `clr.l (-184,A6)` for
    // `per_file := 0.0`; the DOMAIN C compiler's ra_utils, `move.l
    // #0x3F800000` for a single 1.0, reported).
    if let Some(v) = number(value) {
        let stmts = match q {
            Prec::S => vec![(dst, (v as f32).to_bits() as i64)],
            Prec::D => {
                // The high longword first in memory on a big-endian
                // target, the low one on a little-endian one.
                let b = v.to_bits();
                let (first, second) = if p.big_endian {
                    (b >> 32, b)
                } else {
                    (b, b >> 32)
                };
                vec![
                    (dst.clone(), first as u32 as i64),
                    (dst.offset_by(4), second as u32 as i64),
                ]
            }
        };
        return Ok(stmts
            .into_iter()
            .map(|(addr, v)| Stmt {
                kind: StmtKind::Store {
                    addr,
                    value: Expr::Const {
                        value: imm_value(v as u64, Scalar::unsigned(Width::Long)),
                        ty: Scalar::unsigned(Width::Long),
                    },
                },
                span: st.span,
            })
            .collect());
    }
    // A variable of the target's precision: copied as its bytes (not
    // seen).
    if real_var(p, value, q) {
        best_effort(
            st.span,
            "a real variable assigned to another of its precision (copied; not seen in the \
             SR10.2 /com programs) is",
        )?;
        let src = addr_of(p, value)?;
        return Ok(vec![Stmt {
            kind: match q {
                Prec::S => StmtKind::Store {
                    addr: dst,
                    value: bits(src),
                },
                Prec::D => StmtKind::Copy {
                    dst,
                    src,
                    bytes: 8,
                    chars: false,
                },
            },
            span: st.span,
        }]);
    }
    // Computed into a temporary, then copied (/com/lst 0x8948..0x894A
    // `sstore_a_ret (-200,A6)`, `move.l (-200,A6),(4,A3)`; /com/prf
    // 0xA882..0xA88C, a double, `dstore_a_ret (-12,A6)`, `lea
    // (-12,A6),A0; move.l (A0)+,(1368,A5); move.l (A0)+,(1372,A5)`).
    let mut s = Seq::new(st.span, true);
    load(p, &mut s, value, q)?;
    // MC68881: stored from the register (lib_$cv_fp_in 0x8722 `fmoved
    // fp0,(A3)`, 0x8762 `fmoves fp1,(A3)`).
    if p.native_reals && super::fpregs::native_words(&s.words) {
        s.addr(dst, true);
        s.op(match q {
            Prec::S => op::S_STORE_RET,
            Prec::D => op::D_STORE_RET,
        });
        let (pre, call) = s.finish()?;
        return Ok(stmts(pre, call, st.span));
    }
    let copy = match q {
        Prec::S => {
            let t = pool_temp(4);
            s.addr(t.clone(), true);
            s.op(op::S_STORE_RET);
            StmtKind::Store {
                addr: dst,
                value: bits(t),
            }
        }
        Prec::D => {
            let t = pool_temp(8);
            s.addr(t.clone(), true);
            s.op(op::D_STORE_RET);
            StmtKind::Copy {
                dst,
                src: t,
                bytes: 8,
                chars: false,
            }
        }
    };
    let (pre, call) = s.finish()?;
    let mut out = stmts(pre, call, st.span);
    out.push(Stmt {
        kind: copy,
        span: st.span,
    });
    Ok(out)
}

/// `trunc(x)` or `round(x)`: an integer32 in D0 (`<s|d>fix32`, after
/// `<s|d>anint` for `round`: /com/prf 0xAAC0 `eslv; sanint; sfix32`).
pub(super) fn fix(p: &Program, e: &SExpr, x: &SExpr, round: bool) -> Res<Expr> {
    let q = prec_of(p, x.ty).unwrap_or(Prec::D);
    let mut s = Seq::new(e.span, false);
    load(p, &mut s, x, q)?;
    if round {
        s.op(match q {
            Prec::S => op::S_ANINT,
            Prec::D => op::D_ANINT,
        });
    }
    s.op(match q {
        Prec::S => op::S_FIX32,
        Prec::D => op::D_FIX32,
    });
    let (_, call) = s.finish()?;
    Ok(Expr::Call {
        call,
        ty: Scalar::signed(Width::Long),
        reg: ResultClass::Data,
    })
}

/// `lhs rel rhs` with a real operand: the interpreter's compare or test,
/// whose sign in D0 and the condition codes are compared with 0.  Against
/// 0.0 in single: `stest` (/com/lst 0x92CA..0x92D2 `eslv; stest; ble`
/// for `if cur[1] > 0.0`).
pub(super) fn compare(p: &Program, e: &SExpr, rel: Rel, lhs: &SExpr, rhs: &SExpr) -> Res<Cond> {
    let q = common(p, lhs, rhs);
    let mut s = Seq::new(e.span, false);
    let mut rel = rel;
    let swap = |r: Rel| match r {
        Rel::Lt => Rel::Gt,
        Rel::Gt => Rel::Lt,
        Rel::Le => Rel::Ge,
        Rel::Ge => Rel::Le,
        r => r,
    };
    match q {
        Prec::S if number(rhs) == Some(0.0) => {
            load(p, &mut s, lhs, Prec::S)?;
            s.op(op::S_TEST);
        }
        Prec::S if number(lhs) == Some(0.0) => {
            s.unseen("a compare of 0.0 with a single");
            load(p, &mut s, rhs, Prec::S)?;
            s.op(op::S_TEST);
            rel = swap(rel);
        }
        Prec::S => {
            s.unseen("a compare of a single with anything but 0.0 (`scmp`)");
            // A real constant is typed a double but takes the single's
            // precision ([`common`]): the variable loaded, `scmp_i`
            // (/lib/gprlib gsr_text 0x3E4CA `m[1] > 32767.0`; gap 153,
            // bead domain-pascal-dbg3).
            let single = |e: &SExpr| number(e).is_some() || prec_of(p, e.ty) != Some(Prec::D);
            if single(rhs) {
                if let Some(f) = s_simple(p, rhs)? {
                    load(p, &mut s, lhs, Prec::S)?;
                    s_operand(&mut s, f, S_CMP);
                    return Ok(compared(s, rel)?);
                }
            }
            if single(lhs) {
                if let Some(f) = s_simple(p, lhs)? {
                    load(p, &mut s, rhs, Prec::S)?;
                    s_operand(&mut s, f, S_CMP);
                    return Ok(compared(s, swap(rel))?);
                }
            }
            let t = if prec_of(p, rhs.ty) == Some(Prec::D) {
                load(p, &mut s, rhs, Prec::S)?;
                let t = pool_temp(4);
                s.addr(t.clone(), true);
                s.op(op::S_STORE_A);
                t
            } else {
                s_temp(p, &mut s, rhs)?
            };
            load(p, &mut s, lhs, Prec::S)?;
            s.addr(t, false);
            s.op(S_CMP[1]);
        }
        // Against 0.0 `stest`, as a single (/lib/gprlib circle find_center
        // 0x5405A `dload_a; stest; bne`, 0x5406C; gap 122).
        Prec::D if number(rhs) == Some(0.0) => {
            load(p, &mut s, lhs, Prec::D)?;
            s.op(op::S_TEST);
        }
        Prec::D => {
            s.unseen("a compare in double (`dcmp`)");
            if let Some(v) = number(rhs) {
                load(p, &mut s, lhs, Prec::D)?;
                s.op(0x00B8);
                s.imm(Prec::D, v);
            } else if real_var(p, rhs, Prec::D) {
                load(p, &mut s, lhs, Prec::D)?;
                s.addr(addr_of(p, rhs)?, false);
                s.op(0x00B4);
            } else {
                let t = pool_temp(8);
                load(p, &mut s, rhs, Prec::D)?;
                s.addr(t.clone(), true);
                s.op(op::D_STORE_A);
                load(p, &mut s, lhs, Prec::D)?;
                s.addr(t, false);
                s.op(0x00B4);
            }
        }
    }
    compared(s, rel)
}

/// The condition `sign rel 0` of a finished compare or test sequence.
fn compared(s: Seq, rel: Rel) -> Res<Cond> {
    let (_, call) = s.finish()?;
    Ok(Cond::Compare {
        op: rel,
        lhs: Expr::Call {
            call,
            ty: Scalar::signed(Width::Long),
            reg: ResultClass::Data,
        },
        rhs: Expr::Const {
            value: 0,
            ty: Scalar::signed(Width::Long),
        },
    })
}

/// `f := value` in a function whose result is a single (in D0, its bits:
/// `dpc_sema::conv::result_reg`): a constant's bits, a single variable's
/// longword, or the value computed into a temporary, copied to the
/// result's frame home `home` and read from there (/com/lvolfs `float`,
/// 0x8204..0x821A: `sstore_a_ret (-12,A6)`, `move.l (-12,A6),(-8,A6)`,
/// `move.l (-8,A6),D0`).
pub(super) fn result(
    p: &Program,
    st: &SStmt,
    value: &SExpr,
    q: Prec,
    home: Option<i32>,
) -> Res<Vec<Stmt>> {
    // A single's bits in a longword; a double's in a quadword (aarch64
    // only, `dpc-sema` `result_reg`: the backend moves it to d0).
    let ty = match q {
        Prec::S => Scalar::unsigned(Width::Long),
        Prec::D => Scalar::unsigned(Width::Quad),
    };
    let set = |e: Expr| Stmt {
        kind: StmtKind::SetResult(e),
        span: st.span,
    };
    if let Some(v) = number(value) {
        best_effort(
            st.span,
            "a function result of type real set to a constant (its bits in D0; not seen) is",
        )?;
        let bits = match q {
            Prec::S => (v as f32).to_bits() as i64,
            Prec::D => v.to_bits() as i64,
        };
        return Ok(vec![set(Expr::Const { value: bits, ty })]);
    }
    if real_var(p, value, q) {
        best_effort(
            st.span,
            "a function result of type real set to a variable (its bits in D0; not seen) is",
        )?;
        return Ok(vec![set(Expr::Load {
            addr: addr_of(p, value)?,
            ty,
        })]);
    }
    let mut s = Seq::new(st.span, true);
    load(p, &mut s, value, q)?;
    let t = pool_temp(match q {
        Prec::S => 4,
        Prec::D => 8,
    });
    s.addr(t.clone(), true);
    s.op(match q {
        Prec::S => op::S_STORE_RET,
        Prec::D => op::D_STORE_RET,
    });
    let (pre, call) = s.finish()?;
    let mut out = stmts(pre, call, st.span);
    match home {
        Some(h) if q == Prec::S => {
            out.push(Stmt {
                kind: StmtKind::Store {
                    addr: Addr::Frame(h),
                    value: bits(t),
                },
                span: st.span,
            });
            out.push(set(Expr::Load {
                addr: Addr::Frame(h),
                ty,
            }));
        }
        _ => out.push(set(Expr::Load { addr: t, ty })),
    }
    Ok(out)
}

/// A real argument passed by address to a real parameter of precision
/// `q` that is not a variable of that precision.  A constant: its cell in
/// the code, as any constant passed by address, one cell for equal values
/// (/lib/gprlib tri_decomp 0x70242, 0x7026A, 0x70DFE `pea (d,PC)` of the
/// eight zero bytes at 0x70288, 0.0 for an `in` double; gap 89, bead
/// domain-pascal-6mh9).  Anything else (an expression, an integer, the
/// other precision): computed into a frame
/// temporary, whose address is passed ([`Arg::Call`]; the DOMAIN C
/// compiler widens a single for an `in double` parameter with
/// `FPP_$ESLV` into a temporary, reported: token.pas 0x073716; domain-c's
/// gap 6).  Not seen in the SR10.2 /com programs.
pub(super) fn arg(p: &Program, x: &SExpr, q: Prec) -> Res<Option<Arg>> {
    computed(p, x, q, false)
}

/// [`arg`]'s work, for [`arg_value`] too.
fn computed(p: &Program, x: &SExpr, q: Prec, by_value: bool) -> Res<Option<Arg>> {
    if real_var(p, x, q) {
        return Ok(None);
    }
    if let Some(v) = number(x) {
        let bytes = match (q, big_endian()) {
            (Prec::S, true) => (v as f32).to_be_bytes().to_vec(),
            (Prec::S, false) => (v as f32).to_le_bytes().to_vec(),
            (Prec::D, true) => v.to_be_bytes().to_vec(),
            (Prec::D, false) => v.to_le_bytes().to_vec(),
        };
        return Ok(Some(Arg::Address {
            addr: Addr::Const(PoolConst {
                bytes,
                // Never shared with an integer's cell of equal bytes.
                key: match q {
                    Prec::S => u32::MAX - 1,
                    Prec::D => u32::MAX - 2,
                },
                symbol: None,
                text: None,
            }),
            slot: 4,
            writable: false,
            held: crate::HeldArg::default(),
        }));
    }
    let mut s = Seq::new(x.span, false);
    if !by_value {
        s.unseen("a real computed for a by-address parameter");
    }
    load(p, &mut s, x, q)?;
    let t = pool_temp(match q {
        Prec::S => 4,
        Prec::D => 8,
    });
    s.addr(t, true);
    s.op(match q {
        Prec::S => op::S_STORE_RET,
        Prec::D => op::D_STORE_RET,
    });
    let (_, call) = s.finish()?;
    Ok(Some(Arg::Call {
        call: Box::new(call),
        slot: 4,
        value: None,
    }))
}

/// A real argument passed by value to a real parameter of precision `q`
/// that needs a computation or a conversion: an expression, an integer (its
/// value as a real, ref 5.2's assignment compatibility), the other
/// precision.  Computed into a frame temporary where the argument is
/// pushed, which is then pushed as a longword (/etc/nodestat
/// 0xBD08..0xBD38, eleven quotients of integers; bead domain-pascal-8f8vq).
/// An integer constant: the bits of its real (not seen).  `None`: a
/// variable, a real constant, a function's result or a type transfer, whose
/// bits are the value.
pub(super) fn arg_value(p: &Program, x: &SExpr, q: Prec, slot: u32) -> Res<Option<Arg>> {
    let ty = match q {
        Prec::S => Scalar::unsigned(Width::Long),
        Prec::D => Scalar::unsigned(Width::Quad),
    };
    if let Some(v) = number(x) {
        if !p.types.is_integer(x.ty) {
            return Ok(None);
        }
        let value = match q {
            Prec::S => (v as f32).to_bits() as i64,
            Prec::D => v.to_bits() as i64,
        };
        return Ok(Some(Arg::Value {
            value: Expr::Const { value, ty },
            slot,
        }));
    }
    if prec_of(p, x.ty) == Some(q)
        && (x.is_designator() || matches!(x.kind, ExprKind::Call(_) | ExprKind::Transfer(_)))
    {
        return Ok(None);
    }
    Ok(computed(p, x, q, true)?.map(|a| match a {
        Arg::Call { call, .. } => Arg::Call {
            call,
            slot,
            value: Some(ty),
        },
        a => a,
    }))
}
