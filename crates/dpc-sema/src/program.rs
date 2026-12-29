//! The annotated program handed to IR lowering.
//!
//! Everything a later phase needs is resolved here: names are replaced by
//! [`VarId`]s / [`RoutineId`]s, every expression has a [`TypeId`], every
//! type has its layout ([`crate::types`]), every routine its parameter
//! conventions and frame, every variable its storage.  The tree is still
//! source-shaped (statements and expressions as written); lowering to the
//! explicit IR (CLAUDE.md 4.3) is the next phase's job.
//!
//! Target-neutral (CLAUDE.md 4.5): no register names.  Numbers that come
//! from the ABI (pointer size, argument slots, the first argument's frame
//! offset) were asked of [`dpc_target::Target`].
//!
//! Frame offsets are relative to the routine's frame pointer after its
//! prologue: arguments at positive offsets, locals at negative ones.

use dpc_syntax::ast::{BinOp, ForDir, ParamMode, RoutineKind, UnOp};
use dpc_syntax::{Diagnostic, Span};

use crate::consts::ConstValue;
use crate::conv::{ParamConv, Passing, ResultReg, RoutineOptions};
use crate::types::{BitPos, TypeId, TypeTable};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VarId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RoutineId(pub u32);

/// A checked compilation unit.
#[derive(Debug, Default)]
pub struct Program {
    /// Unit name, folded (`module proc1_tst;` -> `proc1_tst`).
    pub name: String,
    /// True for `program`, false for `module` (ref 7.1).
    pub is_program: bool,
    /// Default code / data sections of the unit: the module heading's
    /// names, else `.text` / `.data` (ref 5.7.1 p. 5-24, 7.1.1 p. 7-2).
    /// Names written as identifiers are folded to lower case.
    pub code_section: String,
    pub data_section: String,
    pub types: TypeTable,
    pub vars: Vec<Var>,
    pub routines: Vec<Routine>,
    /// Top-level routines in source order of their bodies, which is the
    /// emission order: a routine declared `forward` or `extern` and
    /// defined later in the unit is placed at its body (codegen-patterns
    /// 6, "Order").  A routine with no body here is at its declaration.
    /// Nested ones hang off [`Routine::nested`].
    pub top_routines: Vec<RoutineId>,
    /// Unit-level variables in source order.
    pub unit_vars: Vec<VarId>,
    /// Bytes allocated in each data section by this unit, in order of
    /// first use: (section, size).
    pub data_sections: Vec<(String, u32)>,
    /// `--size-class-layout`: per data section with large statics (more
    /// than 8192 bytes, `Checker::place_static_classes`), the offset of
    /// the first of them.  They take the end of the section's block, from
    /// that offset on, and the code addresses them absolutely, wherever
    /// they lie (Reported by ../source: SR10.2 /com/pst's proc_lists at
    /// +0x3618, `movea.l #0x13AB8`; codegen-patterns 2, "Size-class
    /// layout").  Rev 8.89 without the option: the offset of the first
    /// static that ends past 32K (`Checker::mark_statics_past_32k`).
    /// Empty otherwise.
    pub large_statics: Vec<(String, u32)>,
    /// The routine of the main program's action part (`program` only), the
    /// last of [`Self::top_routines`].
    pub main: Option<RoutineId>,
    /// Warnings (errors make [`crate::analyze`] fail instead).
    pub warnings: Vec<Diagnostic>,
    /// The target reads and writes words and longwords at odd addresses
    /// ([`dpc_target::Target::unaligned_access`]): a reference to a
    /// byte-aligned object of more than one byte at an address not known
    /// to be even needs no refusal (`dpc-ir` `check_even`).
    pub unaligned_access: bool,
    /// `for` loops count by their bounds' values
    /// ([`dpc_target::Target::exact_for_bounds`]).
    pub exact_for_bounds: bool,
    /// The target's pointer size in bytes ([`dpc_target::Target::pointer_size`]).
    pub pointer_size: u32,
    /// The target's byte order ([`dpc_target::Target::big_endian`]).
    pub big_endian: bool,
    /// [`dpc_target::Target::program_extern_cells`].
    pub extern_cells: bool,
    /// A `module` reaches other units' variables through cells below its
    /// data base too, as a program does ([`Self::extern_cells`]): the
    /// driver's `--module-extern-cells` (owner, 2026-11-26; Reported:
    /// SR10.2 /com/sigp's node_owners module, `lea 0x101E4,A5`, cells at
    /// A5-8 and A5-4).  The kernel's modules use absolute addresses, so it
    /// is off by default.
    pub module_extern_cells: bool,
    /// The driver's `--extern-cells`: the only external variables reached
    /// through cells, in a program or a module, the rest absolutely; `$`
    /// is every name with a `$`.  `None`: by [`Self::module_extern_cells`]
    /// and the kind of unit.
    pub extern_cell_names: Option<Vec<String>>,
    /// The driver's `--pic` (owner, 2026-11-27; epic of position-
    /// independent code): the unit is part of a position-independent
    /// program, as SR10.2's /com aqdev, db, ftp, login, prf, send_alarm,
    /// tcpstat and telnet (../source evidence/com/extern-survey): every
    /// external, routines included, through a cell below the data base
    /// (implies [`Self::module_extern_cells`]).
    pub pic: bool,
    /// Under [`Self::pic`]: the run-time routines the m68k selector calls
    /// (M$ARITH's), each with the statement that calls it, from a first
    /// compile; their cells go into pass B at those statements (Reported by
    /// ../source: db's asm_expression, m$mis$lll A5-152 at its first call;
    /// `dpc-ir` `lower/pic.rs`).  Empty on the first compile.
    pub pic_runtime_calls: Vec<(dpc_syntax::Span, String)>,
    /// [`dpc_target::Target::fp_arg_registers`] is not 0: the target
    /// passes and returns reals in floating point registers.
    pub fp_args: bool,
    /// With [`Program::fp_args`], a double too is a value in a register
    /// ([`dpc_target::Target::doubles_by_address`] is false).
    pub double_values: bool,
    /// Real arithmetic by the MC68881's instructions (m68k, `-cpu
    /// mathchip`; bead domain-pascal-ruojw).
    pub native_reals: bool,
    /// [`dpc_target::Target::shared_changes`].
    pub shared_changes: bool,
    /// [`dpc_target::Target::nested_pointer`].
    pub nested_pointer: Option<dpc_target::NestedPointer>,
    /// [`dpc_target::Target::call_headings`].
    pub call_headings: bool,
    /// The target uses the alignment a type declares for an object reached
    /// through a pointer ([`dpc_target::Target::declared_alignment`]).
    pub declared_alignment: bool,
    /// [`dpc_target::Target::native_record_results`]: record results
    /// follow the platform's C convention, the hidden result address
    /// apart from the arguments (aarch64: x8).
    pub native_record_results: bool,
    /// The driver's `--rev889-format-words`: PAS_$WRITE/PAS_$READ format
    /// words with the size field the DOMAIN C compiler (Pascal Rev 8.89)
    /// gives chars (1) and character arrays (3); the default is SR10.2
    /// /com's 0 for both (`dpc-ir` `lower/write.rs`).
    pub rev889_format_words: bool,
    /// The driver's `--compiler-date=YYYY-MM-DD` as YYYYMMDD: the date of
    /// the Apollo compiler build whose forms the unit reproduces, for the
    /// forms that changed between builds (SR10.2 /com, the binaries' COFF
    /// link dates; ../source).  `None`: the latest forms.
    pub compiler_date: Option<u32>,
    /// The driver's `--compiler-revision=REV`: the Apollo compiler
    /// revision the unit's binary records (its .mir maker record, e.g.
    /// `8.6.11`, `8.7.10`, `v2058`, `prism-8.7.226`), for the forms that
    /// split by revision rather than by date; as given, `None` when not.
    pub compiler_revision: Option<String>,
    /// Rev 8.7(271): a word sum as an index is computed in 32 bits (bead
    /// domain-pascal-hp2xk).
    pub wide_word_sums: bool,
    /// The driver's `--program-forms`: a module's routines take the forms
    /// of a program's (`dpc_ir::Function::in_program`), for the module
    /// units of SR10.2 /com programs, which the same compiler built
    /// (../source; codegen-patterns 4, "Main programs").
    pub program_forms: bool,
    /// The driver's `--redundant-zero-test`: a chain's load tested with a
    /// `tst` before its comparison with 0 (`dpc_ir::Function::
    /// redundant_zero_test`).
    pub redundant_zero_test: bool,
    /// The driver's `--with-pointer-slots`: a `with p^` reserves a 4-byte
    /// frame slot as an array element's `with` does (`dpc-ir` `with_stmt`;
    /// bead domain-pascal-njy0).
    pub with_pointer_slots: bool,
}

impl Program {
    pub fn var(&self, id: VarId) -> &Var {
        &self.vars[id.0 as usize]
    }

    pub fn routine(&self, id: RoutineId) -> &Routine {
        &self.routines[id.0 as usize]
    }

    /// Find a unit-level variable or a routine's local by folded name.
    pub fn find_var(&self, name: &str) -> Option<VarId> {
        self.vars
            .iter()
            .position(|v| v.name == name)
            .map(|i| VarId(i as u32))
    }

    /// Find a routine by folded name.
    pub fn find_routine(&self, name: &str) -> Option<RoutineId> {
        self.routines
            .iter()
            .position(|r| r.name == name)
            .map(|i| RoutineId(i as u32))
    }
}

/// A variable, parameter or function result.
#[derive(Clone, Debug)]
pub struct Var {
    /// Folded name.
    pub name: String,
    pub ty: TypeId,
    pub storage: Storage,
    /// The routine whose frame holds it; `None` for unit-level and static
    /// variables.
    pub owner: Option<RoutineId>,
    /// The routine that declares it `static` (ref 7.2).
    pub static_in: Option<RoutineId>,
    /// Initial value of a static variable, as stores into the zeroed
    /// object (ref 3.2.2 p. 3-4, 3.9.2, 3.10.4, 3.11.1).
    pub init: Option<Vec<InitStore>>,
    pub span: Span,
}

/// Where a variable lives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Storage {
    /// Allocated elsewhere and reached through its symbol: `extern` (ref
    /// 7.2, p. 7-3).
    Extern { symbol: String },
    /// In a static data section of this unit at `offset` (A5-relative for
    /// the module's own data on m68k, codegen-patterns 4).  `global`: the
    /// symbol is exported (`define`, ref 7.2).  Plain unit-level `var`s and
    /// `static` ones are local (ref 7.2: static "keep[s] its name local").
    Static {
        symbol: String,
        global: bool,
        section: String,
        offset: u32,
    },
    /// In the owner routine's frame (locals, local copies of value
    /// parameters, the function result variable).
    Frame { offset: i32 },
    /// A parameter: see [`Routine::params`]`[index]`.
    Param { index: usize },
    /// The result variable of a function whose result goes through a
    /// hidden address ([`crate::conv::ResultReg::Hidden`]): the object at
    /// the address in the argument slot at frame offset `slot` (the first
    /// argument's, below the parameters).
    HiddenResult { slot: i32 },
    /// A local too large for the `link.w` frame (32 KB or more): the
    /// object at the address in frame slot `slot`, which the prologue sets
    /// to its place in the area below the register saves
    /// ([`Routine::big_locals`]; codegen-patterns 2, "Locals beyond
    /// `link.w`").
    OutOfFrame { slot: i32 },
}

/// One store of an initialiser: `value` at byte `offset` of the variable,
/// with the size of type `ty`, or in bits `bits` from there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitStore {
    pub offset: u32,
    pub ty: TypeId,
    pub value: InitDatum,
    /// A bit field of a packed record (ref 3.10.7): `width` bits from bit
    /// `bit` (0..7) of the byte at `offset`, counted from its most
    /// significant bit ([`BitPos`]), holding the ordinal of `value` (a
    /// [`InitDatum::Const`]), two's complement, most significant bit
    /// first.  `None`: the whole object of type `ty`.
    pub bits: Option<BitPos>,
}

/// The value of one [`InitStore`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InitDatum {
    Const(ConstValue),
    /// `addr(...)` of an object with a static address (owner's ruling on
    /// 3.13.4, p. 3-51; docs/reference-clarifications.md "3.13.4
    /// addr(...) as an initial value"): a pointer-sized address, fixed
    /// at link time.
    Addr(StaticAddr),
}

impl From<ConstValue> for InitDatum {
    fn from(c: ConstValue) -> Self {
        InitDatum::Const(c)
    }
}

impl PartialEq<ConstValue> for InitDatum {
    fn eq(&self, other: &ConstValue) -> bool {
        matches!(self, InitDatum::Const(c) if c == other)
    }
}

/// An address known at link time: `offset` bytes into `base`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StaticAddr {
    pub base: StaticBase,
    pub offset: i64,
}

/// What a [`StaticAddr`] is relative to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StaticBase {
    /// A routine's entry (a top-level routine that is not `internal`,
    /// ref 3.13.3 p. 3-50).
    Routine(RoutineId),
    /// A variable with [`Storage::Static`] or [`Storage::Extern`].
    Var(VarId),
}

/// A procedure or function.
#[derive(Clone, Debug)]
pub struct Routine {
    /// Folded name.
    pub name: String,
    /// Assembler symbol: the name upper-cased, `$` kept (codegen-patterns
    /// 11).  For local routines this is only a label; the IR may rename.
    pub symbol: String,
    pub kind: RoutineKind,
    /// Exported (global symbol) or local to the unit.  Top-level routines
    /// of a module are global unless `internal` (ref 5.5.4, p. 5-17); nested
    /// routines, and those a main program defines, are local.
    pub global: bool,
    /// Declared `extern` and never given a body here: calls go to the
    /// symbol.
    pub external: bool,
    /// Enclosing routine of a nested routine (ref 2.4).
    pub parent: Option<RoutineId>,
    /// 0 for a top-level routine, parent's level + 1 for a nested one.
    pub level: u32,
    /// Effective options (after `default_routine_options` and user option
    /// names are expanded, ref 5.6).
    pub options: RoutineOptions,
    pub params: Vec<Param>,
    /// Bytes of arguments the caller pushes (sum of the slots).
    pub arg_bytes: u32,
    /// Pad the caller pushes before the arguments so the total is a
    /// multiple of the target's argument-area alignment
    /// (`subq.l #2,SP` on m68k, codegen-patterns 1.4).
    pub arg_pad: u32,
    pub result: Option<FnResult>,
    pub code_section: String,
    pub data_section: String,
    /// Locals, parameter copies and the result variable, in allocation
    /// order.
    pub frame_vars: Vec<VarId>,
    /// Bytes of frame below the frame pointer used by `frame_vars`, raw
    /// (not rounded).  The `link` displacement is the backend's to derive:
    /// every `link.w A6,#d` at a mapped routine in the image has `d` a
    /// multiple of 4 (codegen-patterns 2; PROC1_$TST_LOCK 0xE148CA has
    /// `link #-4` where this is 1).  TODO(codegen): whether that is a
    /// rounding of the total or 4-byte slots per object is not settled.
    pub frame_size: u32,
    /// The locals too large for the frame ([`Storage::OutOfFrame`]): each
    /// one's pointer slot and its offset in the area below the register
    /// saves, and the area's size (a multiple of 4).
    pub big_locals: Vec<(i32, u32)>,
    pub big_bytes: u32,
    /// Nested routines in source order.
    pub nested: Vec<RoutineId>,
    /// The unit-level and `static` variables (no owner routine) that the
    /// body names, first reference each, in source order.  IR lowering
    /// checks them against the routine's data section (codegen-patterns
    /// 4, 11: the data base reaches only the block of the routine's own
    /// data section).
    pub static_refs: Vec<(VarId, Span)>,
    /// The action part; `None` for an `extern` / `forward`-only routine.
    pub body: Option<Block>,
    pub span: Span,
}

/// One parameter of a routine.
#[derive(Clone, Debug)]
pub struct Param {
    pub name: String,
    /// The variable that names it in the body.
    pub var: VarId,
    pub mode: ParamMode,
    pub univ: bool,
    pub ty: TypeId,
    pub conv: ParamConv,
    /// Frame offset of the argument slot in the callee.
    pub slot_offset: i32,
    /// Frame offset of the value itself when passed by value, of its
    /// address when passed by address (differs from `slot_offset` when that
    /// is smaller than its slot and not at the slot's start; on m68k a byte
    /// is in the slot's first byte, so they are equal).
    pub value_offset: i32,
    /// Frame offset of the callee's local copy, when
    /// [`ParamConv::local_copy`] is set.  Body references to the parameter
    /// mean the copy.
    pub copy_offset: Option<i32>,
    /// The floating point argument register a real value parameter
    /// arrives in ([`dpc_target::Target::fp_arg_registers`]), the first
    /// of an HFA record's under `c_param` (`ParamConv::record`); its
    /// `slot_offset` is then a pseudo offset from
    /// [`dpc_target::FP_ARG_HOME_BASE`] and its `value_offset` a frame
    /// object's, its home, once the body is laid out.  `None` for every
    /// other parameter.
    pub fp_reg: Option<u8>,
}

impl Param {
    pub fn passing(&self) -> Passing {
        self.conv.passing
    }
}

/// A function's result.
#[derive(Clone, Debug)]
pub struct FnResult {
    pub ty: TypeId,
    pub reg: ResultReg,
    /// The result variable that `f := e` assigns, in the frame; `None`
    /// for a routine without a body here.  Whether Apollo's compiler
    /// allocated such a slot is an open question (codegen-patterns 2,
    /// Uncertain): IR lowering may keep the value in a register instead.
    pub var: Option<VarId>,
}

// ---------------------------------------------------------------------
// Statements
// ---------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Block {
    pub stmts: Vec<Stmt>,
}

#[derive(Clone, Debug)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum StmtKind {
    Empty,
    /// `label: stmt`; labels are kept as written (folded identifier or
    /// decimal digits).
    Labeled {
        label: String,
        stmt: Box<Stmt>,
    },
    /// `target := value`.  `target` is a designator (see
    /// [`Expr::is_designator`]) or [`ExprKind::Result`].  The types are
    /// assignment compatible; integer widening is implicit (compare the
    /// two expressions' types).
    Assign {
        target: Expr,
        value: Expr,
    },
    /// A procedure call (or a function called for effect is rejected).
    Call(Call),
    /// A predeclared procedure (`disable`, `enable`, `discard`).
    Builtin {
        builtin: Builtin,
        args: Vec<Expr>,
    },
    Compound(Block),
    If {
        cond: Expr,
        then_branch: Box<Stmt>,
        else_branch: Option<Box<Stmt>>,
    },
    /// Arm labels are ordinals (ref p. 4-36).
    Case {
        expr: Expr,
        arms: Vec<CaseArm>,
        otherwise: Option<Vec<Stmt>>,
    },
    While {
        cond: Expr,
        body: Box<Stmt>,
    },
    Repeat {
        body: Vec<Stmt>,
        cond: Expr,
    },
    For {
        var: Expr,
        from: Expr,
        dir: ForDir,
        to: Expr,
        body: Box<Stmt>,
        /// A frame word for the loop's count when the body holds a label a
        /// non-local `goto` reaches: the loop keeps index and count in the
        /// frame, as pas_$nlg2 restores no register (Reported by ../source:
        /// db's disk_$print_dvtbl 0x2624E..0x26524).
        count: Option<i32>,
    },
    /// `with r1, r2 do body`: each record designator is evaluated once on
    /// entry and named by its [`WithId`]; field references inside the body
    /// are [`ExprKind::Field`] on an [`ExprKind::WithRecord`].
    With {
        items: Vec<(WithId, Expr)>,
        body: Box<Stmt>,
    },
    Goto(String),
    /// ref p. 4-77: leave the innermost loop.
    Exit,
    /// ref p. 4-123: next iteration of the innermost loop.
    Next,
    /// ref p. 4-166: return from the routine.
    Return,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WithId(pub u32);

#[derive(Clone, Debug)]
pub struct CaseArm {
    pub labels: Vec<i64>,
    pub stmt: Stmt,
}

/// A call of a routine or through a routine pointer.
#[derive(Clone, Debug)]
pub struct Call {
    pub callee: Callee,
    /// One per parameter, in parameter order (argument 1 first).
    pub args: Vec<Arg>,
}

#[derive(Clone, Debug)]
pub enum Callee {
    Routine(RoutineId),
    /// Through a routine pointer value (ref 5.3.4 p. 5-12).
    Pointer(Box<Expr>),
}

/// One actual argument with the convention of its parameter.
#[derive(Clone, Debug)]
pub struct Arg {
    pub expr: Expr,
    pub conv: ParamConv,
    /// The argument is passed by address but is not a designator (a
    /// constant or expression), or is a variable of another size than the
    /// value or `in` parameter: the caller must materialise it (pooled
    /// constant in the code section, or a frame temporary; codegen-patterns
    /// 1.5).
    pub needs_temp: bool,
}

// ---------------------------------------------------------------------
// Expressions
// ---------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Expr {
    pub kind: ExprKind,
    pub ty: TypeId,
    /// The value, when the expression is a compile-time constant.
    pub value: Option<ConstValue>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum ExprKind {
    /// A literal, named constant or enumeration constant; see
    /// [`Expr::value`].
    Const,
    /// A variable or parameter.  `uplevel` is how many static levels out
    /// the owner is (0 = the current routine or a static variable).
    Var {
        var: VarId,
        uplevel: u32,
    },
    /// The result variable of function `routine` (`f := e` inside `f`).
    Result {
        routine: RoutineId,
        uplevel: u32,
    },
    /// The record designator bound by an enclosing `with`.
    WithRecord(WithId),
    /// `base.field`; `offset` is the field's byte offset (of a packed
    /// record's field, the byte its first bit is in), `bits` the bits of
    /// a packed record's field (ref 3.10.7).
    Field {
        base: Box<Expr>,
        name: String,
        offset: u32,
        bits: Option<crate::types::BitPos>,
    },
    /// `base[index]` (one dimension; `a[i, j]` is `a[i][j]`).  The element
    /// is at `(index - lo) * elem_size` bytes into the array (`elem_size`
    /// is the stride, [`crate::types::TypeTable::stride`]: the element
    /// type's size, larger for a record raised by Apollo's 1988-10 rule,
    /// whose own size a copy of the element still uses), unless
    /// `elem_bits` is given: the array is a packed array of 1-, 2- or 4-bit
    /// elements ([`crate::types::TypeTable::packed_elem_bits`]), the element
    /// is bits `(index - lo) * n ..` of it from the most significant bit of
    /// its first byte and has no address of its own (`elem_size` is then
    /// the element type's unpacked size, not a stride).
    Index {
        base: Box<Expr>,
        index: Box<Expr>,
        lo: i64,
        elem_size: u32,
        elem_bits: Option<u32>,
    },
    /// `base^`.
    Deref(Box<Expr>),
    Unary {
        op: UnOp,
        operand: Box<Expr>,
    },
    /// Binary operator.  `In`'s right operand is a set; relational
    /// operators yield boolean.
    Binary {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    /// `[a, b..c]`: a set constructor with run-time elements (a constant
    /// one is [`ExprKind::Const`], except as the right operand of `in`:
    /// this, empty, its members in [`Expr::value`]).
    SetCons(Vec<(Expr, Option<Expr>)>),
    /// A function call.
    Call(Call),
    /// A predeclared function.
    Builtin {
        builtin: Builtin,
        args: Vec<Expr>,
    },
    /// A type transfer function `T(x)` (ref p. 4-197): the bits of `x`
    /// seen as type `T` (the expression's type).
    Transfer(Box<Expr>),
    /// `addr(r)` of a top-level, non-`internal` routine (ref "Addressing
    /// Procedure and Function Pointers", p. 4-145; 3.13.3 p. 3-50; C.3.5):
    /// the routine's address, a `univ_ptr`.
    RoutineAddr(RoutineId),
}

impl Expr {
    /// A designator: something with an address (variable, parameter,
    /// field, element, dereference, with-record).
    pub fn is_designator(&self) -> bool {
        match &self.kind {
            // A function's result variable arises only as an assignment
            // target or a `with` record inside the function.
            ExprKind::Var { .. }
            | ExprKind::WithRecord(_)
            | ExprKind::Deref(_)
            | ExprKind::Result { .. } => true,
            ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => base.is_designator(),
            _ => false,
        }
    }

    /// A type transfer (`T(v)`) or a field or element selected from one
    /// (`T(v).f`, `T(v)[i].g`).  Ref "Type Transfer Functions", p. 4-197:
    /// "Domain Pascal just 'sees' the argument as a value of the new type";
    /// the reference does not say whether such a selection may be
    /// assigned to, passed to a `var` parameter or have its address taken,
    /// so it is no designator.  A field of one is read in place
    /// (`dpc-ir` `transfer_view`).
    pub fn selects_transfer(&self) -> bool {
        match &self.kind {
            ExprKind::Transfer(_) => true,
            ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => base.selects_transfer(),
            _ => false,
        }
    }

    /// A type transfer of a variable (`T(v)`, `T(v.g)`, `T(U(v).f)`) or a
    /// field or element selected from one: whether it is itself a variable
    /// (an assignment target, a `var` argument, `addr`'s operand, a `with`
    /// record) is open question 46 (docs/reference-clarifications.md;
    /// ref p. 4-197 does not say).
    pub fn transfers_variable(&self) -> bool {
        match &self.kind {
            ExprKind::Transfer(x) => x.is_designator() || x.transfers_variable(),
            ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => {
                base.transfers_variable()
            }
            _ => false,
        }
    }
}

/// The width or digits of a `write` item that has none ([`Builtin::Write`]).
pub const NO_FIELD: i64 = i64::MIN;

/// A `write`/`writeln` statement's arguments ([`Builtin::Write`]): the
/// file, when one is named, and the (value, width, digits) triples.
pub fn write_args(args: &[Expr]) -> (Option<&Expr>, &[Expr]) {
    if args.len() % 3 == 1 {
        (Some(&args[0]), &args[1..])
    } else {
        (None, args)
    }
}

/// A `read`/`readln` statement's arguments ([`Builtin::Read`]): the `text`
/// file, when one is named (no item is a file), and the items.
pub fn read_args<'a>(types: &crate::types::TypeTable, args: &'a [Expr]) -> (Option<&'a Expr>, &'a [Expr]) {
    match args.split_first() {
        Some((f, items)) if matches!(types.kind(types.canon(f.ty)), crate::types::TypeKind::Text) => {
            (Some(f), items)
        }
        _ => (None, args),
    }
}

/// Predeclared routines implemented so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Builtin {
    /// `ord(x)` (p. 4-137).
    Ord,
    /// `chr(n)` (p. 4-39).
    Chr,
    /// `odd(x)` (Table 4-4, p. 4-6).
    Odd,
    /// `abs(x)` (Table 4-4).
    Abs,
    /// `sqr(n)` ("Sqr", p. 4-184): `n * n`.
    Sqr,
    /// `lshft(x, n)` (p. 4-109).
    Lshft,
    /// `rshft(x, n)` (Table 4-4).
    Rshft,
    /// `arshft(x, n)` (Table 4-4).
    Arshft,
    /// `xor(a, b)` (p. 4-221).
    Xor,
    /// `disable` (Appendix E, p. E-3): interrupts off.
    Disable,
    /// `enable` (Appendix E, p. E-4): interrupts on.
    Enable,
    /// `addr(x)` ("Addr", p. 4-13): the address of variable `x`, a
    /// `univ_ptr` value.
    Addr,
    /// `set_sr(newsr)` (Appendix E, p. E-5): read the status register,
    /// install `newsr`, return the old value (a word).
    SetSr,
    /// `discard(exp)` ("Discard", p. 4-62): evaluate `exp`, drop its value.
    /// A procedure.
    Discard,
    /// `write(...)` / `writeln(...)` ("Write, Writeln", p. 4-215): the
    /// items as triples (value, width, digits), an absent width or digits
    /// the constant [`NO_FIELD`]; first the file, a `text` designator, when
    /// one other than the standard output is named ([`write_args`]).  A
    /// procedure.
    Write,
    Writeln,
    /// `open(f, pathname, history, status)` ("Open", p. 4-130): the four
    /// arguments, `pathname` and `history` string or character constants,
    /// `status` an integer32 variable.  A procedure.
    Open,
    /// `rewrite(f)` ("Rewrite", p. 4-168).  A procedure.
    Rewrite,
    /// `close(f)` ("Close", p. 4-41).  A procedure.
    Close,
    /// `reset(f)` ("Reset", p. 4-164), `f` a `file of T`.  A procedure.
    Reset,
    /// `eof(f)` ("Eof", p. 4-73), `f` a `file of T` or `text` variable: a
    /// boolean function.  No argument: the standard input.
    Eof,
    /// `eoln(f)` ("Eoln", p. 4-75), `f` a `text` variable, or the standard
    /// input as for `eof`: a boolean function.
    Eoln,
    /// `put(f)` / `get(f)`, `f` a `file of T`: the run time's step that
    /// writes the buffer variable or fills it with the next component.
    /// `write(f, x)` is `f^ := x; put(f)` and `read(f, x)` is `x := f^;
    /// get(f)`.  Procedures.
    Put,
    Get,
    /// `read(...)` / `readln(...)` ("Read, Readln", p. 4-155) from the
    /// standard input: the items, variables.  A procedure (owner,
    /// 2026-11-26: best effort as `write` is; bead domain-pascal-54tf).
    Read,
    Readln,
    /// `new(p)` ("New", p. 4-117): allocate `p^`, the run time's
    /// `pas_$new(p, size)`.  A procedure.
    New,
    /// `dispose(p)` ("Dispose", p. 4-64): free `p^` and set `p` to nil,
    /// the run time's `pas_$dispose(p, size)`.  A procedure.
    Dispose,
    /// `trunc(x)` ("Trunc", p. 4-195): a real truncated toward zero, an
    /// integer (an integer32 here, as the DOMAIN C compiler's `sfix32`).
    Trunc,
    /// `round(x)` ("Round", p. 4-170): a real rounded to the closest
    /// integer, halves away from zero (`sanint`, then `sfix32`).
    Round,
    /// The real functions `sqrt`, `sin`, `cos`, `exp`, `ln`, `arctan`
    /// ("Sqrt" p. 4-186, "Sin" p. 4-179, "Cos" p. 4-59, "Exp" p. 4-79,
    /// "Ln" p. 4-107, "Arctan" p. 4-23): each "returns a real value".
    Sqrt,
    Sin,
    Cos,
    Exp,
    Ln,
    Arctan,
    /// `succ(x)` ("Succ", p. 4-191).
    Succ,
    /// `pred(x)` ("Pred", p. 4-147).
    Pred,
    /// `max(a, b)` ("Max", p. 4-111).
    Max,
    /// `min(a, b)` ("Min", p. 4-113).
    Min,
    /// `in_range(x)` ("In_range", p. 4-104): `x` lies in its type's range.
    InRange,
    /// `sizeof(x)` ("Sizeof", p. 4-181); always folded to a constant.
    Sizeof,
    /// `firstof(x)` ("Firstof", p. 4-87); always folded to a constant.
    Firstof,
    /// `lastof(x)` ("Lastof", p. 4-106); always folded to a constant.
    Lastof,
    /// `append(dst, s1, ..., sN)` ("Append", p. 4-21): `dst` a varying
    /// string variable, then 1..9 varying strings or string or character
    /// constants (character arrays, which the reference also allows, are
    /// not supported yet).  A procedure (bead domain-pascal-gttw).
    Append,
    /// `ptoc(s)` ("Ptoc", p. 4-149): a null byte after the characters of
    /// the varying string variable `s`.  A procedure (bead
    /// domain-pascal-0c29).
    Ptoc,
    /// `ctop(s)` ("Ctop", p. 4-61): the length of the varying string
    /// variable `s` set from the null byte that ends its characters.  A
    /// procedure (bead domain-pascal-0c29).
    Ctop,
    /// `substr(s, start, length)` ("Substr", p. 4-189): `s` a varying
    /// string, character array or string constant; a varying string as
    /// long as `s` can be.  A function (bead domain-pascal-gttw).
    Substr,
}
