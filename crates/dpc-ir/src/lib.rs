//! Low-level, per-routine IR (CLAUDE.md section 4.3).
//!
//! A tree IR, one [`Function`] per routine with a body.  Everything the
//! instruction selector needs to know about storage is explicit:
//!
//! - frame objects are frame-pointer offsets ([`Addr::Frame`]), arguments
//!   at positive offsets, locals at negative ones (the offsets come from
//!   `dpc-sema`, which asked the target where argument 1 lives);
//! - objects of other units are symbols ([`Addr::Symbol`]);
//! - objects in the unit's own static data area are offsets into it
//!   ([`Addr::Static`]; the target reaches the area through a base
//!   register, A5 on m68k, which the routines marked
//!   [`Function::loads_data_base`] load on entry); objects in the
//!   unit's area of another data section than the routine's are
//!   [`Addr::OtherStatic`];
//! - data reached through a pointer is [`Addr::Indirect`];
//! - every value has an explicit [`Scalar`] type: a [`Width`] and a
//!   [`Sign`], so the selector can choose sign- or zero-extension, signed
//!   or unsigned compares and branches, `divs`/`divu`, `muls`/`mulu`.
//!
//! The tree keeps the source's operand structure, so the selector can
//! reproduce the original compiler's evaluation order pattern by pattern
//! (codegen-patterns 12: the original did very little optimisation).
//!
//! Target seam (CLAUDE.md 4.5): this crate names no machine registers and
//! does not assume m68k.  The frame size is the raw byte count from
//! semantic analysis; rounding it (the `link` displacement) is the
//! target's decision.
//!
//! [`lower`] builds the IR from the checked program.  Constructs it cannot
//! express yet are reported as "not supported yet" at their source
//! position; nothing is silently dropped.

pub use dpc_sema::dates;
pub mod constprop;
mod lower;
pub mod plain;
pub use lower::fpregs;
pub mod sections;

#[cfg(test)]
mod tests;

pub use lower::{
    cond_makes_call, lower, lower_each, lower_with, nonlocal_label_symbol, stmt_calls_mut, WITH_TEMP_BASE,
};

use dpc_syntax::Span;

/// One compilation unit's worth of IR.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Module {
    /// Unit name, folded.
    pub name: String,
    /// Routines with bodies, in emission order: the source order of their
    /// *bodies* (`dpc_sema::Program::top_routines`), so a routine declared
    /// `forward`/`extern` earlier (e.g. in an included `.ins.pas`) is
    /// emitted where its body is (codegen-patterns 6, "Order": forward
    /// `bsr`s to module-local routines, e.g. AUDIT_$SHUTDOWN 0xE70D2E).
    /// Routines with no body in the unit are not emitted.
    pub functions: Vec<Function>,
    /// The unit's static data areas, one per data section it allocates
    /// static data in (unit-level `var`, `static`, `define`; ref 7.2), in
    /// order of first allocation.  A section is the module heading's data
    /// section (ref 7.1.1, p. 7-2; `.data` by default, ref 5.7.1 p. 5-24)
    /// or a routine's (`[section(c,d)]`, ref 5.7.1): the image has one
    /// block per data section for a module whose routines are in several
    /// (PROC2: 0xE7BE84 in .DATA, 0xE35030 in OS_INIT_DATA, 0xE86050 in
    /// PROC2_CREATE_DAT; codegen-patterns 4, 11).
    pub data: Vec<DataArea>,
    /// The overlay sections the unit declares variables in, `var (name)`
    /// with a name that is none of the unit's data sections (ref 3.14,
    /// p. 3-52: "just like a named common block in FORTRAN"; 7.2.4,
    /// Method 4, p. 7-7: every unit that declares the section shares its
    /// memory), in order of first allocation.  Each is one object of
    /// [`overlay_symbol`]'s name, shared by name with every other unit
    /// that declares it; its variables are [`Addr::Symbol`] offsets into
    /// it (codegen-patterns 11, "Overlay sections").  `size`: the bytes
    /// this unit declares there; `init`: its initial values (ref 7.2.4's
    /// example initialises them); `globals`: its `define`d variables (ref
    /// 3.14: a `define` of an `extern` variable of a `var (name)` part
    /// allocates it in the section), which make the unit define the
    /// section (codegen-patterns 11, bead domain-pascal-m15q).
    pub overlays: Vec<DataArea>,
    /// Calls of `internal` routines with no body in the unit (declared
    /// `internal; extern`): symbol and the innermost statement holding
    /// the first such call, per symbol.  The reference allows calls of an
    /// `internal` routine only within the compilation unit that defines
    /// it (ref 5.2, p. 5-4), so the target rejects each one unless it is
    /// told where the routine is (`--module-routine`, test scaffolding
    /// for a fragment of a module; bead domain-pascal-3h9).
    pub outside_internal_calls: Vec<(String, Span)>,
    /// The symbols of the routines declared `options(nosave)` (ref 5.5.8,
    /// p. 5-19: such a routine does not preserve the registers the calling
    /// convention has a callee preserve, only the data base and the frame
    /// pointer).  A call of one clobbers them all, so the caller keeps no
    /// value in one across it and preserves them itself for its own
    /// caller (the target; bead domain-pascal-7c4j).  None has a body in
    /// the unit (defining one is refused, `lower.rs`), so each is called
    /// as [`Callee::External`], or through its cell in a
    /// position-independent unit ([`Call::nosave`]).
    pub nosave_callees: Vec<String>,
    /// The symbols of the routines declared `abnormal` (ref 5.5.6,
    /// p. 5-19).  A call of one may return a second time, through a cleanup
    /// handler, with only A5, A6 and SP as they were: the m68k backend
    /// holds no value in a register across it (bead
    /// domain-pascal-ju4vz).
    pub abnormal_callees: Vec<String>,
    /// The cells that reach them in a position-independent unit: the data
    /// section and the offset.
    pub abnormal_cells: Vec<(String, i32)>,
    /// The external variables a main program reaches through cells below
    /// its data base (`lower.rs`, `extern_cell`): cell `k` is at `-4(k+1)`
    /// from the base of data section [`Self::extern_cells_section`].
    pub extern_cells: Vec<String>,
    pub extern_cells_section: String,
    /// A position-independent unit's regions, one per data section below
    /// its base (`--pic`; `lower/pic.rs`): the entry stubs and cells in
    /// allocation order, the first nearest the base; empty otherwise (then
    /// [`Self::extern_cells`] is the region).
    pub pic_regions: Vec<(String, Vec<RegionItem>)>,
}

/// One item of the region, in allocation order (the first nearest A5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegionItem {
    /// The entry stub of the routine `symbol`; `exported`: `lea <A5>,A0;
    /// jmp code`, else a bare `jmp code`.
    Ecb { symbol: String, exported: bool },
    /// A cell holding the address of `symbol`.
    Cell(String),
    /// A cell holding the address of the unit's own variable at `offset`
    /// from A5 (one beyond A5+32767, which a position-independent unit
    /// cannot address absolutely: send_alarm A5-84 holds A5+0x4E56).
    DataCell(i32),
    /// A cell holding the address `offset` into another data section's
    /// block of the unit, its base (offset 0) (Reported by ../source: /lib/streams
    /// dfile_hdr setup_cache, in ios_open_p$ with data$, `movea.l
    /// (-20,A5),A0` for `dflt`, a variable of the unit's default data;
    /// bead domain-pascal-43px).
    OtherDataCell { section: String, offset: i32 },
}

impl RegionItem {
    pub fn size(&self) -> i32 {
        match self {
            RegionItem::Ecb { .. } => 16,
            RegionItem::Cell(_) | RegionItem::DataCell(_) | RegionItem::OtherDataCell { .. } => 4,
        }
    }
}


/// How a call passes reals and returns its result beyond what its
/// arguments say, on a target that passes reals in floating point
/// registers (`dpc_target::Target::fp_arg_registers`) or returns records
/// by the platform's C convention
/// (`dpc_target::Target::native_record_results`); aarch64, Apple's arm64
/// ABI ([`Call::abi`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CallAbi {
    /// How argument k travels, in the order of [`Call::args`] (a hidden
    /// result address first); an argument past the list is
    /// [`ArgAbi::Plain`].
    pub args: Vec<ArgAbi>,
    /// The size of a real result the callee returns in a floating point
    /// register.
    pub real_result: Option<u32>,
    /// The call's first argument is the address of its record result's
    /// temporary, which travels apart from the arguments (aarch64: x8),
    /// or which the backend fills from the result registers for a small
    /// result: the result's shape.
    pub hidden: Option<Aggregate>,
    /// The heading the caller has of the callee, on a target that
    /// describes it (`dpc_target::Target::call_headings`).
    pub heading: Option<Heading>,
}

/// What a routine's heading says of its arguments and its result, for code
/// of another kind that calls it or is called (../source
/// docs/sau31-native-format.md, 2.1, 2.2; aarch64, Domain/OS user code).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Heading {
    /// The result's kind: 0 none or by a hidden address, 1 in the data
    /// register, 2 an address in the address register, 3 a single.
    pub result: u8,
    /// Each argument's kind (a hidden result address first), one or more
    /// bytes each, without the final 0.
    pub args: Vec<u8>,
    /// The number of arguments.
    pub count: usize,
}

/// How one argument of a call travels ([`CallAbi::args`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ArgAbi {
    /// As its [`Arg`] says: an integer register or the stack.
    #[default]
    Plain,
    /// A real value the callee takes in a floating point register (4 or 8
    /// bytes).
    Fp(u32),
    /// A record under `c_param` on a target with a C convention for it
    /// (`dpc_sema::conv::ParamConv::record`): the argument is the
    /// record's address ([`Arg::Address`] and the like); its `size` bytes
    /// travel as `class` says, by value or as a copy's address.
    Record {
        size: u32,
        class: dpc_sema::conv::RecordArg,
    },
}

/// The shape of a record or array, as a platform's C convention classes
/// it ([`CallAbi::hidden`], [`Function::hidden_result`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Aggregate {
    pub size: u32,
    /// Made only of reals of one precision, end to end
    /// (`dpc_sema::TypeTable::float_aggregate`): their number and size.
    pub floats: Option<(u32, u32)>,
}

/// A unit's static data area in one data section: one block, reached as
/// [`Addr::Static`] offsets by the routines whose data section it is.
/// Zero-filled, except for the initial values of its variables
/// ([`DataArea::init`]; ref 3.2.2, 3.9.2, 3.10.4, 3.11.1, 3.13.4).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DataArea {
    /// The Pascal data section, as `dpc_sema` names it (`.data` when
    /// nothing names one; otherwise the name folded as the source gives
    /// it).  The output section is the target's decision.
    pub section: String,
    /// Bytes allocated by the unit (`dpc_sema::Program::data_sections`),
    /// raw: rounding the block is the target's decision.
    pub size: u32,
    /// Exported (`define`d, ref 7.2.2) variables: symbol and offset, in
    /// offset order.  Other static variables are local (ref 7.2) and get
    /// no symbol.
    pub globals: Vec<(String, u32)>,
    /// Initial values, in source order (a later one overwrites an earlier
    /// one where they overlap, as for a record field given twice, ref
    /// 3.10.4 p. 3-22).  Empty: the block is all zeros.  The bytes not
    /// named stay zero (ref 3.11.1 p. 3-38: components with no
    /// initialisation data are not initialised).
    pub init: Vec<DataInit>,
}

/// The symbol of overlay section `section` (ref 3.14, p. 3-52), as the
/// source names it: the name upper-cased, like every external name
/// (CLAUDE.md 3.15; the map's overlay sections are upper case,
/// `D32 E85718 PCHIST_UNWIRED_D`).  Units share the section through
/// this name, so it is not qualified by the unit's.
pub fn overlay_symbol(section: &str) -> String {
    section.to_ascii_uppercase()
}

/// One initial value in a [`DataArea`], at byte `offset` of the block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataInit {
    pub offset: u32,
    pub value: InitValue,
}

/// An initial value: an integer of `size` bytes (its byte order is the
/// target's), or bytes whose order the language fixes (a set's bit
/// string, ref 3.9.3 Figure 3-6 p. 3-16; a string's characters).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InitValue {
    Int {
        size: u32,
        value: i64,
    },
    Bytes(Vec<u8>),
    /// A pointer-sized address fixed at link time: `addr(...)` of an
    /// object with a static address (owner's ruling on 3.13.4, p. 3-51;
    /// docs/reference-clarifications.md "3.13.4 addr(...) as an initial
    /// value").  The target emits it with a relocation.
    Address(InitAddr),
    /// A bit field of a packed record (ref 3.10.7, p. 3-35: fields "left
    /// to right within bytes and then by increasing byte address"): the
    /// low `width` bits of `value`, most significant first, at bits `bit`
    /// .. `bit + width - 1` of the bytes from the [`DataInit::offset`],
    /// bit 0 the most significant bit of the first byte.  The other bits
    /// of those bytes keep what earlier values gave them.
    Bits {
        bit: u32,
        width: u32,
        value: u64,
    },
}

impl InitValue {
    /// The bytes the value occupies, from its [`DataInit::offset`], on a
    /// target whose pointers are `pointer_size` bytes.
    pub fn size(&self, pointer_size: u32) -> u32 {
        match self {
            InitValue::Int { size, .. } => *size,
            InitValue::Bytes(b) => b.len() as u32,
            InitValue::Address(_) => pointer_size,
            InitValue::Bits { bit, width, .. } => (bit + width).div_ceil(8),
        }
    }
}

/// The address of an [`InitValue::Address`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InitAddr {
    /// A symbol + offset: a routine, or another unit's (`extern`)
    /// variable.
    Symbol { name: String, offset: i32 },
    /// The unit's own static data area of Pascal data section `section`
    /// ([`DataArea::section`]) + offset: a variable of the unit, `define`d
    /// or not (a `static` one has no symbol, ref 7.2).
    Static { section: String, offset: i32 },
}

/// One routine with a body.
#[derive(Clone, Debug, PartialEq)]
pub struct Function {
    /// Assembler symbol (upper-cased, `$` kept; codegen-patterns 11).
    pub symbol: String,
    /// Exported symbol.
    pub global: bool,
    /// The code section the routine goes to (ref 5.7.1; `.text` by
    /// default).
    pub code_section: String,
    /// The data section of the routine's static data (ref 5.7.1; `.data`
    /// by default): the [`DataArea`] its [`Addr::Static`] operands are
    /// offsets into and whose base it loads ([`Self::loads_data_base`]).
    /// A nested routine has its top-level routine's, whose base it
    /// inherits.
    pub data_section: String,
    /// The frame offset below which the pass counters of the counted loops
    /// lie ([`counter_slots`](crate::lower)): the outermost loop's word is
    /// right below, each inner loop's the next one down (codegen-patterns
    /// 2, "A loop's counter").
    pub counters_below: i32,
    /// Bytes of frame used below the frame pointer, raw (not rounded):
    /// `dpc_sema::Routine::frame_size`, then the words of the counted
    /// loops' counters (codegen-patterns 2, "A loop's counter"), the
    /// slots of the `with`
    /// temporaries ([`Self::with_temps`]) and of the temporaries passed
    /// by address ([`Arg::Temp`]).
    pub frame_size: u32,
    /// Locals beyond `link.w` (`dpc_sema::Storage::OutOfFrame`): each one's
    /// pointer slot and offset in the area the prologue reserves below the
    /// register saves, and the area's bytes (0: none).
    pub big_locals: Vec<(i32, u32)>,
    pub big_bytes: u32,
    /// The function result, if this is a function.
    pub result: Option<ResultSpec>,
    /// The frame offset of the function's result variable
    /// (`dpc_sema::FnResult::var`), if this is a function.  A pointer
    /// result assigned by the last statement goes through it
    /// (codegen-patterns 3, "Pointer results").
    pub result_slot: Option<i32>,
    /// The routine makes the unit's data area addressable on entry (m68k:
    /// saves A5 and loads it with the area's address, codegen-patterns 4).
    /// False for a routine that inherits it from its caller (module-local
    /// worker 0xE17778 reads `(0x14,A5)` without loading A5) or does not
    /// need it.  The rule is in `lower.rs` (`set_loads_data_base`), with
    /// [`DataBaseOptions`].
    pub loads_data_base: bool,
    /// The routine calls one declared `abnormal` (ref 5.5.6, p. 5-19): the
    /// selector saves every callee-saved register for it.  Set by
    /// `lower.rs` once every routine is lowered.
    pub calls_abnormal: bool,
    /// The frame offsets of its double locals no nested routine reaches
    /// (m68k, `-cpu mathchip`; [`crate::fpregs`]).
    pub double_locals: Vec<i32>,
    /// How many of them it holds in floating point registers, FP2 up; they
    /// are saved at entry.
    pub fp_held: u8,
    /// The function's result variable is kept in its frame slot
    /// (`result_slot`), its assignments stores there and the slot read
    /// into the result register in the epilogue: it is assigned both
    /// before and after a call of an `abnormal` routine (`lower.rs`
    /// `live_across_abnormal`; bead domain-pascal-wg5u).
    pub result_in_frame: bool,
    /// The unit's data area of [`Self::data_section`] is addressable in
    /// the routine for its whole body: it loads the base
    /// ([`Self::loads_data_base`]), or inherits it and uses the data
    /// (directly or through an `internal` callee that inherits it), so
    /// every caller has made it addressable too.  False for a routine
    /// that neither loads nor needs the base: the register then holds
    /// its caller's value, whatever that is.  The target may reach
    /// header cells of the area through it (m68k: DIR's `(-4,A5)`,
    /// codegen-patterns 4; bead domain-pascal-kplu).  Set with
    /// [`Self::loads_data_base`] (`lower.rs`, `set_loads_data_base`).
    pub has_data_base: bool,
    /// The routine does not load the data base but addresses the unit's
    /// data area from its absolute address (codegen-patterns 4:
    /// AUDIT_$SUSPEND 0xE70DC0, REM_NAME_$REGISTER_SERVER 0xE4A4B2 `lea
    /// <area>.l,A0`); [`DataBaseOptions::absolute`].  Never set together
    /// with [`Self::loads_data_base`].
    pub data_absolute: bool,
    /// The parameters passed by value (ref 5.2 Table 5-1: `val_param` /
    /// `internal`), in parameter order.  The body reads one as
    /// `Expr::Load { addr: Addr::Frame(offset), .. }`; the list lets the
    /// selector recognise those reads (the original loaded parameters
    /// into registers at entry in some routines, codegen-patterns 12.2).
    pub value_params: Vec<ValueParam>,
    /// The frame offsets of the slots of the parameters passed by address
    /// (each slot holds the argument's address), in parameter order.  The
    /// body reaches such a parameter as `Addr::Indirect` on
    /// `Expr::Load { addr: Addr::Frame(offset), .. }`; the list lets the
    /// selector recognise those slots (codegen-patterns 12.2).
    pub address_params: Vec<i32>,
    /// The routine's own local variables of 1, 2 or 4 bytes (not the
    /// function result variable, not parameter copies): frame offset and
    /// IR type, in allocation order.  The selector may hold one in a
    /// register instead of its frame slot (codegen-patterns 12.5); the
    /// slot stays allocated either way.
    pub scalar_locals: Vec<ValueParam>,
    /// For a routine nested in another (ref 2.4): its enclosing routine
    /// and how it reaches the enclosing frame (codegen-patterns 6).
    pub nesting: Option<Nesting>,
    /// The objects of this routine's frame that its nested routines reach
    /// ([`Addr::Enclosing`]): frame offset and size in bytes, in offset
    /// order.  Parameter values and slots among them are read from the
    /// frame at each use, never held in a register (PMAP_$FLUSH 0xE1376C
    /// reloads its `(8,A6)` slot at 0xE1378A, 0xE1379C, 0xE139AE and
    /// 0xE139CA, which 0xE1359C reads as `(8,A2)`); such locals are not in
    /// [`Self::scalar_locals`] (its `(-0x50,A6)`, `(-0x50,A4)` in
    /// 0xE1360C, is only addressed in memory).
    pub uplevel_refs: Vec<(i32, u32)>,
    /// For a program's action part only: the program's own variables
    /// that a backend may hold in registers across the body as it holds
    /// locals ([`BodyStatic`]); empty for every other routine.
    pub body_statics: Vec<BodyStatic>,
    /// The scalar locals of type `univ_ptr` (ref 3.13.2), by frame offset.
    pub univ_locals: Vec<i32>,
    /// The result is of a scalar type other than `univ_ptr`.
    pub plain_result: bool,
    /// A pointer result goes in the data register as well as in the
    /// address register (`d0_return`, `c_param`; ref 5.5.10 p. 5-20).
    pub result_in_both: bool,
    /// A routine of a `program` (ref 7.1), not of a module: its
    /// [`Addr::Static`] data is the program's (codegen-patterns 13: a
    /// merging program merges word constants off A5, /com/login 0x856A,
    /// where the kernel's modules never do).
    pub in_program: bool,
    /// [`dpc_sema::Program::compiler_date`]: the Apollo compiler build the
    /// unit's forms follow, YYYYMMDD; `None` for the latest.
    pub compiler_date: Option<u32>,
    /// In a position-independent unit, the cells (offsets from the data
    /// base) that hold the base of another data section of the unit's own:
    /// what is reached through one is as aligned as its place in the
    /// section.
    pub section_cells: Vec<i32>,
    /// [`dpc_sema::Program::compiler_revision`]: the Apollo compiler
    /// revision the unit's forms follow (`--compiler-revision`).
    pub compiler_revision: Option<String>,
    /// The variables of the routine's data section that are not private to
    /// the module as a whole: the exported ones (`define`, ref 7.2) and
    /// (not under Rev 8.89, where no site tells) those a routine declares
    /// `static`: offset and size.  How a 0 is stored under Rev 8.89 goes
    /// by them (bead domain-pascal-hha4), and whether an MC68020 operand
    /// scales its index (bead domain-pascal-9jvz).
    pub open_statics: Vec<(i32, u32)>,
    /// A program of Apollo's 8.7(10) compiler (`--compiler-revision=
    /// 8.7.10`): a word variable plus or minus a constant is computed in 32
    /// bits (lowering's `binary`), except for one held in a register.
    pub wide_word_sums: bool,
    /// [`dpc_sema::Program::redundant_zero_test`].
    pub redundant_zero_test: bool,
    /// [`dpc_sema::Program::pic`]: the routine takes its data base from A0
    /// (`movea.l A0,A5`), which its entry stub set.
    pub pic: bool,
    /// A program (or program-form or Rev 8.7.127 module): a function's result compared
    /// with a constant is formed as a boolean (`Scc; tst.b`).
    pub call_compare_scc: bool,
    /// A program (or program-form module): the labels of a `case` arm with
    /// several are tested last first.
    pub case_labels_reversed: bool,
    /// [`dpc_sema::Program::large_statics`] of [`Self::data_section`]:
    /// the routine's [`Addr::Static`] data from this offset on is the
    /// unit's large statics, which the target may address otherwise than
    /// the rest of the block (m68k: absolutely, even below 0x8000;
    /// codegen-patterns 2, "Size-class layout").  `None`: no large
    /// statics (always without `--size-class-layout`, except under Rev
    /// 8.89).
    pub large_statics_from: Option<i32>,
    /// The unit's statics in [`Self::data_section`] that are arrays: each
    /// one's offset and size, for the merging of constant stores
    /// (`dpc-m68k`'s `merge`: a program keeps stores to array elements
    /// apart, Reported by ../source, SR10.2 /com/wbak setup_entry_info).
    pub static_arrays: Vec<(i32, u32)>,
    /// The real value parameters that arrive in floating point registers
    /// (`dpc_target::Target::fp_arg_registers`; aarch64): each one's home
    /// (a frame object of `dpc-sema`'s), register number and size (4 or
    /// 8); one for each member of a `c_param` HFA record, at the member's
    /// place in the record's home.  The backend stores the registers there
    /// at entry.
    pub fp_params: Vec<(i32, u8, u32)>,
    /// A real function result's size (4 or 8) when the target returns it
    /// in a floating point register (aarch64: s0/d0); `None` otherwise.
    pub real_result: Option<u32>,
    /// On a target whose record results follow the platform's C convention
    /// (`dpc_target::Target::native_record_results`), a function whose
    /// result goes through a hidden address: the result's shape.  The
    /// address's home is the first argument offset, as elsewhere; the
    /// backend fills it at entry (aarch64: from x8, or with the address of
    /// a place in its own frame for a result it returns in registers) and
    /// loads the result registers from it at the end.
    pub hidden_result: Option<Aggregate>,
    /// The routine's own heading, where [`CallAbi::heading`] is given.
    pub heading: Option<Heading>,
    /// The value parameters passed by address that the routine copies into
    /// its frame on entry (ref 5.2 Table 5-1, p. 5-5, "no mode", default
    /// convention: "Creates local copies of arguments and makes direct
    /// references to them"), in parameter order.  The body reads and writes
    /// the copy, an ordinary frame object at [`ParamCopy::copy`]; the
    /// selector emits the copies after the entry loads and before the
    /// body (codegen-patterns 1.2, "Value parameters passed by address").
    pub param_copies: Vec<ParamCopy>,
    /// The temporaries of the routine's `with` statements (ref "With",
    /// p. 4-212: the record "evaluated only once"): pseudo frame offsets
    /// from [`WITH_TEMP_BASE`] down, outside the frame, each the
    /// pointer to one `with` record reached at run time.  The body assigns
    /// one with a [`StmtKind::Store`] at the statement's start and reaches
    /// the record as [`Addr::Indirect`] on its [`Expr::Load`]; the selector
    /// holds each in an address register, never in memory (codegen-patterns
    /// 5.2, "`with`"), but [`Function::frame_size`] reserves a 4-byte slot
    /// for each that holds an array element's address, as the original
    /// did (codegen-patterns 2, "Frame size"; bead domain-pascal-s9g0);
    /// a pointer's gets none (HINT_$ADD_NET 0xE49C76; Uncertain, bead
    /// domain-pascal-njy0) but under `--with-pointer-slots`.
    pub with_temps: Vec<i32>,
    /// The slots [`Function::frame_size`] reserves for them: temporary,
    /// frame offset.
    pub with_slot_of: Vec<(i32, i32)>,
    /// The labels of this routine that a routine nested in it jumps to (a
    /// non-local `goto`, ref "Goto", p. 4-97), and the frame slot where
    /// the routine keeps the unit's data base for them: the original's
    /// form (reported from SR10.2 /lib, not the kernel: dblib's get_caller
    /// `move.l A5,(-180,A6)` at entry, `movea.l (-180,A6),A5` at its
    /// label 0x11274; the nested routine's `pea label; pea frame; jsr
    /// pas_$nlg2`, which leaves the frames between without their
    /// epilogues, so no register keeps a value across such a label).
    /// Empty and `None` for most routines.
    pub nonlocal_labels: Vec<u32>,
    pub data_base_slot: Option<i32>,
    pub body: Vec<Stmt>,
    pub span: Span,
}

/// One value parameter the callee copies on entry ([`Function::param_copies`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamCopy {
    /// Frame offset of the argument slot, which holds the argument's
    /// address (`dpc_sema::Param::slot_offset`).
    pub slot: i32,
    /// Frame offset of the copy (`dpc_sema::Param::copy_offset`).
    pub copy: i32,
    /// The parameter type's size in bytes.
    pub bytes: u32,
    pub span: Span,
}

/// How a nested routine finds its enclosing routine's frame (ref 2.4
/// "Nested Routines"; codegen-patterns 6, `tools/nestsurvey.py`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nesting {
    /// The enclosing routine's symbol.
    pub parent: String,
    pub link: StaticLink,
}

/// Where a nested routine's static link (the enclosing routine's frame
/// pointer) comes from.  The rule (codegen-patterns 6, Verified by survey:
/// 11 of 11 and 75 of 75 nested routines of the image): passed by the
/// caller exactly when the routine needs it (reaches the enclosing frame or
/// passes the link on; ROUTE_$SERVICE's nested 0xE69E40, which does not,
/// is called by its sibling with no A1 load, 0xE69F3C) and some call of
/// the routine comes from a routine other than its enclosing one (a
/// sibling, the routine itself, a deeper one).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StaticLink {
    /// The caller passes it (m68k: in A1, `movea.l A6,A1` / `movea.l
    /// An,A1` before the `bsr`; the callee copies it, 0xE135A4 `movea.l
    /// A1,A2`).
    Passed,
    /// Only the enclosing routine calls it, so the enclosing frame is the
    /// caller's: the dynamic link the routine's own frame saved (m68k:
    /// `movea.l (A6),An`, 0xE13616).
    CallerFrame,
}

impl Function {
    /// A procedure with an empty body (codegen-patterns 2: compiled to a
    /// bare `rts`, TIME_$Q_INIT 0xE16C5C, MT_$RELEASE 0xE70A4C).  It
    /// never loads the data base.
    pub fn is_empty_procedure(&self) -> bool {
        self.result.is_none() && self.body.is_empty()
    }
}

/// Which routines make the unit's data area addressable on entry, beyond
/// the default rule (codegen-patterns 4, "Two modes"; `dpc --a5-*`).
///
/// The default ("used mode"): an exported routine loads the data base iff
/// it addresses the unit's data, directly or through `internal` routines
/// of the unit it calls that do not load it themselves; an `internal`
/// routine never loads it (it inherits it).  A routine compiled to a bare
/// `rts` ([`Function::is_empty_procedure`]) never loads it.  Names are
/// matched case-insensitively against routine symbols.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DataBaseOptions {
    /// "Always mode" from each of these routines on, within its code
    /// section (one switch per map segment, and a unit's code section is
    /// one segment; at most one name per section): it and every later
    /// exported routine of its section load the data base whatever their
    /// body (SMD 0xE1D750: SMD_$COPY_FONT_TO_MD_HDM does not,
    /// SMD_$BUSY_WAIT 0xE1D8A4 and SMD_$LITES do).
    pub always_from: Vec<String>,
    /// These routines load the data base whatever their body, `internal`
    /// ones included (the switch-backs of PKT 0xE1202C, XPD 0xE5AF38,
    /// FILE_ 0xE5D050; the unnamed routines that load it, e.g. 0xE14B12,
    /// RING 0xE76048).
    pub always: Vec<String>,
    /// These exported routines do not load the data base and address the
    /// unit's data absolutely (AUDIT_$SUSPEND 0xE70DB6, AUDIT_$RESUME
    /// 0xE70DD6, REM_NAME_$REGISTER_SERVER 0xE4A4AE).
    pub absolute: Vec<String>,
}

/// Whether a multiplication by the constant `c` is done with shifts and
/// adds (codegen-patterns 8, "Multiplication by a constant"): `c` = 2^s × m with m = 1 or 2^k ± 1
/// (2^k - 1 for k >= 3), `c` in 1..=0xffff.  Not 2^k - 1 where the 2^s
/// takes two shifts (s > 8): ×7680 is `mulu.w #7680,D0`, 5 sites of the
/// SAU7 image (0x3C495A06, 0x3C496E68, 0x3C496EA6, 0x3C49711C,
/// 0x3C499116).
pub fn by_shifts(c: i64) -> bool {
    if !(1..=0xffff).contains(&c) {
        return false;
    }
    let s = c.trailing_zeros();
    let m = (c >> s) as u32;
    m == 1 || (m - 1).is_power_of_two() || (m > 3 && s <= 8 && (m + 1).is_power_of_two())
}

thread_local! {
    static LONG_BY_SHIFTS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Sets, for the routines selected next on this thread, whether a longword
/// times any positive constant is shifts and adds ([`long_by_shifts`]):
/// so under Pascal Rev 8.89.
pub fn set_long_by_shifts(on: bool) {
    LONG_BY_SHIFTS.with(|x| x.set(on));
}

/// Whether a longword (not a widened word) times `c` is shifts and adds,
/// not an M$ARITH call:
///
/// - `c` of [`by_shifts`], and a power of two of 2^16 or more (RING_$GET_ID
///   0xE2FA54 `clr.l D2; move.b (18,A1),D2; swap D2; clr.w D2`);
/// - any positive `c` under Rev 8.89 ([`set_long_by_shifts`]): neither of
///   DOMAIN C 6.9's images passes a constant to M$MIS or M$MIU (Reported
///   by domain-c: 26 cc.a88k 0x0B4B4A, 163808 cc.m68k 0x099E60).  The
///   kernel calls (250000 0xE16914, 60296 0xE14C02).
pub fn long_by_shifts(c: i64) -> bool {
    let pow2 = (0x1_0000..=0x8000_0000).contains(&c) && c & (c - 1) == 0;
    by_shifts(c) || pow2 || ((1..0x8000_0000).contains(&c) && LONG_BY_SHIFTS.with(|x| x.get()))
}

/// Whether a multiplication by the constant `c` that is not done with
/// shifts and adds ([`by_shifts`]) is one `mul<s>.w` (codegen-patterns 8,
/// "Multiplication by a constant"; `tools/arithsurvey.py scale`): `c` in
/// 1..=0xffff with an odd part of three bits or more, except 13: of three
/// bits 11 (×44, TPAD_$SET_UNIT_MODE 0xE69826; ×352), 19 (×76), 21 (×336,
/// 0xE395AA; ×84, HINT_$GET_HINTS 0xE4999A), 25 (×100, VTOC_$MOUNT
/// 0xE38614), 35 (×280, 31 sites of the SAU7 image, SMD_$REL_DISPLAY
/// 0x3C481EBC), 67 (×268, 0xE1D7A2), 69 (×276, SAU9), 145 (×580,
/// 0xE2FB08), all `mul<s>.w`.  Odd part 13 is done bit by bit (×26,
/// NETLOG_$LOG_IT 0xE71BBA, the one such site, the same on SAU7 and SAU9).
/// Constants of 1..127 in place, `mulu.w #3`, `#30`, `#60`, are the
/// hand-written calendar code's.
pub fn by_mul_insn(c: i64) -> bool {
    if !(1..=0xffff).contains(&c) || by_shifts(c) {
        return false;
    }
    (c >> c.trailing_zeros()) != 13
}

/// A variable of a program's own data ([`Addr::Static`]) that only the
/// program's action part references: a variable of 1, 2 or 4 bytes of an
/// ordinal, set or pointer type, declared at the program's level in its
/// default data section, not `define`d, not volatile, and named by no
/// other routine of the unit (ref 2.4: a nested routine reaches it too).
/// Apollo's compiler holds such a variable in a register across the
/// action part, its home in the data block written only for a call that
/// takes its address (Reported, SR10.2 /com: dlf 0x81F8, crf, catf, fst;
/// bead domain-pascal-2w9l).  The lowering lists the candidates; the
/// backend decides which it holds ([`Self::local`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BodyStatic {
    /// The variable's place: in the data block from the lowering; a
    /// backend adds the routine's own locals whose address a call takes
    /// (bead domain-pascal-cjlr4), in the frame.
    pub home: Home,
    pub ty: Scalar,
    /// Set by a backend that holds the variable as a register local: the
    /// pseudo frame offset (from [`BODY_STATIC_BASE`] down, outside any
    /// frame) that stands for it in the body.  `None` from the lowering.
    pub local: Option<i32>,
}

/// The pseudo locals ([`BodyStatic::local`]) a call by address goes with:
/// the one stored to the object before the pushes, and the one read back
/// from it after the call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeldArg {
    pub store: Option<i32>,
    pub load: Option<i32>,
    /// Set by the lowering: the parameter is `out` (ref 5.3.2, p. 5-7), so
    /// the call sets the object and does not read it.
    pub out: bool,
}

/// Where a [`BodyStatic`] lives when it is not in a register.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Home {
    /// `Addr::Static(_)`.
    Static(i32),
    /// `Addr::Frame(_)`.
    Frame(i32),
}

impl Home {
    pub fn of(a: &Addr) -> Option<Home> {
        match a {
            Addr::Static(o) => Some(Home::Static(*o)),
            Addr::Frame(o) => Some(Home::Frame(*o)),
            _ => None,
        }
    }

    pub fn addr(self) -> Addr {
        match self {
            Home::Static(o) => Addr::Static(o),
            Home::Frame(o) => Addr::Frame(o),
        }
    }

    /// Whether `a` is in the `n` bytes at this home.
    pub fn covers(self, a: &Addr, n: i32) -> bool {
        match (self, a) {
            (Home::Static(h), Addr::Static(o)) | (Home::Frame(h), Addr::Frame(o)) => h <= *o && *o < h + n,
            _ => false,
        }
    }
}

/// The first pseudo frame offset a backend gives a held [`BodyStatic`]
/// (8 bytes apart, downward): outside any frame, between the `with`
/// temporaries' (`WITH_TEMP_BASE`) and the result temporaries'.
pub const BODY_STATIC_BASE: i32 = -0x5000_0000;

/// The first pseudo frame offset a backend gives a scaled `for` index that
/// it steps in a register (4 bytes apart, upward): outside any frame,
/// above the `with` temporaries' (`WITH_TEMP_BASE`).
pub const SCALED_INDEX_BASE: i32 = -0x3000_0000;

/// A parameter passed by value: where its value is in the frame and its
/// IR type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValueParam {
    /// Frame-pointer offset of the value (`dpc_sema::Param::value_offset`).
    pub offset: i32,
    pub ty: Scalar,
}

/// Where a function leaves its result: a register class and the type of
/// the value.  The target maps the class to a register (m68k: Data = D0,
/// Address = A0; codegen-patterns 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResultSpec {
    pub class: ResultClass,
    pub ty: Scalar,
}

/// The result register class (mirrors `dpc_sema::conv::ResultReg`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultClass {
    Data,
    Address,
    AddressAndData,
}

/// Width of a scalar value or memory access.
/// Where a bit field lies in the unit that holds it (ref 3.10.7;
/// `lower.rs`, `bit_field`): `width` bits whose least significant is bit
/// `shift` (0 = least significant) of the byte, word or longword `unit`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BitField {
    pub unit: Width,
    pub shift: u32,
    pub width: u32,
}

impl BitField {
    /// The field's bits within the unit.
    pub fn mask(self) -> i64 {
        ((1i64 << self.width) - 1) << self.shift
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Width {
    /// 1 byte.
    Byte,
    /// 2 bytes.
    Word,
    /// 4 bytes.
    Long,
    /// 8 bytes: a pointer on a target whose pointers are 8 bytes (aarch64,
    /// docs/aarch64.md), never an integer.  [`Width::of_size`] does not
    /// give it; lowering gives it to pointer types only (`width_of_type`).
    Quad,
}

impl Width {
    /// The width of an object of `size` bytes, if it is a scalar width.
    pub fn of_size(size: u32) -> Option<Width> {
        match size {
            1 => Some(Width::Byte),
            2 => Some(Width::Word),
            4 => Some(Width::Long),
            _ => None,
        }
    }

    pub fn bytes(self) -> u32 {
        match self {
            Width::Byte => 1,
            Width::Word => 2,
            Width::Long => 4,
            Width::Quad => 8,
        }
    }
}

/// Whether a scalar's bits are read as two's complement or as an unsigned
/// number.  The rule from source types is in `lower.rs` (`sign_of`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    Signed,
    Unsigned,
}

/// The IR type of a scalar value: how many bytes, and how to read them.
///
/// The width alone decides memory accesses and register moves; the sign
/// matters only to operations that widen, compare, divide, multiply or
/// shift right (codegen-patterns 8; e.g. 0xE177A6..0xE177B8 `clr.l D1;
/// move.w D0,D1` zero-extends a `0..65535` word, `cmpi.w #0x400,D1; bcc`
/// compares it unsigned).
///
/// `pointer` tells a pointer value (a pointer, `univ_ptr` or routine
/// pointer type, an address) from an unsigned longword integer (a
/// non-negative subrange such as `0..2147483647`, `lower.rs` `sign_of`):
/// both are compared unsigned, but the selector holds pointers in
/// address registers and returns them in A0 (codegen-patterns 3, 12.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scalar {
    pub width: Width,
    pub sign: Sign,
    pub pointer: bool,
    /// Of a pointer: the alignment in bytes that the type it points to
    /// declares (`aligned(n)`, `natural`, `device`; ref 3.15.6.6, p.
    /// 3-74), 0 when it says nothing or the target has no use for it
    /// (`dpc_sema::Program::declared_alignment`: always 0 on the m68k).
    pub points_at: u8,
}

impl Scalar {
    pub const fn signed(width: Width) -> Scalar {
        Scalar {
            width,
            sign: Sign::Signed,
            pointer: false,
            points_at: 0,
        }
    }

    pub const fn unsigned(width: Width) -> Scalar {
        Scalar {
            width,
            sign: Sign::Unsigned,
            pointer: false,
            points_at: 0,
        }
    }

    /// An integer of this width and sign.
    pub const fn integer(width: Width, sign: Sign) -> Scalar {
        Scalar {
            width,
            sign,
            pointer: false,
            points_at: 0,
        }
    }

    /// A pointer value (4 bytes, unsigned).
    pub const POINTER: Scalar = Scalar {
        width: Width::Long,
        sign: Sign::Unsigned,
        pointer: true,
        points_at: 0,
    };

    /// A Pascal boolean (1 byte, 0xFF true, 0 false; ref 3.5.3 p. 3-11).
    /// Signed: the image tests booleans with `tst.b` and `bmi`/`bpl`
    /// (codegen-patterns 5, 7).
    pub const BOOLEAN: Scalar = Scalar::signed(Width::Byte);

    pub fn is_signed(self) -> bool {
        self.sign == Sign::Signed
    }

    pub fn bytes(self) -> u32 {
        self.width.bytes()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum StmtKind {
    /// Evaluate the value into the function's result register.  Produced
    /// for `f := e` when it is the last statement of `f` (see
    /// `lower.rs`, `result_assignment`).
    SetResult(Expr),
    /// Store `value` into the scalar object at `addr`: `d := e` for a
    /// designator `d` other than a function result.  `value` has the
    /// object's width (a constant is given the object's type).
    Store { addr: Addr, value: Expr },
    /// Store `value` into a bit field of a packed record (ref 3.10.7):
    /// the bits `field` names of the byte, word or longword at `addr`;
    /// the other bits of that unit are kept.  `value` has the field's
    /// type (a constant is given it).  `mask`: the value's type admits
    /// values outside the field's, so the value is masked to the field's
    /// bits before it is merged (codegen-patterns 5.3).
    StoreBits {
        addr: Addr,
        field: BitField,
        value: Expr,
        mask: bool,
    },
    /// `a[index] := value` for an element of a packed array of booleans
    /// at `array` (one bit per element, ref 3.11.4.2 Table 3-5 p. 3-47;
    /// [`Expr::BitElem`] gives where it lies), `value` a constant (true
    /// sets the bit, false clears it; the other bits are kept).  `index`
    /// is a word; `lo` the array's lower bound; `bytes` the array's size.
    StoreBitElem {
        array: Addr,
        bytes: u32,
        index: Expr,
        lo: i64,
        value: bool,
    },
    /// Member `elem` (a word, run-time) of the set of `bytes` bytes (more
    /// than 4: not register-sized) in memory at `set` set (`value` true)
    /// or cleared (false); with `only`, every other member is cleared
    /// first: `s := s + [k]`, `s := s - [k]`, `s := [k]` (ref "Set
    /// Operations", pp. 4-173..4-175; layout ref 3.9.3, Figure 3-6: member
    /// k is bit k mod 8 of the byte at `(bytes*8 - 1 - k) div 8`, as for
    /// [`Expr::SetMemberAt`]).  A member beyond the set's bits is not one of
    /// the set's values (ref 3.9.3); `guard`: the element's type has such
    /// values (Rev 8.89 then leaves the set alone, the kernel's compilers
    /// do not check).
    StoreSetMember {
        set: Addr,
        bytes: u32,
        elem: Expr,
        value: bool,
        only: bool,
        guard: bool,
    },
    /// Members `lo..hi` (words, run-time) of the set of `bytes` bytes (more
    /// than 4) in memory at `set` set (`value` true) or cleared (false),
    /// `hi` taken no higher than the set's last member and nothing done
    /// when the range is empty (unsigned: `lo` above `hi`); with `clear`,
    /// the whole set is cleared first: a range `lo .. hi` of a set
    /// constructor (ref 3.9.3; "Set Operations", p. 4-173), `s := [lo ..
    /// hi]`, `s := s + [lo .. hi]`, `s := s - [lo .. hi]`.  `hi` is
    /// evaluated before `lo`, `lo` once (SAU8 MST_$INIT 0x3C33F0E..
    /// 0x3C33F8C: the top clamped with `cmpi.w #127; bls`, the count
    /// `sub.w lo`, `bcs` past the loop, the members set downward by
    /// `bset`).
    StoreSetRange {
        set: Addr,
        bytes: u32,
        lo: Expr,
        hi: Expr,
        value: bool,
        clear: bool,
    },
    /// The constant `bits` (the set's bytes, big-endian, ref 3.9.3 Figure
    /// 3-6) stored into the set of `bits.len()` bytes (more than 4: not
    /// register-sized) at `set`: `s := c`.  Kept apart from scalar
    /// [`StmtKind::Store`]s, whose neighbouring constants the selector
    /// merges or loads by `moveq` (codegen-patterns 13): a set constant is
    /// stored a longword at a time with `move.l #imm` (MST_$INIT 0xE30B98
    /// `clr.l; move.l #1`, MSG_$INIT 0xE31BD4).
    StoreSetConst { set: Addr, bits: Vec<u8> },
    /// Copy `bytes` bytes from the object at `src` to the object at `dst`:
    /// `d := s` for a record or array that is not scalar-sized, or for an
    /// array of char of any size (ref "Assignment", p. 4-25).  The objects
    /// do not overlap partially (two designators of the same type are the
    /// same object or disjoint).  `chars`: the object is an unpacked
    /// one-dimensional array of `char`, which the original copies byte by
    /// byte, at any address, where it copies a record by longwords
    /// (codegen-patterns 5.2, "Arrays of char": CAL_$WRITE_TIMEZONE
    /// 0xE3E694 four `move.b (A0)+,(A1)+`, 0xE3E62A three `move.l
    /// (A1)+,(A3)+` for the record holding it; ACL_ 0xE45134 `moveq #23;
    /// move.b (A1)+,(A2)+; dbf`; bead domain-pascal-40r2).
    Copy {
        dst: Addr,
        src: Addr,
        bytes: u32,
        chars: bool,
    },
    /// `d := s` for two varying strings ("Variable-Length String
    /// Operations", "varying := varying", p. 4-205): the length word, the
    /// current length's characters and the trailing null, copied from
    /// `src` to `dst`, so as many bytes as `src`'s length word says plus
    /// three.  The original copies longwords, `(length + 2) div 4 + 1` of
    /// them (Reported by ../source: SR10.2 /lib/swtlib login_$full_login
    /// 0x21362 `move.w (A2),D1; addq.w #2,D1; lsr.w #2,D1; move.l
    /// (A2)+,(A3)+; dbf D1`; bead domain-pascal-gttw).
    /// `dst_bytes` and `src_bytes` are the two strings' sizes, the most
    /// the copy can write or read.
    VaryingCopy {
        dst: Addr,
        src: Addr,
        dst_bytes: u32,
        src_bytes: u32,
    },
    /// A procedure call (ref 5.2).
    Call(Call),
    /// Store `value` (a constant of the element type) into `count`
    /// consecutive objects of `value`'s type, the first at `start`: a
    /// `for` loop over an array whose index is used for nothing else
    /// (`lower.rs`, `fill`).  `count` >= 1.  The lowering forms it only
    /// for a `value` of 0; a loop storing another constant is a
    /// [`StmtKind::For`] (bead domain-pascal-1owb).
    Fill {
        start: Addr,
        count: u32,
        value: Expr,
    },
    /// `if cond then then_ else else_` (ref "If", p. 4-99).  An empty
    /// `else_` is an `if` without `else`; `then_` is never empty.
    If {
        cond: Cond,
        then_: Vec<Stmt>,
        else_: Vec<Stmt>,
    },
    /// `repeat body until until` (ref "Repeat/Until", p. 4-161): the body runs
    /// at least once, and again while `until` is false.  `until` is `None`
    /// for a condition whose value is the constant `false` (`repeat ...
    /// until false`, the reference's examples, e.g. p. 4-42): a loop with
    /// no test, left only by `exit`, `return` or `goto` (codegen-patterns
    /// 7.2).
    Repeat {
        body: Vec<Stmt>,
        until: Option<Cond>,
    },
    /// `while cond do body` (ref "While", p. 4-208): the body runs while
    /// `cond` is true, tested before each iteration.  `body` is never
    /// empty.
    While { cond: Cond, body: Vec<Stmt> },
    /// A `for` loop (ref "For", pp. 4-88..4-90) that is not a
    /// [`StmtKind::Fill`]; see [`ForLoop`].
    For(ForLoop),
    /// `exit` (ref "Exit", p. 4-77): leave the innermost enclosing loop
    /// (`for`, `while`, `repeat`) for the statement after it.
    Exit,
    /// `next` (ref "Next", p. 4-123): skip the rest of the innermost
    /// enclosing loop's body and go on with its next iteration (the test
    /// of a `while` or `repeat`, the step of a `for`).
    Next,
    /// `case selector of ... otherwise ... end` (ref "Case", pp.
    /// 4-36..4-37).  `selector` is a word or a longword (a byte selector
    /// is widened by lowering); every label fits its type and no label
    /// occurs twice.  `arms` are in source order, an arm's labels in source
    /// order; an arm's `body` may be empty (an empty statement).  When no
    /// label matches and there is no `otherwise`, execution continues
    /// after the statement: Domain Pascal "does not detect the lack of a
    /// case statement constant corresponding to a run-time case value"
    /// (ref Appendix D, ISO 6.8.3.5, p. D-4).  `otherwise`, when present,
    /// is not empty.
    Case {
        selector: Expr,
        arms: Vec<CaseArm>,
        otherwise: Option<Vec<Stmt>>,
    },
    /// `return` (ref "Return", p. 4-166): leave the routine.
    Return,
    /// `disable` (ref Appendix E, p. E-3): turn the interrupt enable off
    /// (m68k: raise the priority mask to 7, codegen-patterns 10).
    Disable,
    /// `enable` (ref Appendix E, p. E-4): turn the interrupt enable on
    /// (m68k: priority mask 0, codegen-patterns 10).
    Enable,
    /// `discard(e)` (ref "Discard", p. 4-62) of a value that is not a
    /// call: evaluate `e` for its effect, drop the value.  Only
    /// [`Expr::SetSr`] is produced (`lower.rs`); a discarded function call
    /// is a [`StmtKind::Call`].
    Discard(Expr),
    /// The point a label marks (ref 2.2.2.1, p. 2-11; "Goto", p. 4-95):
    /// `L: s` is `Label(L)` followed by `s` in the same sequence.  The
    /// number is the label's within the routine, from 0; each occurs once.
    Label(u32),
    /// `goto L` (ref "Goto", pp. 4-95..4-97) to a label of the routine
    /// itself (`Label(L)` occurs in the body).  Lowering refuses a jump
    /// into a loop or a `case` from outside it, and a non-local `goto`.
    Goto(u32),
}

impl StmtKind {
    /// The statement sequences nested in this statement: an `if`'s two
    /// parts, a loop's body, a `case`'s arms and `otherwise` part.
    pub fn bodies(&self) -> Vec<&[Stmt]> {
        match self {
            StmtKind::If { then_, else_, .. } => vec![then_, else_],
            StmtKind::Repeat { body, .. } | StmtKind::While { body, .. } => vec![body],
            StmtKind::For(l) => vec![&l.body],
            StmtKind::Case {
                arms, otherwise, ..
            } => arms
                .iter()
                .map(|a| a.body.as_slice())
                .chain(otherwise.as_deref())
                .collect(),
            _ => vec![],
        }
    }
}

/// The routines that come back twice whatever their declaration says
/// (../source
/// docs/sau31-native-format.md, 6.4).
pub const TWICE: [&str; 6] = ["pfm_$cleanup", "pfm_$nl_mark", "setjmp", "_setjmp", "sigsetjmp", "vfork"];

/// Visit every statement of `body` and of the sequences nested in it, each
/// statement before the ones inside it.
pub fn visit_stmts<'a>(body: &'a [Stmt], f: &mut dyn FnMut(&'a Stmt)) {
    for s in body {
        f(s);
        for b in s.kind.bodies() {
            visit_stmts(b, f);
        }
    }
}

/// Visit every expression of statement `s`, outermost first: those of
/// its conditions, addresses and calls, but not those of the statements
/// nested in it ([`StmtKind::bodies`]).
pub fn stmt_exprs<'a>(s: &'a Stmt, f: &mut dyn FnMut(&'a Expr)) {
    fn addr<'a>(a: &'a Addr, f: &mut dyn FnMut(&'a Expr)) {
        match a {
            Addr::Indirect { base, .. } => expr(base, f),
            Addr::Index { base, index, .. } => {
                addr(base, f);
                expr(index, f);
            }
            Addr::Volatile { addr: a, .. } => addr(a, f),
            Addr::Frame(_)
            | Addr::Enclosing(_)
            | Addr::Symbol { .. }
            | Addr::Const(_)
            | Addr::Static(_)
            | Addr::OtherStatic { .. } => {}
        }
    }
    fn call<'a>(c: &'a Call, f: &mut dyn FnMut(&'a Expr)) {
        for a in &c.args {
            match a {
                Arg::Value { value, .. } | Arg::Temp { value, .. } => expr(value, f),
                Arg::Address { addr: a, .. } => addr(a, f),
                Arg::Call { call: c, .. } => call(c, f),
            }
        }
        if let Callee::Pointer(e) = &c.callee {
            expr(e, f);
        }
    }
    fn cond<'a>(c: &'a Cond, f: &mut dyn FnMut(&'a Expr)) {
        match c {
            Cond::Compare { lhs, rhs, .. } => {
                expr(lhs, f);
                expr(rhs, f);
            }
            Cond::Test(e) | Cond::Odd(e) => expr(e, f),
            Cond::Not(c) => cond(c, f),
            Cond::AndThen(a, b) | Cond::OrElse(a, b) | Cond::And(a, b) | Cond::Or(a, b) => {
                cond(a, f);
                cond(b, f);
            }
            Cond::Block { lhs, rhs, .. } => {
                addr(lhs, f);
                addr(rhs, f);
            }
            Cond::SetEmpty { set, .. } => addr(set, f),
        }
    }
    fn expr<'a>(e: &'a Expr, f: &mut dyn FnMut(&'a Expr)) {
        f(e);
        match e {
            Expr::Const { .. } => {}
            Expr::Load { addr: a, .. } | Expr::Bits { addr: a, .. } | Expr::AddrOf(a) => addr(a, f),
            Expr::BitElem { array, index, .. } => {
                addr(array, f);
                expr(index, f);
            }
            Expr::SetMember { elem, set, .. } => {
                expr(elem, f);
                expr(set, f);
            }
            Expr::SetMemberAt { elem, set, .. } => {
                expr(elem, f);
                addr(set, f);
            }
            Expr::SetOp { lhs, rhs, .. } | Expr::Binary { lhs, rhs, .. } => {
                expr(lhs, f);
                expr(rhs, f);
            }
            Expr::SetOf { elem: x, .. }
            | Expr::Unary { operand: x, .. }
            | Expr::Convert { value: x, .. }
            | Expr::SetSr(x) => expr(x, f),
            Expr::Call { call: c, .. } => call(c, f),
            Expr::Test(c) => cond(c, f),
        }
    }
    match &s.kind {
        StmtKind::SetResult(e) | StmtKind::Discard(e) => expr(e, f),
        StmtKind::Store { addr: a, value } | StmtKind::StoreBits { addr: a, value, .. } => {
            addr(a, f);
            expr(value, f);
        }
        StmtKind::StoreBitElem { array, index, .. } => {
            addr(array, f);
            expr(index, f);
        }
        StmtKind::StoreSetMember { set, elem, .. } => {
            addr(set, f);
            expr(elem, f);
        }
        StmtKind::StoreSetRange { set, lo, hi, .. } => {
            addr(set, f);
            expr(lo, f);
            expr(hi, f);
        }
        StmtKind::StoreSetConst { set, .. } => addr(set, f),
        StmtKind::Copy { dst, src, .. } | StmtKind::VaryingCopy { dst, src, .. } => {
            addr(dst, f);
            addr(src, f);
        }
        StmtKind::Call(c) => call(c, f),
        StmtKind::Fill { start, value, .. } => {
            addr(start, f);
            expr(value, f);
        }
        StmtKind::If { cond: c, .. } | StmtKind::While { cond: c, .. } => cond(c, f),
        StmtKind::Repeat { until, .. } => {
            if let Some(c) = until {
                cond(c, f);
            }
        }
        StmtKind::For(l) => {
            if let Some(h) = &l.home {
                addr(h, f);
            }
            expr(&l.from, f);
            expr(&l.to, f);
        }
        StmtKind::Case { selector, .. } => expr(selector, f),
        StmtKind::Exit
        | StmtKind::Next
        | StmtKind::Return
        | StmtKind::Disable
        | StmtKind::Enable
        | StmtKind::Label(_)
        | StmtKind::Goto(_) => {}
    }
}

/// `for index := from to|downto to do body` (ref "For", pp. 4-88..4-90).
///
/// The index variable is a local of the routine (a byte, word or longword
/// in its frame,
/// [`Self::index`]) that the body does not assign, that nothing assigns or
/// addresses outside the bodies of `for` loops over it, and that is read
/// outside them only by the statements after a loop in the loop's own
/// sequence (`lower.rs`, `for_loop`, `check_for_indices`; a loop with a
/// run-time bound too, the target setting the index before its guard; an
/// index used otherwise is kept in memory, [`Self::home`], bead
/// domain-pascal-trdz):
/// the target may keep it in a register for the loop and those statements
/// (codegen-patterns 7.4: the frame slot stays allocated; the body may
/// pass the index by address to a value or `in` parameter,
/// `Arg::Address` not `writable`, for which the target stores the register
/// to the slot first).  The body reads it as `Expr::Load { addr:
/// Addr::Frame(..) }`.
/// `from` and `to` have the index's type, except that for an index other
/// than a signed word held in a register (a byte or longword index, an
/// unsigned one, one with a [`Self::home`]), and for a signed word one
/// whose bound is a longword expression or function result (not a
/// longword variable, read as its low word), a run-time integer bound
/// wider than the index keeps its own type: the target computes the guard and
/// the count in a type holding the values of both, so that a bound outside
/// the index's type gives an empty range (reference-clarifications
/// question 47).  Ref p. 4-90: "If you set up a
/// meaningless relationship between the start_exp and the stop_exp ...
/// Pascal does not execute the loop even once"; the value of the index
/// after a loop that ends normally is not defined (message 235,
/// "Potential illegal use of FOR index variable", ref p. 9-31).
///
/// What a target must give a read after the loop: after an `exit`,
/// `goto` or `return` out of the body (ref p. 4-90), the index's value
/// there; after normal termination, one step past the last value (`to +
/// 1`, or `to - 1` for `downto`), as Apollo's compiler leaves it
/// (codegen-patterns 7.4, "The index read after its loop": ACL_$CHECK_
/// DEBUG_RIGHTS 0xE48BBC, PROC2_$PGROUP_SET 0xE41F0E), which kernel code
/// relies on (`if new_idx > 70`) and `tests/exec/for_index.pas` checks.
#[derive(Clone, Debug, PartialEq)]
pub struct ForLoop {
    /// The index variable: its frame offset and IR type (a byte, a word or
    /// a longword).  With [`Self::home`], only the type counts and the
    /// offset is 0 (no variable's: the saved frame pointer).
    pub index: ValueParam,
    /// Where the loop keeps the index in memory, when it does: an index of
    /// another scope (ref p. 4-89: "Domain Pascal permits the
    /// index_variable to be declared in a scope other than the scope of
    /// the routine immediately containing the for loop"; a unit variable,
    /// the enclosing routine's, a `var` parameter's target) or a local a
    /// nested routine reaches.  The target stores `from` there, steps it
    /// there after each pass, and the body reads it there as any variable
    /// (RINGLOG_$CNTL's nested 0xE721CC: `move.w #1,(-2,A2)`, `addq.w
    /// #1,(-2,A2)`, the `dbf` count in D2; codegen-patterns 7.4, "An index
    /// kept in memory").  `None`: a local held in a register as above.
    pub home: Option<Addr>,
    pub from: Expr,
    pub to: Expr,
    /// `downto`: the index decreases.
    pub down: bool,
    /// Never empty.
    pub body: Vec<Stmt>,
}

/// One arm of a [`StmtKind::Case`]: its labels (ordinal values of the
/// selector's type) and its statements.
#[derive(Clone, Debug, PartialEq)]
pub struct CaseArm {
    pub labels: Vec<i64>,
    pub body: Vec<Stmt>,
}

/// A condition that decides a branch (the test of an `if` or a loop).
/// Conditions are compiled to compares and conditional branches, never
/// materialised as a boolean value (codegen-patterns 7).
#[derive(Clone, Debug, PartialEq)]
pub enum Cond {
    /// `lhs op rhs`.  Both operands have the same width and sign; the
    /// sign decides a signed or unsigned compare.
    Compare { op: Rel, lhs: Expr, rhs: Expr },
    /// A boolean value is true (its byte is 0xFF, ref 3.5.3 p. 3-11).
    Test(Expr),
    /// `not c` (ref "Not", p. 4-126).
    Not(Box<Cond>),
    /// `a and then b`: `b` is evaluated only when `a` is true (ref "And
    /// Then", pp. 4-18..4-19).
    AndThen(Box<Cond>, Box<Cond>),
    /// `a or else b`: `b` is evaluated only when `a` is false (ref "Or
    /// Else", p. 4-134).
    OrElse(Box<Cond>, Box<Cond>),
    /// `a and b` on booleans, both operands evaluated (ref "And",
    /// pp. 4-18..4-19: "the system may evaluate both boolean_1 and boolean_2 ...
    /// there is no guarantee that the system will evaluate the two
    /// operands in the order in which they appear").  The image computes
    /// each operand's boolean value and combines them with `and.b`
    /// (codegen-patterns 7.1, "Plain `and` and `or`").
    And(Box<Cond>, Box<Cond>),
    /// `a or b` on booleans, both operands evaluated (ref "Or", pp.
    /// 4-134..4-135), combined with `or.b`.
    Or(Box<Cond>, Box<Cond>),
    /// `odd(x)` (ref "Odd", p. 4-128): integer `x` is odd, its bit 0 set.
    Odd(Expr),
    /// `lhs = rhs` or `lhs <> rhs` (`op` is [`Rel::Eq`] or [`Rel::Ne`])
    /// of two records or arrays of `size` bytes, compared in memory (ref
    /// Table 4-1, p. 4-2: `=` and `<>` apply to "All types";
    /// codegen-patterns 7.1, "Records").  An ordering `op` (`<`, `>`,
    /// ...; only two arrays of `char`) compares byte by byte as unsigned
    /// numbers, the first difference deciding (bead domain-pascal-6t2v).
    Block {
        op: Rel,
        lhs: Addr,
        rhs: Addr,
        size: u32,
    },
    /// The set of `size` bytes (more than 4: not register-sized) in
    /// memory at `set` is empty, `s = []` (ref "Set Operations", p. 4-176;
    /// codegen-patterns 5.1: `tst.l (An)+` per longword, MSG_$OPENI
    /// 0xE5920A, MSG_$CLOSEI 0xE59490).
    SetEmpty { set: Addr, size: u32 },
}

/// A relational operator (ref Table 4-1, p. 4-3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rel {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl Rel {
    /// The relation that holds exactly when `self` does not.
    pub fn negate(self) -> Rel {
        match self {
            Rel::Eq => Rel::Ne,
            Rel::Ne => Rel::Eq,
            Rel::Lt => Rel::Ge,
            Rel::Ge => Rel::Lt,
            Rel::Le => Rel::Gt,
            Rel::Gt => Rel::Le,
        }
    }
}

/// A call: the callee, the arguments in parameter order (argument 1
/// first), and the alignment pad the caller pushes before them
/// (`dpc_sema::Routine::arg_pad`; codegen-patterns 1.4).
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    pub callee: Callee,
    pub args: Vec<Arg>,
    pub pad: u32,
    /// The static link the caller passes, for a callee whose link is
    /// [`StaticLink::Passed`]; `None` for any other callee.
    pub link: Option<LinkArg>,
    /// How the call passes reals and returns its result, on a target with
    /// a native convention for them ([`CallAbi`]); `None` on the m68k and
    /// for a call that passes no real in a register and no hidden result
    /// apart.
    pub abi: Option<CallAbi>,
    /// The callee is an `options(nosave)` routine (ref 5.5.8, p. 5-19;
    /// [`Module::nosave_callees`]), also where the call reaches it through
    /// a cell ([`Callee::Pointer`], a position-independent unit), which
    /// hides its symbol.
    pub nosave: bool,
}

/// The static link passed to a nested routine ([`StaticLink::Passed`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkArg {
    /// The caller's own frame: the callee is nested in the caller
    /// (PMAP_$FLUSH 0xE13928 `movea.l A6,A1; bsr.w 0xE1359C`).
    OwnFrame,
    /// The caller's own static link: the callee is nested in the same
    /// routine as the caller (a sibling: 0xE13718 `movea.l A4,A1; bsr.w
    /// 0xE1359C` in 0xE1360C, A4 from `(A6)`), or is the caller itself
    /// (0xE397D0, recursive).
    OwnLink,
    /// The frame of the routine `n` (2 or more) levels out from the
    /// caller, in which the callee is nested: the caller's own link, then
    /// each enclosing routine's link slot `(-4,An)` (the callee is a
    /// sibling of one of the caller's enclosing routines: SAU7
    /// FIM_FP's sp_tiny_result 0x3C46DDCC, nested in rex_sp_diadic, calls
    /// rex_sp_diadic's sibling underflow_result 0x3C46D99A with `movea.l
    /// (A6),A0; movea.l (-4,A0),A2` at entry, then `movea.l A2,A1; bsr.w`;
    /// ../source finding 1034).
    Outer(u32),
}

impl Call {
    /// Bytes the caller pops after the call: the arguments and the pad.
    pub fn bytes(&self) -> u32 {
        self.args.iter().map(Arg::slot).sum::<u32>() + self.pad
    }

    /// The routine pointer value of a call through a pointer
    /// ([`Callee::Pointer`]); evaluated after the arguments.
    pub fn pointer(&self) -> Option<&Expr> {
        match &self.callee {
            Callee::Pointer(x) => Some(x),
            _ => None,
        }
    }

    /// [`Call::pointer`], mutable.
    pub fn pointer_mut(&mut self) -> Option<&mut Expr> {
        match &mut self.callee {
            Callee::Pointer(x) => Some(x),
            _ => None,
        }
    }
}

/// Where a call goes.
#[derive(Clone, Debug, PartialEq)]
pub enum Callee {
    /// A routine with a body in this unit, in the same code section,
    /// named by its symbol: a PC-relative call (m68k `bsr`,
    /// codegen-patterns 1.6).
    Local(String),
    /// A routine of another unit, reached through its symbol (m68k `jsr
    /// abs.l`).
    External(String),
    /// A routine with a body in this unit but in another code section,
    /// named by its symbol (local for an `internal` routine): an absolute
    /// call (m68k `jsr abs.l`), as for another unit's routine.  In the
    /// image no `bsr` crosses a map segment; every call between two code
    /// sections of one module is `jsr abs.l` (codegen-patterns 1.6, 11:
    /// PROC1_$INIT 0xE2F9EC in OS_INIT_PROC to the module-local 0xE14B12
    /// in WIRED_PROC).
    Section(String),
    /// Through a routine pointer: the pointer value (a 4-byte load), read
    /// after the arguments are pushed (m68k `movea.l <ea>,An; jsr (An)`,
    /// codegen-patterns 1.6: KBD_$RCV 0xE1CE5C, RING_INTERRUPT 0xE0AB1C).
    /// The callee is a top-level routine (ref 3.13.3, p. 3-50), which
    /// sets up its own data base: the call is not a use of the caller's
    /// (codegen-patterns 4).
    Pointer(Box<Expr>),
    /// The Pascal run time's software floating point interpreter (syslib's
    /// fpp.asm, SR10.2): `jsr` to `entry` (`FPP_$`), then `words`, the
    /// operation words and inline constants it reads after the call; it
    /// pops its operands itself (the arguments, in use order, so pushed
    /// last-used first), so the caller pops nothing.  A `ret` operation
    /// leaves an integer or a comparison's sign in D0.  It writes D0-D5,
    /// A0 and A1 (../source evidence/lib/syslib/fpp.codegen.md, "The
    /// interpreter").  Bead domain-pascal-338r, domain-c's gap 7.
    /// `cell`: in a position-independent unit (`--pic`), the offset from
    /// A5 of the cell holding the entry's address, called through
    /// (`movea.l (cell,A5),A0; jsr (A0)`, the words after it: ../source,
    /// /com/prf's prf_dia update_screen 0xA87A through fpp_$eslv's cell
    /// A5-1224).
    Fpp { entry: String, words: Vec<u8>, cell: Option<i32> },
}

/// One argument as the caller pushes it.  `slot` is the bytes it
/// occupies in the push (`dpc_sema::conv::ParamConv::slot_size`: on m68k
/// a byte value takes a 2-byte slot, an address 4).
#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    /// The value itself (ref 5.2 Table 5-1: `val_param` / `internal`
    /// value and `in` parameters of 4 bytes or less).
    Value { value: Expr, slot: u32 },
    /// The address of the object at `addr` (the default convention, and
    /// the `var`-like modes).
    ///
    /// `writable`: the parameter is `var`, `out` or `in out`, so the callee
    /// may change the object behind the caller's back (ref 5.3.1, p. 5-6:
    /// "whatever happens to y in addc happens also to x"; 5.3.2, p. 5-7).
    /// False for a value or `in` parameter passed by address: the callee
    /// copies a value parameter (ref 5.2, p. 5-4, "by making a local copy
    /// of the argument") and may not assign an `in` one (5.3.2, p. 5-7,
    /// "Assignment to IN argument").  The selector never holds an object
    /// passed this way in a register across the call (bead
    /// domain-pascal-pe9; codegen-patterns 12.2).
    Address {
        addr: Addr,
        slot: u32,
        writable: bool,
        /// Set by a backend that holds the object in registers around the
        /// call ([`HeldArg`]).
        held: HeldArg,
    },
    /// The address of a frame temporary holding `value`: an expression
    /// (not a variable, not a constant) passed by address to a value or
    /// `in` parameter (ref 5.2 Table 5-1, default convention).  The value
    /// is stored at `Addr::Frame(offset)` right before the argument is
    /// pushed, then that address is pushed (codegen-patterns 1.5:
    /// TONE_$ENABLE 0xE1ACFC `lea (0x1268,A5),A0; move.l A0,(-8,A6);
    /// pea (-8,A6)`).  The temporary lies below the routine's other frame
    /// objects (`lower.rs`, `assign_temps`).  `low`: the address passed is
    /// this many bytes into the temporary, the low-order part of a longword
    /// for a smaller parameter (/lib/gprlib gpr_$$rgb_support 0x1CDB8
    /// `move.l D2,(-80,A6); pea (-78,A6)`); 0 otherwise.
    Temp { value: Expr, offset: i32, slot: u32, low: i32 },
    /// The result of `call`, a call of a function whose record result goes
    /// through a hidden address (`dpc_sema::conv::ResultReg::Hidden`),
    /// passed by address to a value or `in` parameter: `call` is made
    /// where the argument is pushed, after the arguments to its right, and
    /// popped; then its result temporary's address (`call`'s first
    /// argument, an [`Arg::Address`] of a frame temporary) is pushed
    /// (codegen-patterns 3, "Record results over 4 bytes": TIME_$SET_ITIMER
    /// 0xE58E9E..0xE58ECA `subq.l #2,SP; pea (A4); pea (A2); pea (A3);
    /// move.l D3,-(SP); pea (-0x8,A6); bsr.w 0xE58C3A; addq.w #8,SP; pea
    /// (-0x8,A6); ...`; dir_$old_create_obj 0xE54698..0xE546B0).
    ///
    /// `value`: the temporary is passed by value instead, as a value of
    /// this type loaded from it: a real computed for a value parameter
    /// (/etc/nodestat 0xBD12..0xBD38 `pea (-20,A6)`, the operands, `jsr
    /// fpp_$; <words>; move.l (-20,A6),-(SP)`; bead domain-pascal-8f8vq).
    Call {
        call: Box<Call>,
        slot: u32,
        value: Option<Scalar>,
    },
}

impl Arg {
    /// Bytes the argument occupies in the caller's push.
    pub fn slot(&self) -> u32 {
        match self {
            Arg::Value { slot, .. }
            | Arg::Address { slot, .. }
            | Arg::Temp { slot, .. }
            | Arg::Call { slot, .. } => *slot,
        }
    }
}

/// A constant passed by address: the bytes of its cell in the code
/// section's constant pool (big-endian, an even count: a byte constant
/// takes the high byte of a word, `ff00` for `true`), and the identity of
/// its type.  Two uses share one cell when both agree (codegen-patterns
/// 1.5, "Constant by address": the pool is the target's, laid out after
/// the routine that first uses a cell; `tools/pcsurvey.py`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PoolConst {
    pub bytes: Vec<u8>,
    /// The type the cell holds (`dpc_sema::TypeId` index): cells of equal
    /// bytes but different types are not shared (codegen-patterns 1.5,
    /// Uncertain: SMD has two `0001` cells, 0xE6D92A and 0xE6DFF8, both
    /// used by later routines).
    pub key: u32,
    /// An address cell: the cell holds this symbol's address plus the
    /// offset, 4 bytes the linker fills (`bytes` is then four zeros),
    /// rather than `bytes` (codegen-patterns 1.5, "Address of a symbol
    /// by address": SAU5 VME_$INT 0xE0ABBE `pea (0x80,PC)`, the cell
    /// 0xE0AC40 holding PBU_CTL's address; bead domain-pascal-68tc).
    pub symbol: Option<(String, i32)>,
    /// A string's own cell whose text ends in a NUL (`'text'(0)`): the
    /// text's length, the NUL included, which a cell padded to an even
    /// size with a 0 cannot tell (the selector's `string_store`).  `None`
    /// for every other cell.
    pub text: Option<u32>,
}

impl PoolConst {
    /// The cell holding the address of `name` + `offset`
    /// ([`PoolConst::symbol`]).  Such cells are keyed by the symbol and
    /// offset alone.
    pub fn address(name: String, offset: i32) -> PoolConst {
        PoolConst {
            bytes: vec![0; 4],
            key: u32::MAX,
            symbol: Some((name, offset)),
            text: None,
        }
    }
}

/// A value.
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    /// A constant of the given type.  `value` is the number the bits
    /// stand for under `ty` (a boolean is -1 for true, its 0xFF byte, and
    /// 0 for false: ref 3.5.3, p. 3-11).
    Const { value: i64, ty: Scalar },
    /// The scalar object at `addr`, read as `ty`.
    Load { addr: Addr, ty: Scalar },
    /// A bit field of a packed record (ref 3.10.7): the bits `field`
    /// names of the byte, word or longword at `addr`, as a value of type
    /// `ty` (zero-extended; a boolean field of one bit is read as a
    /// boolean, 0xFF or 0).
    Bits {
        addr: Addr,
        field: BitField,
        ty: Scalar,
    },
    /// Element `index` of a packed array of booleans at `array` (ref
    /// 3.11.4.2 Table 3-5 p. 3-47, "Boolean 1 bit; bit aligned"; 3.15.5
    /// p. 3-62: "The order of elements within words is from most
    /// significant bit to least significant bit"): bit `7 - (index - lo)
    /// mod 8` (0 = least significant) of the byte `(index - lo) div 8`
    /// bytes from `array`, as a boolean.  `index` is a word, `lo` the
    /// array's lower bound, `bytes` the array's size.  Image:
    /// PCHIST_$COUNT 0xE1A156..0xE1A16C (codegen-patterns 5.2, "Packed
    /// arrays of booleans").
    BitElem {
        array: Addr,
        bytes: u32,
        index: Box<Expr>,
        lo: i64,
    },
    /// Membership of element `elem` in the set value `set` (ref "In",
    /// p. 4-102; layout ref 3.9.3): true when bit `elem` of `set`, read as
    /// one big-endian integer, is 1.  `set` is a register-sized set value
    /// of `set_width`.  The result is a boolean.
    ///
    /// `guard`: the element's type has values outside the set's bits, for
    /// which the result is false (ref 3.9.3, p. 3-16); without it every
    /// value of the element is one of the bits.
    SetMember {
        elem: Box<Expr>,
        set: Box<Expr>,
        set_width: Width,
        guard: bool,
    },
    /// Membership of element `elem` (a word) in the set of `bytes` bytes
    /// (more than 4: not register-sized) in memory at `set` (ref "In",
    /// p. 4-102; layout ref 3.9.3, Figure 3-6): member k is bit k mod 8
    /// of the byte at `(bytes*8 - 1 - k) div 8`.  Lowering builds it only
    /// when every value of the element's type is a member of the set's
    /// range, so no range check is needed (codegen-patterns 5.1).  The
    /// result is a boolean.
    ///
    /// `small`: every value of the element's type lies in 0..32767.
    /// `covers`: the set's bits reach every value of the element's type, and
    /// the compiler tests such a set with no range check (Rev 8.89); always
    /// true of a set variable the compiler does not check (before Rev 8.89).
    SetMemberAt {
        elem: Box<Expr>,
        set: Addr,
        bytes: u32,
        small: bool,
        covers: bool,
    },
    /// A set operator on register-sized sets (one word or one longword,
    /// ref 3.9.3) of type `ty` (unsigned, the set's width): union `+`,
    /// intersection `*`, difference `-` (ref "Set Operations",
    /// pp. 4-174..4-175).  Member k is bit k of the value.  Both operands
    /// have type `ty`; a constant operand is the set's bit mask.
    SetOp {
        op: SetOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
        ty: Scalar,
    },
    /// The register-sized set `[elem]` of one run-time member (ref "Set
    /// Operations", p. 4-173, `paint7 := [c]`), of type `ty`: bit `elem`
    /// set, the others clear.  `elem` is a word.  With `built`, a frame
    /// temporary the set is built in: a member beyond the set's bits gives
    /// the empty set there (Rev 8.89; `lower`'s `set_built`).
    SetOf {
        elem: Box<Expr>,
        ty: Scalar,
        built: Option<Box<Addr>>,
    },
    /// The address of the object at `addr`, as a pointer value (`addr(x)`,
    /// ref p. 4-13).
    AddrOf(Addr),
    /// `lhs op rhs` on integers of type `ty` (ref 4.3.1, p. 4-5, and the
    /// bit operators, pp. 4-33, 4-109, 4-171, 4-29, 4-221).  For the
    /// arithmetic and bit operators both operands have type `ty` (lowering
    /// inserts [`Expr::Convert`] where the source mixed widths); for the
    /// shifts `lhs` has type `ty` and `rhs` is the count, of any integer
    /// type.
    Binary {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
        ty: Scalar,
    },
    /// `op operand`, the operand of type `ty`.
    Unary {
        op: UnOp,
        operand: Box<Expr>,
        ty: Scalar,
    },
    /// `value` converted to `ty`: widened (sign- or zero-extended by
    /// `value`'s sign, ref 4.3.1 p. 4-5) or narrowed to its low bytes.
    ///
    /// `in_place` (bead domain-pascal-dkik): `value` is a load of a
    /// non-volatile object wider than `ty`, narrowed by an assignment
    /// whose source the original reads at its low-order bytes in memory,
    /// whatever its address (an element at a run-time index, a longword
    /// into a byte; codegen-patterns 8, "Narrowing in an assignment").
    /// The target picks those bytes' address.  `false`: the target's own
    /// rule for a narrowing (`chr` and the other conversions).
    Convert {
        value: Box<Expr>,
        ty: Scalar,
        in_place: bool,
    },
    /// The result of a function call (ref 5.2; the result register,
    /// codegen-patterns 3), of type `ty`.  `reg` is the callee's result
    /// register class: [`ResultClass::Address`] for a pointer result in
    /// A0 (ref 5.5.10, p. 5-20), which the caller reads there
    /// (codegen-patterns 3, "Callers of pointer functions").
    Call {
        call: Call,
        ty: Scalar,
        reg: ResultClass,
    },
    /// A condition as a boolean value (0xFF true, 0 false; ref 3.5.3).
    Test(Box<Cond>),
    /// `set_sr(newsr)` (ref Appendix E, p. E-5): the processor status
    /// word before `newsr` (a word) is installed; a signed word.
    SetSr(Box<Expr>),
}

/// A binary integer operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    /// `div`: truncating division (ref "Div", p. 4-66).
    Div,
    /// `mod` (ref "Mod", pp. 4-115..4-116): without -iso the remainder has
    /// the dividend's sign (`-10 mod 3` is -1), as MC68000 `divs` gives.
    Mod,
    /// `&` (ref "Bit operators", p. 4-33).
    And,
    /// `!` (p. 4-33).
    Or,
    /// `xor(a, b)` (p. 4-221).
    Xor,
    /// `lshft(x, n)` (p. 4-109): zeros shifted in on the right.
    Shl,
    /// `rshft(x, n)` (p. 4-171): zeros shifted in on the left.
    Shr,
    /// `arshft(x, n)` (p. 4-29): the sign bit kept.
    Ashr,
    /// `min(a, b)` ("Min", p. 4-113): the smaller of the two, compared
    /// with `ty`'s sign; `a` is the operand formed in the result's
    /// register, `b` the one compared with it and moved over it
    /// (codegen-patterns 10.1).  Not commutative for the code.
    Min,
    /// `max(a, b)` ("Max", p. 4-111): the larger of the two; as
    /// [`BinOp::Min`].
    Max,
}

impl BinOp {
    /// Whether `a op b` = `b op a`.
    pub fn commutative(self) -> bool {
        matches!(
            self,
            BinOp::Add | BinOp::Mul | BinOp::And | BinOp::Or | BinOp::Xor
        )
    }
}

/// A set operator ([`Expr::SetOp`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetOp {
    /// `+`, union.
    Union,
    /// `*`, intersection.
    Inter,
    /// `-`, set exclusion: the members of the left operand that are not
    /// in the right one.
    Diff,
}

/// A unary integer operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    /// `-x`.
    Neg,
    /// `~x` (ref p. 4-33): the bits complemented.
    Not,
    /// `abs(x)` ("Abs", p. 4-12): `x` when its sign bit is clear, `-x`
    /// otherwise, at the operand's width (the most negative value gives
    /// itself, read as `ty`, which is unsigned: codegen-patterns 8,
    /// "abs").  The operand is a signed integer of `ty`'s width.  Not
    /// arithmetic modulo 2^bits: lowering's `narrow` takes it to a
    /// narrower width only where `convert` widened it from one.
    Abs,
    /// `sqr(x)` ("Sqr", p. 4-184: "calculates n * n"): `x * x` with `x`
    /// evaluated once, at `ty`'s width (an integer operand; reals are
    /// lowered apart).
    Sqr,
}

impl Expr {
    /// The IR type of the value.
    pub fn ty(&self) -> Scalar {
        match self {
            Expr::Const { ty, .. }
            | Expr::Load { ty, .. }
            | Expr::Bits { ty, .. }
            | Expr::Binary { ty, .. }
            | Expr::Unary { ty, .. }
            | Expr::Convert { ty, .. }
            | Expr::Call { ty, .. }
            | Expr::SetOp { ty, .. }
            | Expr::SetOf { ty, .. } => *ty,
            Expr::SetMember { .. }
            | Expr::SetMemberAt { .. }
            | Expr::BitElem { .. }
            | Expr::Test(_) => Scalar::BOOLEAN,
            Expr::SetSr(_) => Scalar::signed(Width::Word),
            Expr::AddrOf(_) => pointer_type(),
        }
    }
}

thread_local! {
    static POINTER_TYPE: std::cell::Cell<Scalar> = const { std::cell::Cell::new(Scalar::POINTER) };
}

/// The type of a pointer value on the target being compiled for: the type
/// of an [`Expr::AddrOf`].  [`Scalar::POINTER`] (4 bytes, m68k) unless
/// lowering set another for this thread ([`set_pointer_type`]; aarch64's
/// pointers are 8 bytes, docs/aarch64.md).
pub fn pointer_type() -> Scalar {
    POINTER_TYPE.with(|c| c.get())
}

/// Set [`pointer_type`] for this thread (`lower` does, from the program's
/// target).
pub fn set_pointer_type(t: Scalar) {
    POINTER_TYPE.with(|c| c.set(t));
}

thread_local! {
    static WIDE_REALS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether a double's bits travel in one 8-byte register, as a
/// [`Width::Quad`] (aarch64: `dpc_sema::Program::fp_args`), rather than
/// staying in memory (the m68k).
pub fn wide_reals() -> bool {
    WIDE_REALS.with(|c| c.get())
}

/// Set [`wide_reals`] for this thread (`lower` does, from the program's
/// target).
pub fn set_wide_reals(wide: bool) {
    WIDE_REALS.with(|c| c.set(wide));
}

/// An address.
#[derive(Clone, Debug, PartialEq)]
pub enum Addr {
    /// Frame pointer + offset.
    Frame(i32),
    /// The enclosing routine's frame + offset, for a routine nested one
    /// level in it (ref 2.4): a variable or parameter of the enclosing
    /// routine, reached through the static link (m68k: `(d,An)` with An
    /// the link, codegen-patterns 6: 0xE135AA `btst #0,(0x15,A2)`).
    Enclosing(i32),
    /// An absolute symbol + offset (another unit's object).
    Symbol { name: String, offset: i32 },
    /// A constant's cell in the code section (codegen-patterns 1.5: m68k
    /// `pea (d,PC)`, TERM_$SEND_KBD_STRING 0xE1AB0C).  Only ever passed by
    /// address.
    Const(PoolConst),
    /// The unit's own static data area ([`Module::data`]) + offset.
    Static(i32),
    /// The unit's static data area of data section `section`, another
    /// than the routine's ([`Function::data_section`]), + offset: the
    /// module's block of another data section, which the routine does
    /// not reach through its data base (codegen-patterns 11, "Data per
    /// section": PROC1_$INIT 0xE2F95C in OS_INIT_PROC, `movea.l
    /// #0xE254E8,A0`, PROC1_'s WIRED_DATA block, then `(0xc40,A0)`).
    OtherStatic { section: String, offset: i32 },
    /// The pointer value `base` + offset.
    Indirect { base: Box<Expr>, offset: i32 },
    /// An array element: the address `base` + `index` × `scale` +
    /// `offset`.  `offset` holds the lower bound folded in (`-lo ×
    /// scale`, codegen-patterns 5.2: `(-2,A0,Dn.w)` for a 1-based array of
    /// words, AUDIT_$IS_PROCESS_AUDITED 0xE70DA8) and the offsets of
    /// fields selected after the indexing; `base`'s own offset is the
    /// array's.  `index` is an integer or ordinal value of 2 or 4 bytes.
    Index {
        base: Box<Addr>,
        index: Box<Expr>,
        scale: u32,
        offset: i32,
    },
    /// A reference to a volatile object (ref 3.15.1-3.15.3: an object of
    /// a `volatile`, `atomic` or `device` type, or a field or element of
    /// one): the object at `addr`, referenced exactly as written.  The
    /// target must not reuse a value read from it earlier, keep it in a
    /// register, forward a stored value, or move references to volatile
    /// objects past each other; for [`Access::device`] it must not merge
    /// references nor use instructions that read the object only to write
    /// it.  Lowering wraps the address of a load, a store or a bit field
    /// in it, outermost; an address that is only taken (`addr(x)`, an
    /// argument passed by address) is not wrapped.
    Volatile { addr: Box<Addr>, access: Access },
}

/// How a volatile object ([`Addr::Volatile`]) is referenced.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Access {
    /// `device` (ref 3.15.3, p. 3-57): also no merged references and no
    /// "gratuitous read-modify-write references".
    pub device: bool,
    /// `atomic` (ref 3.15.2, p. 3-56; Table 3-6 p. 3-55: "perform updates
    /// with single instruction when possible").
    pub atomic: bool,
}

impl Addr {
    /// The address without its [`Addr::Volatile`] wrapper, and the
    /// wrapper's access if there is one.
    pub fn unwrap_volatile(&self) -> (&Addr, Option<Access>) {
        match self {
            Addr::Volatile { addr, access } => (addr, Some(*access)),
            a => (a, None),
        }
    }

    /// This address plus `delta` bytes.
    pub fn offset_by(self, delta: i32) -> Addr {
        match self {
            Addr::Frame(o) => Addr::Frame(o + delta),
            Addr::Enclosing(o) => Addr::Enclosing(o + delta),
            Addr::Static(o) => Addr::Static(o + delta),
            Addr::OtherStatic { section, offset } => Addr::OtherStatic {
                section,
                offset: offset + delta,
            },
            Addr::Symbol { name, offset } => Addr::Symbol {
                name,
                offset: offset + delta,
            },
            Addr::Const(c) => {
                assert_eq!(delta, 0, "a constant's cell is addressed as a whole");
                Addr::Const(c)
            }
            Addr::Indirect { base, offset } => Addr::Indirect {
                base,
                offset: offset + delta,
            },
            Addr::Index {
                base,
                index,
                scale,
                offset,
            } => Addr::Index {
                base,
                index,
                scale,
                offset: offset + delta,
            },
            Addr::Volatile { addr, access } => Addr::Volatile {
                addr: Box::new(addr.offset_by(delta)),
                access,
            },
        }
    }
}

/// Whether `st` is a non-local `goto`: the call of the run time's
/// `PAS_$NLG2` with a label of an enclosing routine, which does not return.
pub fn is_nonlocal_goto(st: &Stmt) -> bool {
    matches!(&st.kind, StmtKind::Call(c) if is_nonlocal_goto_call(c))
}

/// [`is_nonlocal_goto`] of the call.
pub fn is_nonlocal_goto_call(c: &Call) -> bool {
    c.args.iter().any(|a| {
        matches!(a, Arg::Address { addr: Addr::Symbol { name, .. }, .. } if name.starts_with(".Lnlg."))
    })
}

/// Where in `f`'s body the code starts that can run after a label a nested
/// routine jumps to ([`Function::nonlocal_labels`]), with no register but
/// the frame pointer holding what it did: the first such label, or an
/// earlier one a `goto` after it goes back to.  0 where a label lies inside
/// a statement; `None` without such labels.
pub fn after_nonlocal_label(f: &Function) -> Option<usize> {
    if f.nonlocal_labels.is_empty() {
        return None;
    }
    let place = |l: u32| f.body.iter().position(|s| matches!(s.kind, StmtKind::Label(m) if m == l));
    let mut from = f.nonlocal_labels.iter().map(|&l| place(l).unwrap_or(0)).min()?;
    loop {
        let mut back = from;
        visit_stmts(&f.body[from..], &mut |s| {
            if let StmtKind::Goto(l) = s.kind {
                // Within a statement of the part itself: no matter.
                let inside = |s: &Stmt| {
                    let mut found = false;
                    visit_stmts(std::slice::from_ref(s), &mut |x| {
                        found |= matches!(x.kind, StmtKind::Label(m) if m == l);
                    });
                    found
                };
                back = back.min(f.body.iter().position(inside).unwrap_or(0));
            }
        });
        if back == from {
            return Some(from);
        }
        from = back;
    }
}

/// Visit every frame offset (`Addr::Frame`) of `body`, nested statements
/// included, mutably: [`stmt_exprs`]'s walk, for rewriting pseudo offsets
/// once temporaries are placed (`lower.rs` `assign_temps`).
pub fn frame_offsets_mut(body: &mut [Stmt], f: &mut dyn FnMut(&mut i32)) {
    parts_mut(body, &mut |p| {
        if let Part::Offset(o) = p {
            f(o)
        }
    });
}

/// Visit every expression of `body` mutably, nested statements included,
/// an expression before its operands.
pub fn exprs_mut(body: &mut [Stmt], f: &mut dyn FnMut(&mut Expr)) {
    parts_mut(body, &mut |p| {
        if let Part::Expr(e) = p {
            f(e)
        }
    });
}

/// Visit every object of the enclosing routine's frame
/// ([`Addr::Enclosing`]) `body` names, nested statements included.
pub(crate) fn enclosing_mut(body: &mut [Stmt], f: &mut dyn FnMut(&mut Addr)) {
    parts_mut(body, &mut |p| {
        if let Part::Enclosing(a) = p {
            f(a)
        }
    });
}

/// What [`parts_mut`] visits.
enum Part<'a> {
    Offset(&'a mut i32),
    Expr(&'a mut Expr),
    /// An [`Addr::Enclosing`].
    Enclosing(&'a mut Addr),
}

fn parts_mut(body: &mut [Stmt], f: &mut dyn FnMut(Part)) {
    fn addr(a: &mut Addr, f: &mut dyn FnMut(Part)) {
        match a {
            Addr::Frame(o) => f(Part::Offset(o)),
            Addr::Indirect { base, .. } => expr(base, f),
            Addr::Index { base, index, .. } => {
                addr(base, f);
                expr(index, f);
            }
            Addr::Volatile { addr: a, .. } => addr(a, f),
            Addr::Enclosing(_) => f(Part::Enclosing(a)),
            Addr::Symbol { .. }
            | Addr::Const(_)
            | Addr::Static(_)
            | Addr::OtherStatic { .. } => {}
        }
    }
    fn call(c: &mut Call, f: &mut dyn FnMut(Part)) {
        for a in &mut c.args {
            match a {
                Arg::Value { value, .. } | Arg::Temp { value, .. } => expr(value, f),
                Arg::Address { addr: a, .. } => addr(a, f),
                Arg::Call { call: c, .. } => call(c, f),
            }
        }
        if let Callee::Pointer(e) = &mut c.callee {
            expr(e, f);
        }
    }
    fn cond(c: &mut Cond, f: &mut dyn FnMut(Part)) {
        match c {
            Cond::Compare { lhs, rhs, .. } => {
                expr(lhs, f);
                expr(rhs, f);
            }
            Cond::Test(e) | Cond::Odd(e) => expr(e, f),
            Cond::Not(c) => cond(c, f),
            Cond::AndThen(a, b) | Cond::OrElse(a, b) | Cond::And(a, b) | Cond::Or(a, b) => {
                cond(a, f);
                cond(b, f);
            }
            Cond::Block { lhs, rhs, .. } => {
                addr(lhs, f);
                addr(rhs, f);
            }
            Cond::SetEmpty { set, .. } => addr(set, f),
        }
    }
    fn expr(e: &mut Expr, f: &mut dyn FnMut(Part)) {
        f(Part::Expr(e));
        match e {
            Expr::Const { .. } => {}
            Expr::Load { addr: a, .. } | Expr::Bits { addr: a, .. } | Expr::AddrOf(a) => addr(a, f),
            Expr::BitElem { array, index, .. } => {
                addr(array, f);
                expr(index, f);
            }
            Expr::SetMember { elem, set, .. } => {
                expr(elem, f);
                expr(set, f);
            }
            Expr::SetMemberAt { elem, set, .. } => {
                expr(elem, f);
                addr(set, f);
            }
            Expr::SetOp { lhs, rhs, .. } | Expr::Binary { lhs, rhs, .. } => {
                expr(lhs, f);
                expr(rhs, f);
            }
            Expr::SetOf { elem: x, .. }
            | Expr::Unary { operand: x, .. }
            | Expr::Convert { value: x, .. }
            | Expr::SetSr(x) => expr(x, f),
            Expr::Call { call: c, .. } => call(c, f),
            Expr::Test(c) => cond(c, f),
        }
    }
    for s in body {
        match &mut s.kind {
            StmtKind::SetResult(e) | StmtKind::Discard(e) => expr(e, f),
            StmtKind::Store { addr: a, value } | StmtKind::StoreBits { addr: a, value, .. } => {
                addr(a, f);
                expr(value, f);
            }
            StmtKind::StoreBitElem { array, index, .. } => {
                addr(array, f);
                expr(index, f);
            }
            StmtKind::StoreSetMember { set, elem, .. } => {
                addr(set, f);
                expr(elem, f);
            }
            StmtKind::StoreSetRange { set, lo, hi, .. } => {
                addr(set, f);
                expr(lo, f);
                expr(hi, f);
            }
            StmtKind::StoreSetConst { set, .. } => addr(set, f),
            StmtKind::Copy { dst, src, .. } | StmtKind::VaryingCopy { dst, src, .. } => {
                addr(dst, f);
                addr(src, f);
            }
            StmtKind::Call(c) => call(c, f),
            StmtKind::Fill { start, value, .. } => {
                addr(start, f);
                expr(value, f);
            }
            StmtKind::If { cond: c, then_, else_ } => {
                cond(c, f);
                parts_mut(then_, f);
                parts_mut(else_, f);
            }
            StmtKind::While { cond: c, body, .. } => {
                cond(c, f);
                parts_mut(body, f);
            }
            StmtKind::Repeat { until, body, .. } => {
                if let Some(c) = until {
                    cond(c, f);
                }
                parts_mut(body, f);
            }
            StmtKind::For(l) => {
                if let Some(h) = &mut l.home {
                    addr(h, f);
                }
                expr(&mut l.from, f);
                expr(&mut l.to, f);
                parts_mut(&mut l.body, f);
            }
            StmtKind::Case { selector, arms, otherwise, .. } => {
                expr(selector, f);
                for a in arms {
                    parts_mut(&mut a.body, f);
                }
                if let Some(o) = otherwise {
                    parts_mut(o, f);
                }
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
}
