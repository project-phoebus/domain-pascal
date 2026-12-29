//! The checker: walks the AST, builds scopes, types, layouts, routines and
//! variables, and produces the annotated [`Program`].
//!
//! Declarations are processed in source order (ref 2.2.2 p. 2-11: parts in
//! any order; a name must be declared before use, except pointer targets
//! within one type part, ref 3.13.1).

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};

use dpc_syntax::ast::{self, BinOp, Decl, ParamMode, RoutineKind, UnOp};
use dpc_syntax::lexer::Pragma;
use dpc_syntax::{Diagnostic, Span};
use dpc_target::Target;

use crate::consts::ConstValue;
use crate::conv::{self, Passing, RoutineOptions};
use crate::program::*;
use crate::types::{
    round_up, BitPos, DeviceAccess, Field, PackedElem, RecordType, SigParam, Signature, TypeAttrs,
    TypeId, TypeKind, TypeTable, VariantArm, VariantPart, MAX_OBJECT_SIZE,
};

/// Smallest alignment of an object in a routine's frame, in bytes: the
/// original compiler word-aligns byte locals (codegen-patterns 2, "Frame
/// layout"; Verified by survey, bead domain-pascal-ek7).
const FRAME_MIN_ALIGN: u32 = 2;

/// Frame objects of this many bytes or more are placed at a multiple of
/// [`FRAME_BIG_ALIGN`] from the frame pointer (codegen-patterns 2, "Objects
/// of 8 bytes or more at multiples of 8"; bead domain-pascal-1edl): the
/// module-local 0xE1C204 (tty_$i_wait, `link #-108`) has its time queue
/// element and its two EC_$WAITN lists at -0x30, -0x40 and -0x50, where
/// longword alignment would give -0x2C, -0x3C and -0x4C; FILE_$SET_TROUBLE
/// 0xE5DC42 its 0x34-byte attribute value at -0x38 under 4 bytes nothing
/// addresses (`link #-0x38`).  Every 8-byte value parameter copied at
/// entry is at a multiple of 8 (72 sites, 34 below other objects).  The
/// IR's temporaries do not follow it (MSG_$SHARE_SOCKET 0xE5A02C, an
/// 8-byte set at -0xC), nor do objects under 8 bytes (WIN_$CINIT
/// 0xE30340 passes the address (-0xA,A6) below a longword at -4).
const FRAME_BIG_SIZE: u32 = 8;
const FRAME_BIG_ALIGN: u32 = 8;

/// Smallest alignment of a static object (a unit-level, `define` or
/// `static` variable) in its data section, in bytes: the original
/// compiler word-aligns byte variables there too, one to a word
/// (codegen-patterns 11, "Byte-sized module variables"; Verified by
/// survey, bead domain-pascal-yvko: the 26 map-named byte variables of
/// compiled modules' data blocks are all at even addresses, and the 10
/// followed by another map name have it 2 bytes on, e.g.
/// NETWORK_$ACTIVITY_FLAG 0xE24C42 .. NETWORK_$REALLY_DISKLESS 0xE24C4A,
/// `tools/datasurvey.py names`; SIO_IO's char commands
/// at +0x48, +0x4A, +0x54..+0x5C of 0xE2DEB8, `70 00 60 00`).  Ref 3.5.3
/// p. 3-11 ("stores freestanding Boolean objects on byte boundaries") and
/// 3.6.4 p. 3-13 ("freestanding char variables are byte aligned") give
/// them byte alignment, which 3.10.5.1 p. 3-23 defines as a permission
/// ("can allocate byte aligned objects on any byte boundary"); the
/// padding is the compiler's.
const STATIC_MIN_ALIGN: u32 = 2;

/// `--size-class-layout`: the most data a unit keeps on A5.  While its
/// data is larger, its largest unit-level static is taken out, placed
/// after the size classes and addressed absolutely
/// ([`Checker::take_large_statics`]).  Reported by ../source, but the
/// Display Manager's two, read in its image; bytes left on A5, those of the
/// next one had it stayed:
/// - /com/pst (linked 1989-09-07): 13848 left; its proc_lists, 16400
///   bytes, would make 30248.  upids, 6144 bytes, stays;
/// - /com/lst (1988-05-11): 22300 left, lev_stats' 20000 bytes among them;
///   avg, 40000 bytes, is out;
/// - /com/send_alarm (1989-04-05): 20054 left; lists' 16000 are out;
/// - /sys/dm/dm (8.7(127)): tril's 17508 bytes at 0x4E234 all on A5, an
///   array of 16896 bytes first; paste's block at 0x455BC, 28392 bytes,
///   has 1324 left and the 27068 at 0x45AE8 absolute.
///
/// So the limit is from 22300 up to below 28392.  Rev 8.89 (domain-c)
/// keeps 24240 bytes (opt_inline) and has c_lex_pp's 27476 apart; the
/// value is a choice inside that range.
const A5_DATA_LIMIT: u32 = 24576;
/// The range the images leave open round [`A5_DATA_LIMIT`]: the most data
/// seen on A5, and the least seen split.
const A5_DATA_KEPT: u32 = 24240;
const A5_DATA_SPLIT: u32 = 27476;

/// The declared locals a frame holds, in bytes; one that would take them
/// further is put below it and reached through a pointer slot
/// ([`Storage::OutOfFrame`]).  The images have 22452 in one frame (/com/db
/// disk_$print_ml 0x2727C) and 26400 outside one of 416
/// (/sys/hardcopy/prsvr), 30028 beside 4292 (/etc/netmain_srvr 0xE2E8),
/// 18400 beside 9380 (/etc/invol init_lv 0xCE74): [`A5_DATA_LIMIT`]'s 24
/// KB lies between, the exact limit is **Uncertain** (bead
/// domain-pascal-dx7ny).
const FRAME_LOCALS_MAX: u32 = 24576;

/// What a name means.
#[derive(Clone, Debug)]
enum Sym {
    Const {
        value: ConstValue,
        ty: TypeId,
    },
    Type(TypeId),
    Var(VarId),
    Routine(RoutineId),
    Builtin(Builtin),
    /// A `routine_option` name (ref 5.6.1, p. 5-21).
    Options(RoutineOptions),
    /// A name from an attribute declaration part (ref 3.16, p. 3-78): the
    /// attributes it stands for, already resolved ("the compiler evaluates
    /// attributes when they are declared").
    Attributes(Attrs),
    /// A field visible through `with` (ref p. 4-211).  `span`: the
    /// with's record expression ([`Checker::with_hiding_warning`]).
    WithField {
        with: WithId,
        rec_ty: TypeId,
        span: Span,
    },
    /// `with r : alias` (ref p. 4-212).
    WithAlias {
        with: WithId,
        rec_ty: TypeId,
        span: Span,
    },
    /// A label (ref 2.2.2.1, p. 2-11), with the routine that declares it
    /// (`None`: the main program).
    Label(Option<RoutineId>),
}

#[derive(Debug, Default)]
struct Scope {
    names: HashMap<String, Sym>,
}

/// Attributes written in a `[...]` list or named in an attribute
/// declaration part, resolved (ref 3.15, 3.16).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Attrs {
    volatile: bool,
    atomic: bool,
    device: Option<DeviceAccess>,
    /// `aligned(n)`: 2**n bytes.
    aligned: Option<u32>,
    natural: bool,
    /// A size attribute: bits (ref 3.15.5).
    size: Option<SizeAttr>,
}

/// A size attribute, `[name [(n)]]` (ref 3.15.5, p. 3-60): n units of
/// `bit`, `byte`, `word`, `long` or `quad`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SizeAttr {
    bits: u32,
    span: Span,
}

/// How a record's fields are laid out.
#[derive(Clone, Copy, Debug)]
struct Layout {
    packed: bool,
    /// The natural alignment rules (not for a packed record).
    natural: bool,
}

/// The predeclared attribute names (ref 3.15 p. 3-53; Table 3-6 p. 3-55).
const PREDECLARED_ATTRIBUTES: &[&str] = &[
    "volatile", "atomic", "device", "address", "bit", "byte", "word", "long", "quad", "aligned",
    "natural",
];

/// The names that `body` steps `for` loops with and mentions nowhere else,
/// nested routines included, with the depth of their loops.  Not a name
/// that steps loops at two depths: a loop inside the shallower one would
/// have its index at the same place.
fn count_only_indices(body: &ast::RoutineBody) -> HashMap<String, u32> {
    let indices = ast::for_indices(&body.block);
    if indices.is_empty() {
        return HashMap::new();
    }
    let used = ast::names_used(body);
    let depths = |n: &String| indices.iter().filter(|(m, _)| m == n).count();
    let once = indices.iter().filter(|(n, _)| !used.contains(n) && depths(n) == 1);
    once.cloned().collect()
}

/// The routine whose body is being checked.
struct RoutineCtx {
    id: RoutineId,
    level: u32,
    /// Bytes allocated below the frame pointer so far.
    frame: u32,
    /// The frame objects the compiler makes (value parameters' copies, the
    /// function result variable) that are not placed yet, in the order
    /// they are taken up ([`Checker::alloc_local`]).
    pending: Vec<(PendingObject, TypeId)>,
    /// The locals too large for the frame: pointer slot and area offset,
    /// and the area's bytes so far ([`Storage::OutOfFrame`]).
    big: Vec<(i32, u32)>,
    big_bytes: u32,
    /// The bytes of the declared locals in the frame so far, placed or
    /// deferred ([`FRAME_LOCALS_MAX`]).
    local_bytes: u32,
    /// `--size-class-layout`: the locals too large for the frame whose
    /// pointer slots are allocated after the size classes, with their
    /// area offsets ([`Checker::place_local_classes`]).
    big_deferred: Vec<(VarId, u32)>,
    /// `--size-class-layout`: the declared frame locals, in declaration
    /// order, allocated once the declarations are done
    /// ([`Checker::place_size_classes`]).
    deferred: Vec<VarId>,
    /// The local names that only step `for` loops, which nothing reads or
    /// assigns, with the depth of those loops
    /// ([`Checker::place_counts`]).
    counts: HashMap<String, u32>,
    /// The locals of [`Self::counts`], with their depths.
    count_vars: Vec<(VarId, u32)>,
    /// [`Checker::label_gotos`]' length when the body began: the earlier
    /// entries come from the declarations' nested routines (non-local).
    nonlocal_mark: usize,
}

/// A frame object the compiler makes rather than the declarations.
#[derive(Clone, Copy)]
enum PendingObject {
    /// The local copy of the routine's parameter with this index.
    Copy(usize),
    /// The function result variable.
    Result(VarId),
    /// The home of the routine's parameter with this index, a real (or a
    /// `c_param` record of reals) that arrives in floating point
    /// registers (`Target::fp_arg_registers`): the callee stores them
    /// there at entry.  A frame object, so that nested routines reach it
    /// as any other.
    FpHome(usize),
}

/// A pointer type whose target was not yet declared (ref 3.13.1).
struct PendingPointer {
    ptr: TypeId,
    name: String,
    span: Span,
}

pub(crate) struct Checker<'t> {
    target: &'t dyn Target,
    types: TypeTable,
    vars: Vec<Var>,
    routines: Vec<Routine>,
    scopes: Vec<Scope>,
    errors: Vec<Diagnostic>,
    warnings: Vec<Diagnostic>,
    ctx: Vec<RoutineCtx>,
    /// Bytes allocated so far in each static data section.
    sections: Vec<(String, u32)>,
    code_section: String,
    data_section: String,
    pending_pointers: Vec<PendingPointer>,
    /// A size attribute larger than its type's storage is accepted only as
    /// a whole type definition (`t = [long] boolean`); set while that
    /// definition's own attributes are applied (bead domain-pascal-eppd).
    oversize_def: bool,
    /// Those types, refused where they are used ([`Self::named_type`]).
    oversize: Vec<TypeId>,
    /// Names given in a `define` part before their `var` declaration (ref
    /// 7.2.3 Method 3, p. 7-6).
    pre_defined: HashSet<String>,
    /// Every unit-level `define` item, (name, span, named before its
    /// declaration), checked once the unit is complete.
    defines: Vec<(String, Span, bool)>,
    /// The section named by the `var (section_name)` part an `extern`
    /// variable is declared in (ref 3.14, p. 3-52: "All the variables
    /// named in all the identifier_lists will be stored in
    /// section_name"), by [`VarId`]: where a later `define` of it
    /// allocates it (ref 7.2.2, Method 2).
    extern_sections: HashMap<u32, String>,
    /// The members of `var (section_name)` parts, (section, variable,
    /// span), in declaration order, and the order they were allocated
    /// in (ref 3.14, p. 3-52; [`Checker::check_overlay_order`]).
    /// The size of the array being declared, for `*` as its upper bound
    /// ([`Self::open_length`]).
    open_len: Option<i64>,
    overlay_decls: Vec<(String, VarId, Span)>,
    overlay_allocs: Vec<(String, VarId)>,
    next_with: u32,
    /// The `with` records ([`WithId`]) that are, or are part of, an `in`
    /// parameter ([`Checker::in_param_part`]).
    in_withs: HashSet<u32>,
    /// Routine parameters (ref 5.4), held as routine pointers: called by
    /// their name, without `^`.
    routine_params: HashSet<VarId>,
    /// The routine pointer types of routine parameters: a routine matches
    /// one when every parameter's convention does, whatever its options
    /// ([`Self::routine_matches`]).
    routine_param_types: HashSet<TypeId>,
    /// The (with, name) pairs already warned about by
    /// [`Checker::with_hiding_warning`]: one warning per with and name.
    with_hiding_warned: HashSet<(u32, String)>,
    loop_depth: u32,
    /// `%natural_alignment` in effect (ref 4.7 p. 4-57); push stack.
    natural: bool,
    align_stack: Vec<bool>,
    /// String-literal types, by length.
    string_types: HashMap<u32, TypeId>,
    /// The unit is a module (no main program).
    is_module: bool,
    /// Labels prefixing a statement: (declaring routine, name) and the
    /// first definition's position.
    label_defs: HashMap<(Option<RoutineId>, String), Span>,
    /// `goto` statements: the target's declaring routine and name, and
    /// the statement's position (checked against `label_defs` at the end).
    label_gotos: Vec<(Option<RoutineId>, String, Span)>,
    /// The type of an unsigned integer32 run-time value, the result of a
    /// shift of an unsigned operand ([`Checker::shift_result`]): an
    /// `integer32` subrange `0..2147483647`, made when first needed.
    unsigned32: Option<TypeId>,
    /// The type of `abs` of a 16-bit integer ([`Checker::abs_result`]):
    /// an `integer32` subrange `0..32767` stored in a word, made when
    /// first needed.
    abs16: Option<TypeId>,
    /// One-byte views of the types of packed fields that fill a byte
    /// ([`Checker::byte_field_type`]), by field type.
    byte_fields: HashMap<TypeId, TypeId>,
    /// The `length` and `body` field types of each varying string type
    /// ([`Checker::varying_fields`]).
    varying_fields: HashMap<TypeId, (TypeId, TypeId)>,
    /// The operand of the `addr` being checked ([`Checker::builtin_fn`]),
    /// and whether the next [`Checker::index`] is its last index: a
    /// constant index out of range there is only a best-effort warning.
    addr_operand: Option<Span>,
    lenient_index: bool,
    /// `--size-class-layout` ([`crate::Options::size_class_layout`]).
    size_class_layout: bool,
    /// `--size-class-frames` ([`crate::Options::size_class_frames`]).
    size_class_frames: bool,
    /// `--size-class-layout`: the unit's uninitialized statics outside
    /// overlay sections, in declaration order, allocated once the unit is
    /// complete ([`Checker::place_size_classes`]).
    deferred_statics: Vec<VarId>,
    /// `--size-class-layout`: routines' static variables, placed after the
    /// unit's classes ([`Checker::place_static_classes`]).
    deferred_routine_statics: Vec<VarId>,
    /// `--data-temps=BYTES` ([`crate::Options::data_temps`]).
    data_temps: u32,
    /// `--compiler-date` ([`crate::Options::compiler_date`]).
    compiler_date: Option<u32>,
    /// `--compiler-revision` ([`crate::Options::compiler_revision`]).
    pub(crate) compiler_revision: Option<String>,
    /// The spans of `sizeof`s of 32768..65535 bytes (an `integer`'s word,
    /// [`Checker::check_assignable`]).
    sizeof_words: std::collections::HashSet<Span>,
    /// `--size-class-layout`: per data section, the offset of its first
    /// large static ([`Program::large_statics`]).
    large_statics: Vec<(String, u32)>,
}

fn upper(name: &str) -> String {
    name.to_ascii_uppercase()
}

impl<'t> Checker<'t> {
    pub(crate) fn new(target: &'t dyn Target) -> Self {
        let mut types = TypeTable::new(target.pointer_size());
        types.unaligned_access = target.unaligned_access();
        let mut c = Checker {
            oversize_def: false,
            oversize: Vec::new(),
            target,
            types,
            vars: Vec::new(),
            routines: Vec::new(),
            scopes: vec![Scope::default()],
            errors: Vec::new(),
            warnings: Vec::new(),
            ctx: Vec::new(),
            sections: Vec::new(),
            code_section: ".text".into(),
            data_section: ".data".into(),
            pending_pointers: Vec::new(),
            pre_defined: HashSet::new(),
            defines: Vec::new(),
            extern_sections: HashMap::new(),
            open_len: None,
            overlay_decls: Vec::new(),
            overlay_allocs: Vec::new(),
            next_with: 0,
            in_withs: HashSet::new(),
            routine_params: HashSet::new(),
            routine_param_types: HashSet::new(),
            with_hiding_warned: HashSet::new(),
            loop_depth: 0,
            natural: false,
            align_stack: Vec::new(),
            string_types: HashMap::new(),
            is_module: false,
            label_defs: HashMap::new(),
            label_gotos: Vec::new(),
            unsigned32: None,
            abs16: None,
            byte_fields: HashMap::new(),
            varying_fields: HashMap::new(),
            addr_operand: None,
            lenient_index: false,
            size_class_layout: false,
            size_class_frames: false,
            deferred_statics: Vec::new(),
            deferred_routine_statics: Vec::new(),
            data_temps: 0,
            compiler_date: None,
            compiler_revision: None,
            sizeof_words: Default::default(),
            large_statics: Vec::new(),
        };
        c.predeclare();
        c
    }

    /// The predeclared identifiers used so far (ref Appendix A, Table A-2).
    fn predeclare(&mut self) {
        let b = self.types.builtins;
        let put = |c: &mut Self, n: &str, s: Sym| {
            c.scopes[0].names.insert(n.to_string(), s);
        };
        // ref 3.2.1 p. 3-4: integer = integer16.
        put(self, "integer", Sym::Type(b.integer16));
        put(self, "integer16", Sym::Type(b.integer16));
        put(self, "integer32", Sym::Type(b.integer32));
        // dpc's extension (owner, 2026-11-12; docs/aarch64.md).
        put(self, "integer64", Sym::Type(b.integer64));
        put(self, "boolean", Sym::Type(b.boolean));
        put(self, "char", Sym::Type(b.char));
        // ref 3.3.1 p. 3-6: real = single.
        put(self, "real", Sym::Type(b.real));
        put(self, "single", Sym::Type(b.real));
        put(self, "double", Sym::Type(b.double));
        put(self, "univ_ptr", Sym::Type(b.univ_ptr));
        // ref 3.12 p. 3-48.
        put(self, "text", Sym::Type(b.text));
        // ref 3.11, p. 3-38: "String is a predefined Domain Pascal array
        // type. ... string = array[1..80] of CHAR;".
        let index = self.new_type(TypeKind::Subrange {
            base: b.integer16,
            lo: 1,
            hi: 80,
        });
        let string = self.new_type(TypeKind::Array {
            index,
            elem: b.char,
            packed: false,
        });
        self.types.set_name_if_none(string, "string");
        put(self, "string", Sym::Type(string));
        put(
            self,
            "true",
            Sym::Const {
                value: ConstValue::Bool(true),
                ty: b.boolean,
            },
        );
        put(
            self,
            "false",
            Sym::Const {
                value: ConstValue::Bool(false),
                ty: b.boolean,
            },
        );
        put(
            self,
            "nil",
            Sym::Const {
                value: ConstValue::Nil,
                ty: b.nil,
            },
        );
        // ref 3.2.3 p. 3-5: "The predeclared integer constant maxint has
        // the value +32767."
        put(
            self,
            "maxint",
            Sym::Const {
                value: ConstValue::Int(32767),
                ty: b.integer16,
            },
        );
        for (n, bi) in [
            ("ord", Builtin::Ord),
            ("chr", Builtin::Chr),
            ("odd", Builtin::Odd),
            ("abs", Builtin::Abs),
            ("sqr", Builtin::Sqr),
            ("lshft", Builtin::Lshft),
            ("rshft", Builtin::Rshft),
            ("arshft", Builtin::Arshft),
            ("xor", Builtin::Xor),
            ("disable", Builtin::Disable),
            ("enable", Builtin::Enable),
            ("addr", Builtin::Addr),
            // Appendix E, Table E-1 (p. E-1); Table 4-7 (p. 4-10).
            ("set_sr", Builtin::SetSr),
            ("discard", Builtin::Discard),
            ("write", Builtin::Write),
            ("writeln", Builtin::Writeln),
            ("read", Builtin::Read),
            ("readln", Builtin::Readln),
            // "Open" p. 4-130, "Rewrite" p. 4-168, "Close" p. 4-41.
            ("open", Builtin::Open),
            ("rewrite", Builtin::Rewrite),
            ("close", Builtin::Close),
            // "Reset" p. 4-164, "Eof" p. 4-73, "Put" and "Get" (ref 8).
            ("reset", Builtin::Reset),
            ("eof", Builtin::Eof),
            // "Eoln", p. 4-75.
            ("eoln", Builtin::Eoln),
            ("put", Builtin::Put),
            ("get", Builtin::Get),
            ("new", Builtin::New),
            ("dispose", Builtin::Dispose),
            ("sqrt", Builtin::Sqrt),
            ("sin", Builtin::Sin),
            ("cos", Builtin::Cos),
            ("exp", Builtin::Exp),
            ("ln", Builtin::Ln),
            ("arctan", Builtin::Arctan),
            ("trunc", Builtin::Trunc),
            ("round", Builtin::Round),
            ("succ", Builtin::Succ),
            ("pred", Builtin::Pred),
            ("max", Builtin::Max),
            ("min", Builtin::Min),
            ("in_range", Builtin::InRange),
            ("sizeof", Builtin::Sizeof),
            ("firstof", Builtin::Firstof),
            ("lastof", Builtin::Lastof),
            // "Append" p. 4-21, "Substr" p. 4-189.
            ("append", Builtin::Append),
            ("ptoc", Builtin::Ptoc),
            ("ctop", Builtin::Ctop),
            ("substr", Builtin::Substr),
        ] {
            put(self, n, Sym::Builtin(bi));
        }
    }

    // -----------------------------------------------------------------
    // Diagnostics, scopes
    // -----------------------------------------------------------------

    fn error(&mut self, span: Span, msg: impl Into<String>) {
        self.errors.push(Diagnostic::error(span, msg));
    }

    fn unsupported(&mut self, span: Span, what: &str) {
        self.error(span, format!("{what} is not supported yet"));
    }

    fn lookup(&self, name: &str) -> Option<&Sym> {
        self.scopes.iter().rev().find_map(|s| s.names.get(name))
    }

    fn declare(&mut self, name: &ast::Ident, sym: Sym) {
        let scope = self.scopes.last_mut().unwrap();
        if scope.names.contains_key(&name.name) {
            self.errors.push(Diagnostic::error(
                name.span,
                format!("`{}` is already declared in this scope", name.name),
            ));
            return;
        }
        scope.names.insert(name.name.clone(), sym);
    }

    fn cur_level(&self) -> u32 {
        self.ctx.last().map_or(0, |c| c.level)
    }

    fn new_type(&mut self, kind: TypeKind) -> TypeId {
        self.types.add(kind, self.target.pointer_size())
    }

    // -----------------------------------------------------------------
    // Storage allocation
    // -----------------------------------------------------------------

    /// Allocate `ty` in the current routine's frame, below the frame
    /// pointer, at the type's freestanding alignment.  Returns the frame
    /// offset of the object's first byte.
    ///
    /// Objects are allocated in declaration order, downward (the order
    /// is not verified, codegen-patterns 2, "Frame layout").  Every frame
    /// object is at least word aligned: a byte variable takes the high
    /// byte of a word of its own, and two of them are never packed into
    /// one word (codegen-patterns 2, "Frame layout": 121 lone byte
    /// objects in the image's frames, all at even offsets, e.g.
    /// FILE_$REMOVE_WHEN_UNLOCKED 0xE5FC8E `pea (-2,A6)` in `link #-4`;
    /// 4-byte scalars keep their longword alignment, 659 lone longwords
    /// all at 0 mod 4; `tools/framesurvey.py align`).  An object of
    /// [`FRAME_BIG_SIZE`] bytes or more is placed at a multiple of
    /// [`FRAME_BIG_ALIGN`] (bead domain-pascal-1edl): declared locals,
    /// value parameters' copies and the result variable alike.
    fn alloc_frame(&mut self, ty: TypeId) -> i32 {
        let (size, align) = {
            let i = self.types.get(ty);
            (i.size.max(1), i.align.max(FRAME_MIN_ALIGN))
        };
        let align = if self.size_class_layout && self.size_class(ty, true) == 1 {
            // `--size-class-layout`: every object of the 4..7 class, and
            // a word-aligned one of 8 bytes or more ([`Checker::
            // size_class`]), at a multiple of 4 (Reported by ../source:
            // /com/xsubs main's 6-byte `connv: array[0..2] of integer` at
            // -560 below `status` at -552; help's 8-byte word array at
            // -24).
            align.max(4)
        } else if size >= FRAME_BIG_SIZE {
            align.max(FRAME_BIG_ALIGN)
        } else if size == 4
            && self.types.get(ty).align_attr.is_some()
            && self.types.has_plain_long_field(ty)
        {
            // A 4-byte record with a longword at 0, word-aligned by its own
            // `[aligned(1)]`: at a multiple of 4 still (Reported by
            // ../source: the kernel's MEM_$ECCC_LOG local `csr` of type
            // mem_$ecc_csr_t at -12 in the SAU4 image, -10 with the
            // attribute at the type and word alignment; bms-plan).
            align.max(4)
        } else if size > 4 && self.types.has_long_field(ty) {
            // A record with a longword at a multiple of 4, even word aligned
            // by `[aligned(1)]`
            // (Apollo's time_$clock_t, /com/calendar's clk at -0x8D4, -0x8DC,
            // -0x8E8; the kernel's 18 clock locals, TIME_$CLOCK's callers).
            // Not other objects under 8 bytes: WIN_$CINIT 0xE30350 `pea
            // (-0xA,A6)`.
            align.max(4)
        } else {
            align
        };
        let ctx = self
            .ctx
            .last_mut()
            .expect("frame allocation outside a routine");
        // Saturates; an oversized frame is reported by `routine_body`.
        ctx.frame = round_up(ctx.frame.saturating_add(size), align);
        -(ctx.frame as i32)
    }

    /// The frame bytes an object of type `ty` takes: its size, a byte
    /// counting as the word it takes.
    fn frame_bytes(&self, ty: TypeId) -> u32 {
        self.types.get(ty).size.max(FRAME_MIN_ALIGN)
    }

    /// Allocate a declared local of type `ty` in the frame.  The objects
    /// the compiler makes go in front of the first declared local that
    /// takes fewer frame bytes than they do, or after all of them
    /// ([`Checker::place_pending`]; bead domain-pascal-67c;
    /// codegen-patterns 2, "Where the compiler's objects go", Uncertain).
    /// NETBUF_$RTNVA 0xE0ED26 (`link #-8`): the 4-byte result variable
    /// above the word token at (-6,A6); PKT_$NEXT_ID 0xE1248E (`link
    /// #-4`): the word result below the word token at (-2,A6);
    /// FILE_$SET_TYPE 0xE5E176 (`link #-0x40`): the 8-byte copy of
    /// `type_uid` at -0x40, below the 0x34-byte local at -0x38.
    fn alloc_local(&mut self, ty: TypeId) -> i32 {
        let bytes = self.frame_bytes(ty);
        self.place_pending(Some(bytes));
        self.alloc_frame(ty)
    }

    /// Whether the next declared local, of type `ty`, is kept out of the
    /// frame: when it would take the declared locals past
    /// [`FRAME_LOCALS_MAX`].  Otherwise its bytes are counted.
    fn out_of_frame(&mut self, ty: TypeId) -> bool {
        let size = self.types.size(ty);
        let ctx = self.ctx.last_mut().expect("a local outside a routine");
        let total = ctx.local_bytes.saturating_add(size);
        if total > FRAME_LOCALS_MAX {
            return true;
        }
        ctx.local_bytes = total;
        false
    }

    /// The loop depth of `name`, a local of type `ty`, when it only steps
    /// `for` loops of its routine and takes a word: it has no place of its
    /// own ([`Checker::place_counts`]).  Not under `--size-class-layout`
    /// (the older compilers: ../source's /lib and /com units, 5 frames to
    /// the image's and 10 from it) nor in Rev 8.89 (one and two).
    fn count_only(&self, name: &str, ty: TypeId) -> Option<u32> {
        if self.compiler_revision.as_deref() == Some("8.89") {
            return None;
        }
        let depth = *self.ctx.last()?.counts.get(name)?;
        (self.frame_bytes(ty) == 2).then_some(depth)
    }

    /// Give the locals that only step `for` loops, which nothing reads or
    /// assigns, their offsets: the word below the locals that the loop's
    /// counter takes (codegen-patterns 2, "A loop's counter"), so no frame
    /// bytes of their own here; `dpc-ir` reserves the counters' words.
    /// NETBUF_$DEL_PAGES 0xE0EB26 (`link #-16`: two longwords, three words and
    /// the counter); bead domain-pascal-dg46.
    fn place_counts(&mut self) {
        let ctx = self.ctx.last_mut().unwrap();
        let base = round_up(ctx.frame, 2);
        for (var, depth) in std::mem::take(&mut ctx.count_vars) {
            self.vars[var.0 as usize].storage = Storage::Frame {
                offset: -((base + 2 * depth) as i32),
            };
        }
    }

    /// Place the pending compiler objects that take more than `above`
    /// frame bytes (all of them for None), the larger first, in the order
    /// they were taken up among those of one size.
    fn place_pending(&mut self, above: Option<u32>) {
        let pending = std::mem::take(&mut self.ctx.last_mut().unwrap().pending);
        let (mut now, later): (Vec<_>, Vec<_>) = pending
            .into_iter()
            .partition(|&(_, ty)| above.is_none_or(|n| self.frame_bytes(ty) > n));
        now.sort_by_key(|&(_, ty)| std::cmp::Reverse(self.frame_bytes(ty)));
        for (obj, ty) in now {
            self.place_object(obj, ty);
        }
        self.ctx.last_mut().unwrap().pending = later;
    }

    /// Allocate `obj`, of type `ty`, in the current routine's frame.
    fn place_object(&mut self, obj: PendingObject, ty: TypeId) {
        let id = self.ctx.last().unwrap().id;
        // A varying string's copy moves whole longwords: 132 bytes for a
        // full `varying [128] of char` (/etc/color7_ee_write 0x826A, the
        // copy at -144, 12 bytes of other objects above it).
        if matches!(obj, PendingObject::Copy(_))
            && matches!(self.types.kind(self.types.canon(ty)), TypeKind::Varying { .. })
        {
            let pad = self.types.size(ty).next_multiple_of(4) - self.types.size(ty);
            self.ctx.last_mut().unwrap().frame += pad;
        }
        let offset = self.alloc_frame(ty);
        match obj {
            PendingObject::Copy(i) => {
                self.routines[id.0 as usize].params[i].copy_offset = Some(offset)
            }
            PendingObject::Result(var) => {
                self.vars[var.0 as usize].storage = Storage::Frame { offset }
            }
            PendingObject::FpHome(i) => {
                self.routines[id.0 as usize].params[i].value_offset = offset
            }
        }
    }

    /// Allocate `ty` in static data section `section`, in declaration
    /// order ("Domain Pascal allocates variables defined in a var
    /// declaration part sequentially within the specified section", ref
    /// 3.14 p. 3-52), at the type's freestanding alignment but at least
    /// word aligned ([`STATIC_MIN_ALIGN`]): a byte variable takes the high
    /// byte of a word of its own, as in a frame.  `classes`: not in an
    /// overlay section ([`Checker::static_align`]).
    fn alloc_static(&mut self, section: &str, ty: TypeId, classes: bool) -> u32 {
        let size = self.types.get(ty).size;
        let align = self.static_align(ty, classes);
        self.alloc_bytes(section, size, align)
    }

    /// `bytes` bytes at a multiple of `align` in data section `section`
    /// (as [`Checker::alloc_static`]); returns their offset.
    fn alloc_bytes(&mut self, section: &str, bytes: u32, align: u32) -> u32 {
        let idx = match self.sections.iter().position(|(n, _)| n == section) {
            Some(i) => i,
            None => {
                self.sections.push((section.to_string(), 0));
                self.sections.len() - 1
            }
        };
        let off = round_up(self.sections[idx].1, align);
        self.sections[idx].1 = off.saturating_add(bytes);
        off
    }

    /// Whether the unit is not the kernel's: a `--compiler-revision`, or a
    /// date before the kernel's modules' (as the selector's
    /// `checks_set_updates`).
    fn user_mode(&self) -> bool {
        self.compiler_revision.is_some() || self.compiler_date.is_some_and(|d| d < 19891013)
    }

    /// The alignment of a static object of type `ty`: its freestanding
    /// alignment, at least [`STATIC_MIN_ALIGN`].  Under
    /// `--size-class-layout`, outside overlay sections (`classes`; their
    /// members keep the layout another unit's view of them has), also, as
    /// in a frame ([`Checker::alloc_frame`]),
    /// a multiple of 8 for an object of [`FRAME_BIG_SIZE`] bytes or more
    /// (SR10.2 /com/siorf's data block: the 9-byte `line` +0x298, the
    /// 12-byte `key` +0x2A8 and the char array `xmitbuff` +0x2B8, each
    /// at the next multiple of 8; /com/siotf the same; /com/uctnode's
    /// edns.export `server` +0x10 after the 12-byte `edns_my_addr`, its
    /// edns.msg1 `template` +0x08 after the word `last_id`; Reported by
    /// ../source, evidence/com/{siotf,siorf,uctnode}), and a multiple of 4
    /// for one of 5 to 7 bytes with a longword field (time_$clock_t,
    /// siorf's `time` +0xD08, siotf's +0xBB8).  ../source reads the
    /// 4..7-byte class as 4-aligned throughout; no object of that class
    /// without a longword is placed where 2-alignment would differ, so
    /// such objects keep their own alignment (not settled).
    fn static_align(&self, ty: TypeId, classes: bool) -> u32 {
        let i = self.types.get(ty);
        let align = i.align.max(STATIC_MIN_ALIGN);
        // A record of more than 4 bytes with a longword at a multiple of 4
        // is at a multiple of 4, even when packed or word-aligned by
        // `[aligned(1)]`, as in a frame (`Checker::alloc_frame`): the
        // kernel's OS_$SHUTDOWN static `wait_delay`, Apollo's
        // `time_$clock_t` (`[aligned(1)] packed record`), at .DATA +0x10
        // where word alignment gives +0xE (Reported by ../source,
        // evidence/domain_os/bms-plan).  Longwords an attribute
        // word-aligns don't count (the kernel's ct keeps such a record
        // on a word; `TypeTable::has_plain_long_field`).
        // Also a 4-byte one word-aligned by its own `[aligned(1)]`.
        // Not in an overlay section, where the attribute places it: three
        // time_$clock_t behind a uid_$t in /lib/awslib's uet_pure_data$ are
        // at +8, +0xE and +0x14 (the block at file offset 0x10D7E and eight
        // more; Reported by ../source; bead domain-pascal-0dwky).
        let placed = !classes && i.align_attr.is_some();
        let attributed4 = i.size == 4 && i.align_attr.is_some();
        let align = if (i.size > 4 || attributed4)
            && !placed
            && self.types.has_plain_long_field(ty)
        {
            align.max(4)
        } else {
            align
        };
        // A one-byte variable of an overlay section (`var (name)`): on a
        // byte boundary, as ref 3.5.3 p. 3-11 has freestanding booleans
        // (Reported by ../source: /lib/gprlib otter_lib's `initialized`
        // and `mapped` at +0x10 and +0x11, `tst.b (16,A0)` 0x64D14,
        // `clr.b (17,A0)` 0x64DEC; bead domain-pascal-qbsb; the
        // kernel's one-to-a-word rule, [`STATIC_MIN_ALIGN`], is for its
        // modules' own data).
        if !classes && i.size == 1 {
            return 1;
        }
        if !self.size_class_layout || !classes {
            align
        } else if self.size_class(ty, false) == 0 {
            align.max(FRAME_BIG_ALIGN)
        } else if self.size_class(ty, false) == 1 {
            // Every object of the 4..7 class at a multiple of 4 (Reported
            // by ../source: /com/cpt's 4-byte set `opts` at +0xC34 after
            // the 6-byte clock at +0xC2C).
            align.max(4)
        } else {
            align
        }
    }

    /// `--size-class-layout`: the size class of an object of type `ty`,
    /// in the order the classes are laid out: 0 for 8 bytes or more, 1
    /// for 4 to 7, 2 for 2 or 3, 3 for one byte.
    fn size_class(&self, ty: TypeId, frame: bool) -> u8 {
        let i = self.types.get(ty);
        // An unpacked record whose fields end at 3 bytes, padded to 4, goes
        // with the 2..3 class (Reported by ../source: /lib/streams
        // pad_$open_existing_pad's `record code, op, id: char end` at
        // -328, below the 4-byte st2 at -324, 0x22836 `move.b
        // #29,(-328,A6)`; one site; bead domain-pascal-fccc).
        let extent3 = i.size == 4
            && matches!(self.types.kind(ty), TypeKind::Record(r)
                if !r.packed && r.variant.is_none()
                    && r.fields.iter().map(|f| f.offset + self.types.size(f.ty)).max() == Some(3));
        if extent3 {
            return 2;
        }
        if frame && !self.size_class_layout {
            // `--size-class-frames`: the size alone (the SAU2 image: 6-byte
            // clocks among the longwords, 8-byte arrays above them).
            return match i.size {
                8.. => 0,
                4..=7 => 1,
                2 | 3 => 2,
                _ => 3,
            };
        }
        match i.size {
            // In a frame, an array of word elements of exactly 8 bytes
            // goes with the 4..7 class (Reported by ../source: /com/help
            // dump_to_std_out's `connv: array[0..3] of stream_$id_t` at
            // -24, 4-aligned below `proc` at -16, where an 8-byte `uid_$t`
            // and character arrays take the first class; one site,
            // Uncertain).  One of 10 bytes stays in the first class
            // (/com/cmf initialize_fd's `name_lens: array[1..5] of
            // integer` at -0x20, between `names` and `tm`, both of the
            // first class; Reported by ../source).  Not
            // records of words (help's hunt_parent keeps its frame with
            // them in the first class), nor among statics (help's data
            // block keeps its offsets so).
            // Not under the 8.7 compiler, which keeps it in the first class
            // (Reported by ../source: /lib/swtlib swtu_$encode 0xDE5A
            // `yesstr` at -8 above -24 and -40; /lib/gprlib gdm_dn560_tri,
            // gdm_dn560_cir_fil, gdm_dn560_rec `cmd4` above `cmd6`; swtlib
            // gap 30, gprlib gap 52, bead domain-pascal-wz7m).
            8 if frame
                && !self.compiler_revision.as_deref().is_some_and(|r| r.starts_with("8."))
                && matches!(self.types.kind(ty), TypeKind::Array { elem, .. }
                    if self.types.get(*elem).size == 2) =>
            {
                1
            }
            s if s >= 8 => 0,
            // An unpacked record of more than 4 bytes takes the first
            // class (Reported by ../source: /com/login's 6-byte record of
            // three words `streams` at +0x450, then two bytes of padding
            // to +0x456 before the 4..7 class); a packed one goes by its
            // size (siorf's 6-byte `time_$clock_t` in the 4..7 class at
            // +0xD08).
            // Not under the 8.7 compiler, which keeps it in the 4..7 class
            // (Reported by ../source: /lib/gprlib gdm_dn560_cir_fil and
            // gdm_dn560_rec `rcmd` below `cmd6`, decomp0 trap_decomp0's
            // `seg` at -408; gprlib gap 60, bead domain-pascal-cwls), nor
            // under PRISM=>68K 8.7(226) (/usr/apollo/bin/crp's 6-byte
            // eventcount at +0x15A0, `lea (0x15A0,A5),A0`, between the
            // longwords at +0x159C and +0x15A8; one site, bead
            // domain-pascal-6z2v7).
            5..=7
                if !self
                    .compiler_revision
                    .as_deref()
                    .is_some_and(|r| r.starts_with("8.") || r.starts_with("prism-8.7"))
                    && matches!(self.types.kind(ty), TypeKind::Record(r) if !r.packed) =>
            {
                0
            }
            4..=7 => 1,
            2 | 3 => 2,
            _ => 3,
        }
    }

    /// `--size-class-layout` (`crate::Options::size_class_layout`): the
    /// objects `vars` (in declaration order) in the order the SR10.2
    /// /com compiler allocates them: by size class
    /// ([`Checker::size_class`]), largest class first, and within a class
    /// in reverse declaration order (Reported by ../source,
    /// evidence/com/siotf "Data block" and evidence/com/siorf, every
    /// addressed offset of both programs' data blocks and their sizes
    /// 0xC18 and 0xD68: siorf's `i,j,k,l : integer` at +0xD42, +0xD40,
    /// +0xD3E, +0xD3C, its last-declared `ms_len` first of the 4..7
    /// class at +0xCE0, `streams_file` (declared last) first of the byte
    /// class at +0xD4C and `format` (declared first) last at +0xD66).
    fn size_class_order(&self, mut vars: Vec<VarId>, frame: bool) -> Vec<VarId> {
        vars.reverse();
        vars.sort_by_key(|v| self.size_class(self.vars[v.0 as usize].ty, frame));
        vars
    }

    /// `--size-class-layout`: allocate the unit's deferred statics, in
    /// [`Checker::size_class_order`], after every static already
    /// allocated in its section (statics with an initial value and
    /// routines' `static` variables, allocated where declared); then the
    /// stand-in for a program's data-block temporaries (`--data-temps`,
    /// [`crate::Options::data_temps`]), 4-aligned in the unit's data
    /// section; then the large statics ([`Checker::take_large_statics`]), in
    /// reverse declaration order, each at its own alignment (Reported by
    /// ../source, evidence/com/{pst,ctnode,lst,fpat}: SR10.2 /com/pst's
    /// byte class ends at +0x35BA, its temporaries take +0x35BC..+0x3617
    /// and its four large arrays follow from +0x3618: proc_lists, 16400
    /// bytes, then names +0x7628, infos +0x1B628, l1_infos +0x11B628;
    /// /com/ctnode's temporaries at +0x33C8, its four 57200-byte lists
    /// from +0x33D8; /com/fpat's patterns, 76800 bytes, at +0x1048 just
    /// after its byte class; /com/lst's avg, 40000 bytes, at +0x571C just
    /// after its last boolean, A5 0x10098, so at 0x157B4: not at a
    /// multiple of 8, as the first class's objects are).  The order among
    /// large statics is not settled (no shipped source declares two of
    /// them): reverse declaration order, as within a class.  Each
    /// section's first large static is recorded in
    /// [`Program::large_statics`]: the code addresses them absolutely,
    /// even below 0x8000 (pst's proc_lists at +0x3618, `movea.l
    /// #0x13AB8`; codegen-patterns 2, "Size-class layout").
    fn place_static_classes(&mut self) {
        let vars = std::mem::take(&mut self.deferred_statics);
        let routine = std::mem::take(&mut self.deferred_routine_statics);
        let large = self.take_large_statics(&vars, &routine);
        let (large, vars): (Vec<VarId>, Vec<VarId>) =
            vars.into_iter().partition(|v| large.contains(v));
        for v in self.size_class_order(vars, false) {
            self.place_deferred(v, true);
        }
        // The routines' statics in declaration (text) order across the
        // unit, each at its own alignment, the first of a module's on 8
        // (below) (Reported by ../source:
        // /com/send_alarm, v2057, is_node_data's node_data_prefix (10
        // bytes) at +0x4E46 and name_this_process's delay (6) at +0x4E50
        // after the byte class; prf's '@(#)' strings, 8.7(127); /com/wbak's
        // write_tree statics, ascending at +0x4C28..+0x569A, fit too).
        // In a module the region starts on 8; in a program it follows the
        // classes directly (Reported by ../source, four units: modules
        // itestm (v2055) hex at +0x3530 after the classes' end at +0x352A,
        // backup (8.7(10)) ltext9 at +0x4C28 after +0x4C26; programs
        // send_alarm (v2057) +0x4E46 and prf (8.7(127)) sccs_id +0x1A64,
        // right at the classes' end).
        if self.is_module && !routine.is_empty() {
            let section = self.data_section.clone();
            self.alloc_bytes(&section, 0, FRAME_BIG_ALIGN);
        }
        for v in routine {
            self.place_deferred(v, false);
        }
        if self.data_temps > 0 {
            let section = self.data_section.clone();
            self.alloc_bytes(&section, self.data_temps, 4);
        }
        // A large object directly after, on a word (send_alarm's lists at
        // +0x4E56, 2 mod 4, right after delay).
        for &v in large.iter().rev() {
            let ty = self.vars[v.0 as usize].ty;
            let Storage::Static { section, .. } = &self.vars[v.0 as usize].storage else {
                unreachable!("a deferred static is static");
            };
            let section = section.clone();
            let size = self.types.get(ty).size;
            let at = self.alloc_bytes(&section, size, STATIC_MIN_ALIGN);
            if let Storage::Static { offset, .. } = &mut self.vars[v.0 as usize].storage {
                *offset = at;
            }
            if !self.large_statics.iter().any(|(s, _)| *s == section) {
                self.large_statics.push((section, at));
            }
        }
    }

    /// Rev 8.89: a static that ends past 32K of its section's data is
    /// addressed absolutely, its first bytes too, with all that follows it
    /// ([`Program::large_statics`]; reported by domain-c: cc.a88k 0x0738FA
    /// `addq.l #1,0x2CE7EA`, 108048 bytes at +12036 of spos's data, where
    /// 24216 bytes at +0x18 of opt_inline's stay on A5; bead
    /// domain-pascal-ia936).  Its 16384 bytes at +11092 of c_lex_pp's,
    /// absolute though they end below, are not explained.
    fn mark_statics_past_32k(&mut self) {
        if self.compiler_revision.as_deref() != Some("8.89") {
            return;
        }
        for v in &self.vars {
            let Storage::Static { section, offset, .. } = &v.storage else {
                continue;
            };
            if *offset + self.types.get(v.ty).size <= 0x8000 {
                continue;
            }
            match self.large_statics.iter_mut().find(|(s, _)| s == section) {
                Some((_, from)) => *from = (*from).min(*offset),
                None => self.large_statics.push((section.clone(), *offset)),
            }
        }
    }

    /// Allocate deferred static `v` ([`Checker::place_static_classes`]):
    /// its section and offset.  `classes`: at its size class's alignment
    /// ([`Checker::static_align`]), else its own.
    fn place_deferred(&mut self, v: VarId, classes: bool) -> (String, u32) {
        let ty = self.vars[v.0 as usize].ty;
        let Storage::Static { section, .. } = &self.vars[v.0 as usize].storage else {
            unreachable!("a deferred static is static");
        };
        let section = section.clone();
        let at = self.alloc_static(&section, ty, classes);
        if let Storage::Static { offset, .. } = &mut self.vars[v.0 as usize].storage {
            *offset = at;
        }
        (section, at)
    }

    /// `--size-class-layout`: the unit-level statics that do not stay on A5
    /// ([`A5_DATA_LIMIT`]): of each section, the largest first, until the
    /// rest (what is allocated already, the routines' statics and
    /// the temporaries included) is within the limit.  The sizes are added
    /// up without the padding between them.  A rest in the range the
    /// images leave open gets a best-effort warning.
    fn take_large_statics(&mut self, vars: &[VarId], routine: &[VarId]) -> Vec<VarId> {
        let of = |c: &Self, v: VarId| match &c.vars[v.0 as usize].storage {
            Storage::Static { section, .. } => {
                (section.clone(), c.types.get(c.vars[v.0 as usize].ty).size)
            }
            _ => unreachable!("a deferred static is static"),
        };
        let mut rest: Vec<(String, u32)> = self.sections.clone();
        let mut add = |section: String, size: u32| match rest.iter_mut().find(|r| r.0 == section) {
            Some(r) => r.1 = r.1.saturating_add(size),
            None => rest.push((section, size)),
        };
        for &v in vars.iter().chain(routine) {
            let (section, size) = of(self, v);
            add(section, size);
        }
        add(self.data_section.clone(), self.data_temps);
        let mut large = Vec::new();
        for (section, mut left) in rest {
            let mut here: Vec<(VarId, u32)> = vars
                .iter()
                .map(|&v| (v, of(self, v)))
                .filter(|(_, (s, _))| *s == section)
                .map(|(v, (_, size))| (v, size))
                .collect();
            here.sort_by_key(|&(_, size)| std::cmp::Reverse(size));
            for (v, size) in here {
                if left > A5_DATA_KEPT && left < A5_DATA_SPLIT {
                    let what = if left > A5_DATA_LIMIT {
                        "after the size classes, addressed absolutely"
                    } else {
                        "on A5"
                    };
                    if let Err(d) = dpc_syntax::diag::best_effort(Diagnostic::error(
                        self.vars[v.0 as usize].span,
                        format!(
                            "the place of a static of {size} bytes in {left} bytes of data under \
                             --size-class-layout (placed {what}; the images settle only that \
                             {A5_DATA_KEPT} bytes stay together and {A5_DATA_SPLIT} do not) is \
                             not supported yet"
                        ),
                    )) {
                        self.errors.push(d);
                    }
                }
                if left <= A5_DATA_LIMIT {
                    break;
                }
                left -= size;
                large.push(v);
            }
        }
        large
    }

    /// `--size-class-layout`: allocate the current routine's declared
    /// locals, deferred by `var_decl`, in [`Checker::size_class_order`],
    /// downward: the first allocated takes the highest addresses, below
    /// the link slots (Reported by ../source, evidence/com/siorf "Routine
    /// frames"; checked against the image: siorf processfile 0x9A42
    /// `link #-48`, declared `uasc_file, partial_rec: boolean;
    /// new_len_mapped, filepos, absfilepos, oldfilepos: integer32; len:
    /// integer; fileptr: aptr_t; created_file: boolean`, has fileptr -8,
    /// oldfilepos -12, absfilepos -16, filepos -20, new_len_mapped -24,
    /// len -26, created_file -28, partial_rec -30, uasc_file -32; exists
    /// 0x9564 (`p: univ_ptr; len: linteger`) len -8, p -12; wait_ack
    /// 0x8BE4 its 256-byte `ackbuff` at -264, 8-aligned below the link
    /// slot -4, and `acklen` -268).  The compiler's objects (value
    /// parameters' copies, the result variable) are placed among them as
    /// without the option ([`Checker::alloc_local`]): in front of the
    /// first local that takes fewer frame bytes, or after them all.  The
    /// two programs settle only the result after the locals of its class
    /// (wait_ack's boolean result below `ch` at -274, `link #-276`; get
    /// 0x919C's char result above its temporary, `link #-12`); they have
    /// no value-parameter copies.
    fn place_local_classes(&mut self) {
        let vars = std::mem::take(&mut self.ctx.last_mut().unwrap().deferred);
        for v in self.size_class_order(vars, true) {
            let ty = self.vars[v.0 as usize].ty;
            let offset = self.alloc_local(ty);
            self.vars[v.0 as usize].storage = Storage::Frame { offset };
        }
        // The pointer slots of the locals out of the frame, after the
        // classes, in declaration order.
        let big = std::mem::take(&mut self.ctx.last_mut().unwrap().big_deferred);
        for (v, at) in big {
            let slot = self.alloc_local(self.types.builtins.univ_ptr);
            self.vars[v.0 as usize].storage = Storage::OutOfFrame { slot };
            self.ctx.last_mut().unwrap().big.push((slot, at));
        }
    }

    /// `--size-class-frames`: the current routine's locals and the
    /// compiler's objects in one list by size class.  In each class the
    /// locals in reverse declaration order, then the value parameters'
    /// copies, last parameter first, then the result variable: the order
    /// of one list of parameters and locals taken backwards (VOLX_$MOUNT:
    /// the word copies at -52 to -58 above the boolean local at -60 and
    /// the boolean copies at -62 and -64; bead domain-pascal-g1jug).
    fn place_frame_classes(&mut self) {
        let vars = std::mem::take(&mut self.ctx.last_mut().unwrap().deferred);
        let pending = std::mem::take(&mut self.ctx.last_mut().unwrap().pending);
        let locals = vars
            .into_iter()
            .rev()
            .map(|v| (PendingObject::Result(v), self.vars[v.0 as usize].ty));
        let mut all: Vec<_> = locals.chain(pending).collect();
        all.sort_by_key(|&(_, ty)| self.size_class(ty, true));
        for (obj, ty) in all {
            self.place_object(obj, ty);
        }
    }

    /// `--size-class-layout`: a static allocated where it is declared,
    /// whose place the images do not settle (see
    /// [`Checker::place_static_classes`]).
    fn unsettled_static(&mut self, span: Span, what: &str) {
        if let Err(d) = dpc_syntax::diag::best_effort(Diagnostic::error(
            span,
            format!(
                "the place of {what} under --size-class-layout (after the unit's classes in \
                 classes of their own, ahead of the data-block temporaries and the large \
                 statics: /com/wbak settles only after the classes) is not supported yet"
            ),
        )) {
            self.errors.push(d);
        }
    }

    /// The offset of a static declared in a var part (overlay section or
    /// not, `owner` its routine if it is a routine's): allocated now, or
    /// under `--size-class-layout` set aside (`*defer`, offset 0 until
    /// [`Checker::place_static_classes`]).
    #[allow(clippy::too_many_arguments)]
    fn static_decl(
        &mut self,
        section: &str,
        ty: TypeId,
        overlay: bool,
        owner: Option<RoutineId>,
        name: &ast::Ident,
        defer: &mut bool,
    ) -> u32 {
        // An overlay section's members keep their declaration order:
        // another unit shares the section by position (ref 3.14 p. 3-52,
        // 7.2.4 p. 7-7).
        // A static with an initial value is placed by its class as any
        // other (Reported by ../source: /com/cmf's cmf_subs, `nl_ptr`
        // +0x1AC0 first of the 4..7 class, `first`, `ff`, `nl` +0x1AD4..
        // +0x1AD8 among the bytes, all four .rwdi; /com/pst's `extra`
        // +0x34E0, /com/lst's `print` +0x5716).  /com/uctnode's edns.msg1
        // (an older compiler, 1988-04-07) is the exception: its word
        // `last_id` (initial value 100) at +0x00 ahead of `template` (8
        // bytes or more) at +0x08, which no class order gives
        // (codegen-patterns 2, "Size-class layout").
        if self.size_class_layout && !overlay {
            if owner.is_some() {
                // After the unit's classes, in classes of their own
                // (Reported by ../source: /com/wbak's backup library,
                // write_tree's statics at +0x4C28.. after the unit's last
                // class, 8 bytes or more in reverse declaration order, then
                // 2..3 at +0x5694..+0x569A), ahead of the data-block
                // temporaries and the large statics (that place not
                // settled).
                self.unsettled_static(name.span, "a routine's static variable");
            }
            *defer = true;
            return 0;
        }
        self.alloc_static(section, ty, !overlay)
    }

    fn add_var(&mut self, var: Var) -> VarId {
        let id = VarId(self.vars.len() as u32);
        self.vars.push(var);
        id
    }

    // -----------------------------------------------------------------
    // Compilation unit
    // -----------------------------------------------------------------

    pub(crate) fn unit(mut self, unit: &ast::CompilationUnit) -> Result<Program, Vec<Diagnostic>> {
        self.scopes.push(Scope::default());
        if let Some(c) = &unit.code_section {
            self.code_section = c.name.clone();
        }
        if let Some(d) = &unit.data_section {
            self.data_section = d.name.clone();
        }
        for p in &unit.leading_pragmas {
            self.pragma(p);
        }
        self.is_module = matches!(unit.kind, ast::UnitKind::Module);
        let mut unit_vars = Vec::new();
        let mut top = self.decls(&unit.decls, None, &mut unit_vars);
        let main = unit.body.as_ref().map(|b| {
            let body = self.block(b);
            self.main_routine(unit, body)
        });
        top.extend(main);
        for p in &unit.trailing_pragmas {
            self.pragma(p);
        }
        self.place_static_classes();
        self.mark_statics_past_32k();
        // ref 9 Diagnostic Messages, p. 9-45: "ERROR Unmatched
        // %PUSH_ALIGNMENT directive.  This error indicates that you have
        // more %push_alignment directives than %pop_alignment directives."
        if !self.align_stack.is_empty() {
            self.errors.push(Diagnostic::error(
                unit.name.span,
                "Unmatched %push_alignment directive: more %push_alignment than \
                 %pop_alignment directives (ref 4.7 p. 4-58; 9, p. 9-45)",
            ));
        }
        // Every `goto` names a label that prefixes a statement of the
        // routine declaring it (ref "Goto", p. 4-95: "transfers control to
        // the statement immediately following lbl").
        for (owner, name, span) in &self.label_gotos {
            if !self.label_defs.contains_key(&(*owner, name.clone())) {
                self.errors.push(Diagnostic::error(
                    *span,
                    format!("label `{name}` prefixes no statement"),
                ));
            }
        }
        self.check_defines();
        self.check_overlay_order();
        for r in &self.routines {
            if r.options.forward && r.body.is_none() {
                self.errors.push(Diagnostic::error(
                    r.span,
                    format!("routine `{}` is declared forward but never defined", r.name),
                ));
            }
        }
        for (name, size) in &self.sections {
            if *size > MAX_OBJECT_SIZE {
                self.errors.push(Diagnostic::error(
                    unit.name.span,
                    format!("data section `{name}` is too large"),
                ));
            }
        }
        if !self.errors.is_empty() {
            return Err(self.errors);
        }
        // Nested routines are local symbols (ref 5.5.4, p. 5-17), so two of
        // one name nested in different routines (legal: each is declared
        // in its parent's scope, ref 2.4) would be one label: the second
        // and later take `NAME.2`, `NAME.3`, ... (the image's copies of
        // such a routine are not map-named: SAU7 WIN7_'s `free_buffer` and
        // `move_iopb`, ../source finding 951).  Top-level routines keep
        // their names.
        let mut taken: std::collections::HashSet<String> = self
            .routines
            .iter()
            .filter(|r| r.parent.is_none())
            .map(|r| r.symbol.clone())
            .collect();
        for r in self.routines.iter_mut().filter(|r| r.parent.is_some()) {
            if taken.insert(r.symbol.clone()) {
                continue;
            }
            let base = r.symbol.clone();
            let mut k = 2;
            loop {
                let s = format!("{base}.{k}");
                if taken.insert(s.clone()) {
                    r.symbol = s;
                    break;
                }
                k += 1;
            }
        }
        let types = std::mem::take(&mut self.types);
        Ok(Program {
            name: unit.name.name.clone(),
            is_program: matches!(unit.kind, ast::UnitKind::Program { .. }),
            unaligned_access: self.target.unaligned_access(),
            exact_for_bounds: self.target.exact_for_bounds(),
            pointer_size: self.target.pointer_size(),
            big_endian: self.target.big_endian(),
            extern_cells: self.target.program_extern_cells(),
            module_extern_cells: false,
            extern_cell_names: None,
            fp_args: self.target.fp_arg_registers() > 0,
            call_headings: self.target.call_headings(),
            double_values: self.target.fp_arg_registers() > 0 && !self.target.doubles_by_address(),
            native_reals: self.target.native_reals(),
            shared_changes: self.target.shared_changes(),
            nested_pointer: self.target.nested_pointer(),
            declared_alignment: self.target.declared_alignment(),
            native_record_results: self.target.native_record_results(),
            rev889_format_words: false,
            compiler_date: None,
            compiler_revision: None,
            wide_word_sums: false,
            program_forms: false,
            pic: false,
            pic_runtime_calls: Vec::new(),
            redundant_zero_test: false,
            with_pointer_slots: false,
            code_section: self.code_section,
            data_section: self.data_section,
            types,
            vars: self.vars,
            routines: self.routines,
            top_routines: top,
            unit_vars,
            data_sections: self.sections,
            large_statics: self.large_statics,
            main,
            warnings: self.warnings,
        })
    }

    /// The routine of a main program's action part: exported under the
    /// program's name, emitted after every routine the program defines
    /// (the entry of /com/acl, 0x8ED8, follows them; none follows it in 48
    /// of the 77 /com programs with such an entry, and the rest link other
    /// modules).
    fn main_routine(&mut self, unit: &ast::CompilationUnit, body: Block) -> RoutineId {
        let id = RoutineId(self.routines.len() as u32);
        self.routines.push(Routine {
            name: unit.name.name.clone(),
            symbol: upper(&unit.name.name),
            kind: ast::RoutineKind::Procedure,
            global: true,
            external: false,
            parent: None,
            level: 0,
            options: RoutineOptions::default(),
            params: Vec::new(),
            arg_bytes: 0,
            arg_pad: 0,
            result: None,
            code_section: self.code_section.clone(),
            data_section: self.data_section.clone(),
            frame_vars: Vec::new(),
            frame_size: 0,
            big_locals: Vec::new(),
            big_bytes: 0,
            nested: Vec::new(),
            static_refs: Vec::new(),
            body: Some(body),
            span: unit.name.span,
        });
        id
    }

    /// The alignment environment at the start of the unit: natural with
    /// `-natural` (ref 6.4.22, p. 6-26), as if `%natural_alignment`
    /// came first.
    pub(crate) fn set_natural(&mut self, natural: bool) {
        self.natural = natural;
    }

    pub(crate) fn set_size_class_layout(&mut self, on: bool) {
        self.size_class_layout = on;
    }

    pub(crate) fn set_size_class_frames(&mut self, on: bool) {
        self.size_class_frames = on;
    }

    pub(crate) fn set_data_temps(&mut self, bytes: u32) {
        self.data_temps = bytes;
    }

    pub(crate) fn set_compiler_date(&mut self, date: Option<u32>) {
        self.compiler_date = date;
        // Apollo's 1988-10 record alignment rule (`TypeTable::raised`):
        // only for a unit that names such a compiler; without a date (the
        // kernel's build) the reference's word rules stay.
        self.types.rule_1988 = date.is_some_and(|d| d >= crate::types::RULE_1988_DATE);
    }

    pub(crate) fn set_compiler_revision(&mut self, rev: Option<String>) {
        self.types.attr_places = matches!(rev.as_deref(), Some("8.89" | "8.7.127"));
        self.compiler_revision = rev;
    }

    fn pragma(&mut self, p: &ast::PragmaMark) {
        match p.pragma {
            Pragma::NaturalAlignment => self.natural = true,
            Pragma::WordAlignment => self.natural = false,
            Pragma::PushAlignment => self.align_stack.push(self.natural),
            Pragma::PopAlignment => match self.align_stack.pop() {
                Some(n) => self.natural = n,
                None => self.error(p.span, "%pop_alignment without a matching %push_alignment"),
            },
            // Inlining is an optimisation hint; nothing to check.
            Pragma::BeginInline
            | Pragma::EndInline
            | Pragma::BeginNoinline
            | Pragma::EndNoinline => {}
        }
    }

    /// Process one declaration list.  Returns the routines declared in it
    /// (in order); variables declared are appended to `vars_out`.
    fn decls(
        &mut self,
        decls: &[Decl],
        owner: Option<RoutineId>,
        vars_out: &mut Vec<VarId>,
    ) -> Vec<RoutineId> {
        let mut routines = Vec::new();
        for (i, d) in decls.iter().enumerate() {
            match d {
                Decl::Label(l) => {
                    for lab in &l.labels {
                        let name = label_name(lab);
                        let id = ast::Ident {
                            name,
                            span: lab.span(),
                        };
                        self.declare_label(&id);
                    }
                }
                Decl::Const(c) => {
                    for def in &c.defs {
                        self.const_def(def);
                    }
                }
                Decl::Type(t) => {
                    for def in &t.defs {
                        let ty = if let ast::TypeKind::Attributed { attrs, ty } = &def.ty.kind {
                            let a = self.attribute_list(attrs);
                            let base = self.type_expr(ty);
                            self.oversize_def = true;
                            let t = self.apply_attrs(base, a, def.ty.span);
                            self.oversize_def = false;
                            t
                        } else {
                            self.type_expr(&def.ty)
                        };
                        self.types.set_name_if_none(ty, &def.name.name);
                        self.declare(&def.name, Sym::Type(ty));
                    }
                    // A type part ends unless the next item continues it
                    // (a directive split it, see ast::Decl).
                    let continues = matches!(
                        decls[i + 1..].iter().find(|d| !matches!(d, Decl::Pragma(_))),
                        Some(Decl::Type(next)) if next.continues_previous
                    );
                    if !continues {
                        self.resolve_pending_pointers();
                    }
                }
                Decl::Var(v) => {
                    for vd in &v.decls {
                        self.var_decl(v.section.as_ref(), vd, owner, vars_out);
                    }
                }
                Decl::Define(dp) => {
                    for item in &dp.items {
                        self.define_item(item);
                    }
                }
                Decl::Attribute(a) => {
                    for def in &a.defs {
                        self.attribute_def(def);
                    }
                }
                Decl::RoutineOption(ro) => {
                    for def in &ro.defs {
                        self.routine_option_def(def);
                    }
                }
                Decl::Routine(r) => {
                    // Body order: a routine whose body follows an earlier
                    // `forward`/`extern` heading (ref 5.5.2 p. 5-16; 7.3.4
                    // p. 7-11) moves to its body's position, as the
                    // original emitted it (codegen-patterns 6, "Order":
                    // forward `bsr`s, e.g. AUDIT_$SHUTDOWN 0xE70D2E).
                    if let Some(id) = self.routine(r, owner) {
                        if let Some(i) = routines.iter().position(|&x| x == id) {
                            if r.body.is_some() {
                                routines.remove(i);
                                routines.push(id);
                            }
                        } else {
                            routines.push(id);
                        }
                    }
                }
                Decl::Pragma(p) => self.pragma(p),
            }
        }
        self.resolve_pending_pointers();
        routines
    }

    fn declare_label(&mut self, id: &ast::Ident) {
        let owner = self.ctx.last().map(|c| c.id);
        if owner.is_none() && self.is_module {
            // ref 9, p. 9-37: "ERROR Labels not permitted at MODULE level."
            self.error(
                id.span,
                "labels are not permitted at module level (ref p. 9-37)",
            );
        }
        self.declare(id, Sym::Label(owner));
    }

    /// The routine declaring label `name`, when it is a label.
    fn label_owner(&self, name: &str) -> Option<Option<RoutineId>> {
        match self.lookup(name) {
            Some(Sym::Label(owner)) => Some(*owner),
            _ => None,
        }
    }

    fn const_def(&mut self, def: &ast::ConstDef) {
        let e = self.expr(&def.value);
        let pointer_transfer =
            matches!(e.kind, ExprKind::Transfer(_)) && self.types.is_pointer(e.ty);
        match e.value {
            Some(value) if !pointer_transfer => {
                self.declare(&def.name, Sym::Const { value, ty: e.ty })
            }
            _ => {
                if pointer_transfer {
                    // Ref 2.2.2.2, p. 2-12: "Value can also be the pointer
                    // expression nil"; it lists "A type transfer function"
                    // among the terms of a const value but describes no
                    // other pointer constant, so a type transfer to a
                    // pointer type (bead domain-pascal-gqp) is not taken
                    // as a const value (kept as before the ruling; not
                    // settled by the reference).
                    self.error(
                        def.value.span,
                        "a pointer constant other than nil (ref 2.2.2.2, p. 2-12: a const value \
                         may be the pointer expression nil)",
                    );
                } else if !self.types.is_error(e.ty) {
                    self.error(def.value.span, "constant expression expected");
                }
                let ty = self.types.builtins.error;
                self.declare(
                    &def.name,
                    Sym::Const {
                        value: ConstValue::Int(0),
                        ty,
                    },
                );
            }
        }
    }

    fn routine_option_def(&mut self, def: &ast::RoutineOptionDef) {
        let mut opts = RoutineOptions::default();
        for o in &def.options {
            // ref 5.6.1 p. 5-22: extern, forward, internal "cannot appear in
            // a routine_option declaration part".
            if matches!(o.name.as_str(), "extern" | "forward" | "internal") {
                self.error(
                    o.span,
                    format!(
                        "`{}` cannot appear in a routine_option declaration (ref 5.6.1)",
                        o.name
                    ),
                );
                continue;
            }
            self.apply_option(&mut opts, o);
        }
        self.declare(&def.name, Sym::Options(opts));
    }

    /// Add option `o` (predeclared or user-defined) to `opts`.
    fn apply_option(&mut self, opts: &mut RoutineOptions, o: &ast::Ident) -> bool {
        if opts.set(&o.name) {
            return true;
        }
        match self.lookup(&o.name) {
            Some(Sym::Options(user)) => {
                let u = *user;
                merge_options(opts, &u);
                true
            }
            _ => {
                self.error(o.span, format!("unknown routine option `{}`", o.name));
                false
            }
        }
    }

    // -----------------------------------------------------------------
    // Types
    // -----------------------------------------------------------------

    fn resolve_pending_pointers(&mut self) {
        let pending = std::mem::take(&mut self.pending_pointers);
        for p in pending {
            match self.lookup(&p.name) {
                Some(Sym::Type(t)) => {
                    let t = *t;
                    self.types.set_kind(p.ptr, TypeKind::Pointer { target: t });
                }
                _ => {
                    self.error(p.span, format!("undefined type `{}`", p.name));
                    let e = self.types.builtins.error;
                    self.types.set_kind(p.ptr, TypeKind::Pointer { target: e });
                }
            }
        }
    }

    fn named_type(&mut self, id: &ast::Ident) -> TypeId {
        match self.lookup(&id.name) {
            Some(Sym::Type(t)) if self.oversize.contains(t) => {
                self.unsupported(
                    id.span,
                    "a type with a size attribute larger than its own storage (`[long] \
                     boolean`; ref 3.15.5, p. 3-61: the compiler \"uses all of the bits in the \
                     larger object to represent the value\")",
                );
                self.types.builtins.error
            }
            Some(Sym::Type(t)) => *t,
            Some(_) => {
                self.error(id.span, format!("`{}` is not a type", id.name));
                self.types.builtins.error
            }
            None => {
                self.error(id.span, format!("undefined type `{}`", id.name));
                self.types.builtins.error
            }
        }
    }

    fn type_expr(&mut self, t: &ast::TypeExpr) -> TypeId {
        use ast::TypeKind as T;
        let err = self.types.builtins.error;
        match &t.kind {
            T::Named(id) => self.named_type(id),
            T::Subrange { lo, hi } => {
                let hi = match hi {
                    ast::Bound::Expr(e) => e,
                    // The size of an initialised array ([`Self::open_length`]).
                    ast::Bound::Star(s) => {
                        let Some(n) = self.open_len.take() else {
                            self.unsupported(*s, "an open array bound `*` without an initial value");
                            return err;
                        };
                        let Some(l) = self.const_int(lo) else {
                            return err;
                        };
                        return self.new_type(TypeKind::Subrange {
                            base: if l >= -32768 && l + n - 1 <= 32767 {
                                self.types.builtins.integer16
                            } else {
                                self.types.builtins.integer32
                            },
                            lo: l,
                            hi: l + n - 1,
                        });
                    }
                };
                self.subrange(lo, hi, t.span)
            }
            T::Enum(ids) => {
                let consts: Vec<String> = ids.iter().map(|i| i.name.clone()).collect();
                let ty = self.new_type(TypeKind::Enum { consts });
                for (ord, id) in ids.iter().enumerate() {
                    self.declare(
                        id,
                        Sym::Const {
                            value: ConstValue::Enum {
                                ty,
                                ord: ord as i64,
                            },
                            ty,
                        },
                    );
                }
                ty
            }
            T::Array {
                packed,
                indices,
                elem,
            } => {
                let mut elem_ty = self.type_expr(elem);
                if let Some(a) = self.types.attrs(elem_ty).align {
                    // Under Apollo's 1988-10 rule a raised record's stride
                    // pads it (`TypeTable::stride`).
                    if self.types.stride(elem_ty) % a != 0 {
                        // Elements are contiguous (ref 3.15.6.2 p. 3-66);
                        // whether an over-aligned element is padded is not
                        // stated.
                        self.unsupported(
                            elem.span,
                            "an array of elements aligned on more than their size (ref 3.15.6.2)",
                        );
                        return err;
                    }
                }
                let mut index_tys = Vec::new();
                for ix in indices {
                    let it = self.type_expr(ix);
                    if !self.types.is_ordinal(it) && !self.types.is_error(it) {
                        self.error(ix.span, "array index type must be an ordinal type");
                    }
                    index_tys.push(it);
                }
                for it in index_tys.into_iter().rev() {
                    if *packed {
                        // ref 3.11.4.2 Table 3-5 p. 3-47
                        // ([`TypeTable::packed_array_elem`]); each dimension
                        // of `packed array[i, j]` is a packed array.
                        match self.types.packed_array_elem(elem_ty) {
                            Ok(PackedElem::Unpacked | PackedElem::Bits(_)) => {}
                            Ok(PackedElem::Byte) => elem_ty = self.types.sized(elem_ty, 8),
                            Err(what) => {
                                self.unsupported(t.span, &what);
                                return err;
                            }
                        }
                    }
                    elem_ty = self.new_type(TypeKind::Array {
                        index: it,
                        elem: elem_ty,
                        packed: *packed,
                    });
                }
                self.check_size(elem_ty, t.span)
            }
            T::Record {
                form,
                fields,
                variant,
            } => {
                let natural = match form {
                    // ref 3.10.7: the packing rules do not depend on the
                    // alignment environment (Table 3-3 states no other).
                    ast::RecordForm::Packed => {
                        let r = self.record(fields, variant.as_deref(), true, false);
                        return self.check_size(r, t.span);
                    }
                    // ref 3.10.6 p. 3-33: an aligned record is laid out by
                    // the natural rules "regardless of the alignment
                    // environment".
                    ast::RecordForm::Aligned => true,
                    // ref 3.10.6 p. 3-34: unaligned records always use the
                    // word alignment rules, which are also the default.
                    ast::RecordForm::Unaligned => false,
                    // ref 4.7 p. 4-57: the environment's rules.
                    ast::RecordForm::Plain => self.natural,
                };
                let r = self.record(fields, variant.as_deref(), false, natural);
                self.check_size(r, t.span)
            }
            T::Set { elem, .. } => {
                // ref 3.9.1 NOTE p. 3-15: `packed` does not change a set.
                let e = self.type_expr(elem);
                if self.types.is_error(e) {
                    return err;
                }
                match self.types.ordinal_range(e) {
                    // ref 3.9.1 p. 3-15: an integer subrange base must not
                    // start below 0 nor end above 1023; 3.9.3 p. 3-16: at
                    // most 1024 elements, ordinals 0..1023.
                    Some((lo, hi)) if lo >= 0 && hi <= 1023 => {
                        self.new_type(TypeKind::Set { elem: e })
                    }
                    Some(_) => {
                        self.error(
                            elem.span,
                            "set base type must have ordinals in 0..1023 (ref 3.9.1, 3.9.3)",
                        );
                        err
                    }
                    None => {
                        self.error(elem.span, "set base type must be an ordinal type");
                        err
                    }
                }
            }
            // "The base_type can be any type except a pointer, file, or text
            // type" (ref 3.12, p. 3-48).  Best effort (owner's rule for
            // `text`, 2026-12-11; bead domain-pascal-ra1ie): records only,
            // what SR10.2 /etc/audit/audit_daemon has.
            T::File { packed, elem } => {
                let e = self.type_expr(elem);
                if self.types.is_error(e) {
                    err
                } else if *packed {
                    self.unsupported(t.span, "a packed file type");
                    err
                } else if !matches!(self.types.kind(self.types.canon(e)), TypeKind::Record(_)) {
                    self.unsupported(t.span, "a file of a type other than a record");
                    err
                } else {
                    self.new_type(TypeKind::File { elem: e })
                }
            }
            T::Varying { max, elem } => {
                let e = self.type_expr(elem);
                if !self.types.is_char(e) && !self.types.is_error(e) {
                    self.error(elem.span, "varying arrays must be of char (ref 3.11.2)");
                }
                let m = self.const_int(max).unwrap_or(1);
                if !(1..=65535).contains(&m) {
                    self.error(max.span, "varying length out of range");
                    return err;
                }
                self.new_type(TypeKind::Varying {
                    max: m as u32,
                    elem: e,
                })
            }
            T::Pointer(inner) => {
                if let T::Named(id) = &inner.kind {
                    match self.lookup(&id.name) {
                        Some(Sym::Type(target)) => {
                            let target = *target;
                            return self.new_type(TypeKind::Pointer { target });
                        }
                        Some(_) => {
                            self.error(id.span, format!("`{}` is not a type", id.name));
                            return err;
                        }
                        None => {
                            // ref 3.13.1: the target may be declared later in
                            // the same type part.
                            let ptr = self.new_type(TypeKind::Pointer { target: err });
                            self.pending_pointers.push(PendingPointer {
                                ptr,
                                name: id.name.clone(),
                                span: id.span,
                            });
                            return ptr;
                        }
                    }
                }
                let target = self.type_expr(inner);
                self.new_type(TypeKind::Pointer { target })
            }
            T::RoutinePointer(sig) => {
                let s = self.signature(sig);
                self.new_type(TypeKind::RoutinePointer(Box::new(s)))
            }
            T::Attributed { attrs, ty } => {
                let a = self.attribute_list(attrs);
                let base = self.type_expr(ty);
                self.apply_attrs(base, a, t.span)
            }
        }
    }

    /// Resolve the attributes of a `[...]` list (ref 3.15, 3.16).
    fn attribute_list(&mut self, attrs: &[ast::Attribute]) -> Attrs {
        let mut out = Attrs::default();
        for a in attrs {
            self.attribute(a, &mut out);
        }
        out
    }

    /// Add attribute `a` to `out`.  Implemented: `volatile`, `atomic`,
    /// `device` with `read`/`write` (ref 3.15.1-3.15.3), `aligned(n)` and
    /// `natural` (3.15.6), and names from an attribute declaration part
    /// (3.16).  `address` (3.15.4) and the size attributes (3.15.5) are
    /// not supported yet.
    fn attribute(&mut self, a: &ast::Attribute, out: &mut Attrs) {
        let name = a.name.name.as_str();
        let no_args = |c: &mut Self| {
            if a.args.is_some() {
                c.error(a.span, format!("`{name}` takes no arguments (ref 3.15)"));
            }
        };
        match name {
            "volatile" => {
                no_args(self);
                out.volatile = true;
            }
            "atomic" => {
                no_args(self);
                out.atomic = true;
            }
            // ref 3.15.3 p. 3-59: `device(read)`, `device(write)`,
            // `device(read, write)` = `device(write, read)` = `device`.
            "device" => {
                let mut d = DeviceAccess {
                    read: true,
                    write: true,
                };
                if let Some(args) = &a.args {
                    let mut read = false;
                    let mut write = false;
                    for x in args {
                        match &x.kind {
                            ast::ExprKind::Name(i) if i.name == "read" => read = true,
                            ast::ExprKind::Name(i) if i.name == "write" => write = true,
                            _ => self.error(
                                x.span,
                                "a device attribute takes `read` and/or `write` (ref 3.15.3, p. 3-59)",
                            ),
                        }
                    }
                    d = DeviceAccess { read, write };
                }
                out.device = Some(d);
            }
            // ref 3.15.6.1 p. 3-63: "[aligned [(n)]] ... where n is the
            // number of low order zeros in the address ... If you omit a
            // value for n, then the compiler will default to a value of 0
            // (byte aligned)"; aligned(n) is 2**n-byte alignment, n up to
            // 4 (octaword).
            "aligned" => {
                let n = match &a.args {
                    None => Some(0),
                    Some(args) if args.len() == 1 => self.const_int(&args[0]),
                    Some(_) => {
                        self.error(
                            a.span,
                            "`aligned` takes one argument (ref 3.15.6.1, p. 3-63)",
                        );
                        None
                    }
                };
                match n {
                    Some(n @ 0..=2) => out.aligned = Some(1 << n),
                    Some(3..=4) => self.unsupported(
                        a.span,
                        "quadword and octaword alignment (`aligned(3)`, `aligned(4)`, ref 3.15.6.1)",
                    ),
                    Some(_) => self.error(
                        a.span,
                        "`aligned(n)` takes n from 0 to 4 (ref 3.15.6.1, p. 3-63)",
                    ),
                    None => {}
                }
                out.natural = false;
            }
            "natural" => {
                no_args(self);
                out.natural = true;
                out.aligned = None;
            }
            "address" => self.unsupported(a.span, "the `address` attribute (ref 3.15.4)"),
            // ref 3.15.5 p. 3-60: "[attribute-name [(n)]] typename ... If
            // (n) is missing, then the compiler uses a default value of 1";
            // bit 1 bit, byte 8, word 16, long 32, quad 64.
            "bit" | "quad" => {
                let what = match name {
                    "bit" => "the `bit` size attribute (bit arrays, ref 3.15.5 p. 3-62)",
                    _ => "the `quad` size attribute (ref 3.15.5)",
                };
                self.unsupported(a.span, what);
            }
            "byte" | "word" | "long" => {
                let unit: i64 = match name {
                    "byte" => 8,
                    "word" => 16,
                    _ => 32,
                };
                let n = match &a.args {
                    None => Some(1),
                    Some(args) if args.len() == 1 => self.const_int(&args[0]),
                    Some(_) => {
                        self.error(
                            a.span,
                            format!("`{name}` takes one argument (ref 3.15.5, p. 3-60)"),
                        );
                        None
                    }
                };
                let Some(n) = n else { return };
                let bits = n
                    .checked_mul(unit)
                    .filter(|b| (1..=i64::from(u32::MAX)).contains(b));
                let Some(bits) = bits.filter(|_| n >= 1) else {
                    self.error(
                        a.span,
                        format!("Size of {} bits is invalid for specified type (ref 3.15.5, p. 3-60; message 300, p. 9-40)", n.saturating_mul(unit)),
                    );
                    return;
                };
                let bits = bits as u32;
                // ref p. 9-40, message 298: "Argument to token attribute
                // conflicts with value already specified for this type"
                // (`int = [word, long] -32768..32767`).
                if out.size.is_some_and(|s| s.bits != bits) {
                    self.error(
                        a.span,
                        format!(
                            "Argument to `{name}` attribute conflicts with value already \
                             specified for this type (ref 3.15.5; message 298, p. 9-40)"
                        ),
                    );
                    return;
                }
                out.size = Some(SizeAttr { bits, span: a.span });
            }
            _ => match self.lookup(name) {
                Some(Sym::Attributes(x)) => {
                    let x = *x;
                    out.volatile |= x.volatile;
                    out.atomic |= x.atomic;
                    if x.device.is_some() {
                        out.device = x.device;
                    }
                    if x.aligned.is_some() || x.natural {
                        out.aligned = x.aligned;
                        out.natural = x.natural;
                    }
                    if let Some(sz) = x.size {
                        if out.size.is_some_and(|s| s.bits != sz.bits) {
                            self.error(
                                a.span,
                                format!(
                                    "Argument to `{name}` attribute conflicts with value \
                                     already specified for this type (ref 3.15.5; message 298, \
                                     p. 9-40)"
                                ),
                            );
                        } else {
                            out.size = Some(SizeAttr {
                                bits: sz.bits,
                                span: a.span,
                            });
                        }
                    }
                }
                _ => self.error(
                    a.span,
                    format!("`{name}` is not an attribute (ref 3.15, 3.16)"),
                ),
            },
        }
    }

    /// `name = attr, ...;` in an attribute declaration part (ref 3.16, p.
    /// 3-78).  The name may not be a predeclared attribute (ref Appendix
    /// B: "Illegal to redefine ... The name of a user-defined attribute
    /// list may not conflict with a predeclared attribute or option").
    fn attribute_def(&mut self, def: &ast::AttributeDef) {
        if PREDECLARED_ATTRIBUTES.contains(&def.name.name.as_str()) {
            self.error(
                def.name.span,
                format!(
                    "Illegal to redefine `{}`: a predeclared attribute (ref 3.16)",
                    def.name.name
                ),
            );
            return;
        }
        let a = self.attribute_list(&def.attrs);
        self.declare(&def.name, Sym::Attributes(a));
    }

    /// The type `base` with attributes `a` (ref 3.15).
    fn apply_attrs(&mut self, base: TypeId, a: Attrs, span: Span) -> TypeId {
        if self.types.is_error(base) {
            return base;
        }
        let mut base = base;
        if let Some(sz) = a.size {
            match self.sized(base, sz) {
                Some(t) => base = t,
                None => return self.types.builtins.error,
            }
        }
        let a = Attrs { size: None, ..a };
        if a == Attrs::default() {
            return base;
        }
        // ref 3.15.2 p. 3-57: "Atomic attributes can only be used with
        // scalar variables.  The scalar data types are integer, Boolean,
        // character, and enumerated."
        if a.atomic && !self.types.is_ordinal(base) {
            self.error(
                span,
                "`atomic` can only be used with scalar variables: integer, boolean, char, \
                 enumerated (ref 3.15.2, p. 3-57)",
            );
            return self.types.builtins.error;
        }
        let align = if a.natural {
            // ref 3.15.6.1 p. 3-63: `[NATURAL] integer32` "at least
            // longword aligned".
            Some(self.types.get(base).natural_align.max(1))
        } else {
            a.aligned
        };
        if let Some(al) = align {
            match self.types.kind(base) {
                TypeKind::Set { .. } | TypeKind::Varying { .. } => {
                    self.unsupported(
                        span,
                        "an alignment attribute on a set or varying string type (alignment of                          these not stated, ref 3.15.6)",
                    );
                    return self.types.builtins.error;
                }
                TypeKind::Array { .. } if al > 2 => {
                    self.unsupported(
                        span,
                        "an array type aligned on more than a word (ref 3.15.6: its element                          layout is not stated)",
                    );
                    return self.types.builtins.error;
                }
                _ => {}
            }
        }
        self.types.attributed(
            base,
            TypeAttrs {
                volatile: a.volatile,
                atomic: a.atomic,
                device: a.device,
                align,
                size_bits: None,
            },
        )
    }

    /// `base` with size attribute `sz` (ref 3.15.5, pp. 3-60..3-62), or
    /// `None` after a diagnostic.  The rules (p. 3-61): "Every data type
    /// has a minimum size.  A size attribute must specify at least the
    /// number of bits required for the type to which it is applied.  A
    /// size attribute can specify a number of bits greater than the
    /// minimum for integer, boolean, and set data types."  The minimum is
    /// Table 3-7 (p. 3-61): integer16 16 bits, integer32 32, single/real
    /// 32, double 64, boolean 8, char 8, enumerated 16, a subrange the
    /// "Number of bits needed to store subrange".  Fewer bits, or more for
    /// another type, is message 300 (p. 9-40): "Size of token1 bits is
    /// invalid for specified type" (`bad : [byte] number`, number =
    /// integer32).
    ///
    /// Implemented: a size equal to the type's own storage (no change, as
    /// `[long] integer32`), and `[byte]` on an integer subrange that needs
    /// at most 8 bits (`[byte] 0..255`, `[byte] -128..127`: one byte,
    /// [`crate::types::TypeTable::sized`]; p. 3-62: "[byte] 0..255
    /// corresponds to the unsigned char data type in Domain/C"), and
    /// `[byte]` on a set of at most 8 elements (`[byte] set of 0..7`, a
    /// one-byte set, member k at bit k: the owner's ruling,
    /// reference-clarifications "A size attribute on a set type"; a
    /// set's minimum is the bits its range needs, ordinals 0..hi).  Not
    /// supported yet: a size larger than the type's storage (`[long]
    /// integer16`, `[long] boolean`, `[long] set of 0..7`, p. 3-60 and
    /// 7.5.1 p. 7-15, whose values the compiler then represents "using
    /// all of the bits"), a size between a byte and a set's storage
    /// (`[byte(3)] set of 0..17`), a size attribute on a type without a
    /// Table 3-7 minimum (pointers, structured types), on a subrange of an enumeration,
    /// boolean or char (an enumeration's minimum is 16 bits, a subrange's
    /// its bits: which applies is not stated), and a second, different
    /// size on a type that has one (p. 9-40, message 299: a warning, the
    /// size that results not stated).
    fn sized(&mut self, base: TypeId, sz: SizeAttr) -> Option<TypeId> {
        let span = sz.span;
        let bits = sz.bits;
        let info = self.types.get(base);
        if let Some(old) = info.attrs.size_bits {
            if old == bits {
                return Some(base);
            }
            self.unsupported(
                span,
                "a size attribute on a type that has another (message 299, p. 9-40: a warning; \
                 the size that results is not stated)",
            );
            return None;
        }
        let default = info.size;
        let (min, may_grow) = match self.types.kind(base).clone() {
            TypeKind::Integer16 => (16, true),
            TypeKind::Integer32 => (32, true),
            TypeKind::Integer64 => (64, false),
            TypeKind::Real { size } => (8 * size, false),
            TypeKind::Boolean => (8, true),
            TypeKind::Char => (8, false),
            TypeKind::Enum { .. } => (16, false),
            TypeKind::Subrange { base: host, lo, hi }
                if matches!(
                    self.types.kind(host),
                    TypeKind::Integer16 | TypeKind::Integer32
                ) =>
            {
                (crate::types::TypeTable::subrange_bits(lo, hi), true)
            }
            TypeKind::Subrange { .. } => {
                self.unsupported(
                    span,
                    "a size attribute on a subrange of char, boolean or an enumeration (ref \
                     3.15.5 Table 3-7: its minimum is not settled)",
                );
                return None;
            }
            // Table 3-7 lists no minimum for sets; the owner's ruling
            // (reference-clarifications, "A size attribute on a set type",
            // 2026-10-16): the minimum is the bits the set's range needs,
            // one per ordinal 0..hi (3.9.3: the set is a bit string
            // indexed by ordinal), and `[byte] set of 0..7` is a 1-byte
            // set, element k at bit k.  "The compiler uses all of the
            // bits" of a larger size (p. 3-61), so a set of fewer than 8
            // elements may be `[byte]` too.  Sizes other than one byte or
            // the set's own storage are refused below.
            TypeKind::Set { elem } => {
                let hi = self
                    .types
                    .ordinal_range(elem)
                    .map_or(0, |(_, hi)| hi.max(0));
                ((hi + 1).min(u32::MAX as i64) as u32, true)
            }
            // A packed record: the bits its fields occupy (ref 3.10.7
            // Table 3-3), so that one of at most 8 bits takes `[byte]` and
            // is a one-byte object, although 3.10.7 (p. 3-35) gives a
            // packed record a minimum size of 16 bits: the 53C90's
            // one-byte registers in the SAU9 SCSI driver are copied as
            // one byte into 2-byte locals (SCSI_$C90_INT 0x3C4A57A4
            // `move.b (16,A0),(-72,A6)`, then 0x3C4A57B0 `move.w
            // (-68,A6),D1; btst #8,D1` on the local).  Whether p. 3-61's
            // "the number of bits required for the type" is the fields'
            // bits or the 16-bit minimum is an owner question
            // (reference-clarifications 52; Uncertain; bead
            // domain-pascal-7kpw).
            TypeKind::Record(rec) if rec.packed => (packed_record_bits(&rec).max(1), true),
            _ => {
                self.unsupported(
                    span,
                    "a size attribute on a type that Table 3-7 (ref 3.15.5, p. 3-61) gives no \
                     minimum size",
                );
                return None;
            }
        };
        if bits < min || (bits > min && !may_grow) {
            self.error(
                span,
                format!(
                    "Size of {bits} bits is invalid for specified type (ref 3.15.5 Table 3-7, \
                     p. 3-61; message 300, p. 9-40)"
                ),
            );
            return None;
        }
        let bytes = bits / 8;
        // `[long] 0..16`: DOMAIN C 6.9's instruction scheduler keeps its
        // stacks' depths so (isc_to_lir, cc.a88k 0x209746 `addq.l
        // #1,0x48110C`, then 0x20975E `move.w 0x48110E,D0; lsl.w #2,D0`,
        // an index of a small type; bead domain-pascal-tjic).
        if let (TypeKind::Subrange { lo, hi, .. }, 32, true) =
            (self.types.kind(base).clone(), bits, bytes > default)
        {
            return Some(self.types.long_subrange(base, lo, hi));
        }
        // A type definition of such a size (Apollo's own
        // /sys/ins/gsr_types.ins.pas line 161, `gsr_$l_bool_t = [LONG]
        // BOOLEAN;  { 32-bit boolean type }`, which nothing in the inserts
        // uses): accepted, its uses refused ([`Self::named_type`]); ref
        // 3.15.5 p. 3-61 allows a larger size for integer, boolean and set
        // types, and 7.5.1 p. 7-15 gives `bool4 = [long] boolean`.
        if self.oversize_def && bits % 8 == 0 && bytes > default && bits <= 32 {
            let t = self.types.oversized(base, bits);
            self.oversize.push(t);
            return Some(t);
        }
        if bits % 8 != 0 || bytes > default {
            self.unsupported(
                span,
                "a size attribute larger than the type's own storage (ref 3.15.5: the compiler \
                 \"uses all of the bits in the larger object to represent the value\")",
            );
            return None;
        }
        if bytes < default && bytes != 1 {
            // Every integer subrange that needs 9..16 bits is a word
            // already (`TypeTable::layout_of`).
            self.unsupported(span, "this size attribute");
            return None;
        }
        Some(self.types.sized(base, bits))
    }

    /// Reject a type larger than [`MAX_OBJECT_SIZE`].
    fn check_size(&mut self, ty: TypeId, span: Span) -> TypeId {
        if self.types.size(ty) > MAX_OBJECT_SIZE {
            self.error(span, "type is too large");
            return self.types.builtins.error;
        }
        ty
    }

    fn subrange(&mut self, lo: &ast::Expr, hi: &ast::Expr, span: Span) -> TypeId {
        let err = self.types.builtins.error;
        let l = self.expr(lo);
        let h = self.expr(hi);
        let (Some(lv), Some(hv)) = (l.value.clone(), h.value.clone()) else {
            if !self.types.is_error(l.ty) && !self.types.is_error(h.ty) {
                self.error(span, "subrange bounds must be constants");
            }
            return err;
        };
        let (Some(lb), Some(hb)) = (self.types.ordinal_base(l.ty), self.types.ordinal_base(h.ty))
        else {
            self.error(span, "subrange bounds must be ordinal");
            return err;
        };
        let (lo_o, hi_o) = (lv.ordinal().unwrap_or(0), hv.ordinal().unwrap_or(0));
        let int = self.types.is_integer(lb) && self.types.is_integer(hb);
        if !int && lb != hb {
            self.error(span, "subrange bounds have different types");
            return err;
        }
        if lo_o > hi_o {
            self.error(span, "subrange lower bound exceeds upper bound");
            return err;
        }
        let base = if int {
            // ref 3.8 p. 3-14: `13..19` is a "Subrange of INTEGER" (16
            // bits); 3.4 p. 3-10: "When you have an unsigned subrange that is
            // large enough to require 31 bits, the compiler allocates 32
            // bits."  An unsigned subrange with an upper bound in
            // 32768..65535 (e.g. 0..65535) gets an integer32 host here,
            // because its values do not fit integer16, but is *stored* in
            // 16 bits (5.3.4.1 p. 5-13; see `TypeTable::layout_of`).
            if lo_o >= -32768 && hi_o <= 32767 {
                self.types.builtins.integer16
            } else if lo_o >= i32::MIN as i64 && hi_o <= u32::MAX as i64 {
                self.types.builtins.integer32
            } else {
                // dpc's integer64 (not in the reference).
                self.types.builtins.integer64
            }
        } else {
            lb
        };
        self.new_type(TypeKind::Subrange {
            base,
            lo: lo_o,
            hi: hi_o,
        })
    }

    /// Lay out a record in the default word-alignment environment (ref
    /// 3.10.5.5 p. 3-26), or a packed record (ref 3.10.7; offsets in bits,
    /// see [`TypeTable::layout_packed_fields`]).
    fn record(
        &mut self,
        fields: &[ast::FieldDecl],
        variant: Option<&ast::VariantPart>,
        packed: bool,
        natural: bool,
    ) -> TypeId {
        let mut seen = HashSet::new();
        let mut fixed = self.field_list(fields, &mut seen);
        let mode = Layout { packed, natural };
        let end = self.lay_out(&mut fixed, 0, mode);
        let variant = variant.map(|v| Box::new(self.variant_part(v, end, &mut seen, mode)));
        self.new_type(TypeKind::Record(RecordType {
            fields: fixed,
            variant,
            packed,
            natural,
        }))
    }

    /// Lay out `fields` from `start`: a byte offset, or for a packed
    /// record a bit offset.  Returns the end in the same unit.
    fn lay_out(&mut self, fields: &mut [Field], start: u32, mode: Layout) -> u32 {
        if !mode.packed {
            if mode.natural {
                // Under the natural rules an array is aligned as its element
                // (reference-clarifications 28: ref 3.10.5.2 gives simple
                // types and records only; /lib/swtlib's
                // rgyc_cache, built so, allocates 16#17C0 bytes at 0x1CDAC,
                // 0x17BE by the word rules, Reported by ../source; bead
                // domain-pascal-6pf55), and a set of one word as a word (its
                // size and its unit agree).  Not settled, refused: a longer set, a
                // varying string, and an array of bytes on an odd address,
                // where the word rules' alignment would give another offset.
                let end = self.types.layout_fields(fields, start, true);
                let unsettled = |f: &&Field| {
                    self.types.attrs(f.ty).align.is_none()
                        && match self.types.kind(f.ty) {
                            TypeKind::Set { .. } => self.types.size(f.ty) > 2,
                            TypeKind::Varying { .. } => true,
                            TypeKind::Array { .. } => f.offset % 2 == 1 && self.types.size(f.ty) > 1,
                            _ => false,
                        }
                };
                if let Some(span) = fields.iter().find(unsettled).map(|f| f.span) {
                    self.unsupported(
                        span,
                        "a set of more than a word, a varying field, or an array of bytes on an odd address, laid out \
                         by the natural alignment rules (its natural alignment is not stated, ref \
                         3.10.5.2)",
                    );
                    for f in fields.iter_mut() {
                        f.ty = self.types.builtins.error;
                    }
                    return start;
                }
                return end;
            }
            return self.types.layout_fields(fields, start, mode.natural);
        }
        // An alignment attribute on a packed record's field: accepted
        // where it agrees with the field's alignment by Table 3-3 (ref
        // 3.10.7 p. 3-36): word for a word-aligned field
        // (`cal_$timezone_rec_t`'s `drift: [aligned(1)] time_$clock_t`,
        // cal.ins.pas), byte for a byte-aligned one.  What it does
        // otherwise is not stated.  `aligned(0)` on a word-aligned field
        // is accepted too: under the MC68020 modes it puts the field at
        // the next free byte (`layout_packed_fields`; bead
        // domain-pascal-meel), elsewhere Table 3-3 places it.
        for (i, f) in fields.iter().enumerate() {
            let Some(a) = self.types.attrs(f.ty).align else {
                continue;
            };
            let agrees = match self.types.packed_field_bits(f.ty) {
                Ok((_, crate::types::PackAlign::Word)) => a <= 2,
                Ok((_, crate::types::PackAlign::Byte)) => a == 1,
                _ => false,
            };
            if !agrees {
                let span = fields[i].span;
                self.unsupported(
                    span,
                    "an alignment attribute on a packed record's field that differs from its                      packed alignment (ref 3.10.7 Table 3-3)",
                );
                for f in fields.iter_mut() {
                    f.ty = self.types.builtins.error;
                }
                return start;
            }
        }
        match self.types.layout_packed_fields(fields, start) {
            Ok(end) => end,
            Err((i, what)) => {
                let span = fields[i].span;
                self.unsupported(span, &what);
                for f in fields.iter_mut() {
                    f.ty = self.types.builtins.error;
                }
                start
            }
        }
    }

    fn field_list(&mut self, fields: &[ast::FieldDecl], seen: &mut HashSet<String>) -> Vec<Field> {
        let mut out = Vec::new();
        for fd in fields {
            let ty = self.type_expr(&fd.ty);
            for n in &fd.names {
                if !seen.insert(n.name.clone()) {
                    self.error(n.span, format!("duplicate field `{}`", n.name));
                }
                out.push(Field {
                    name: n.name.clone(),
                    ty,
                    offset: 0,
                    span: n.span,
                    bits: None,
                });
            }
        }
        out
    }

    /// A variant part starting at offset `start` (ref 3.10.2 p. 3-19).
    /// Every arm overlays the others, starting where the tag ends.
    fn variant_part(
        &mut self,
        v: &ast::VariantPart,
        start: u32,
        seen: &mut HashSet<String>,
        mode: Layout,
    ) -> VariantPart {
        let tag_type = self.named_type(&v.tag_type);
        if !self.types.is_ordinal(tag_type) && !self.types.is_error(tag_type) {
            self.error(v.tag_type.span, "variant tag type must be ordinal");
        }
        let mut arm_start = start;
        let tag = v.tag.as_ref().map(|t| {
            if !seen.insert(t.name.clone()) {
                self.errors.push(Diagnostic::error(
                    t.span,
                    format!("duplicate field `{}`", t.name),
                ));
            }
            let mut f = vec![Field {
                name: t.name.clone(),
                ty: tag_type,
                offset: 0,
                span: t.span,
                bits: None,
            }];
            arm_start = self.lay_out(&mut f, start, mode);
            f.pop().unwrap()
        });
        let mut arms = Vec::new();
        let mut given = HashSet::new();
        for arm in &v.arms {
            let mut labels = Vec::new();
            for l in &arm.labels {
                let e = self.expr(l);
                match e.value.as_ref().and_then(|v| v.ordinal()) {
                    Some(o) => {
                        if !self.ordinal_compatible(e.ty, tag_type) {
                            self.error(l.span, "variant label does not match the tag type");
                        }
                        // Message 46 (p. 9-11) refuses a repeated constant in
                        // a case statement; nothing is said of a variant
                        // part (ref 3.10.2), so this is a warning (bead
                        // domain-pascal-fvc).
                        if !given.insert(o) {
                            self.warnings.push(Diagnostic::warning(
                                l.span,
                                "this variant label has already been given in the variant part",
                            ));
                        }
                        labels.push(o);
                    }
                    None => {
                        if !self.types.is_error(e.ty) {
                            self.error(l.span, "variant label must be an ordinal constant");
                        }
                    }
                }
            }
            let mut fields = self.field_list(&arm.fields, seen);
            let end = self.lay_out(&mut fields, arm_start, mode);
            let variant = arm
                .variant
                .as_deref()
                .map(|sub| Box::new(self.variant_part(sub, end, seen, mode)));
            arms.push(VariantArm {
                labels,
                fields,
                variant,
            });
        }
        VariantPart {
            tag,
            tag_type,
            arms,
        }
    }

    /// A routine parameter (ref 5.4, p. 5-14): a routine pointer of the
    /// parameter's signature, passed by address as an `in` parameter, the
    /// address of a cell holding the routine's address; the callee calls
    /// through two loads (Reported by ../source: SR10.2 /com/ios_test,
    /// v2055, itestm's `do_sw_dup_repl(function f(...): ios_$id_t)` called
    /// with ios_$dup: the caller `pea (-12,A5)`, ios_$dup's extern cell,
    /// the callee `movea.l (8,A6),A0; movea.l (A0),A1; jsr (A1)`; the only
    /// routine parameter in /com).  Not a routine parameter: the DOMAIN C
    /// compiler's cc_walk_it argument (`move.l #routine,-(SP)`, a routine
    /// pointer by value) and the kernel's DIR 0xE4C310 `pea
    /// (0xe4c9e4,PC)` (the empty string's zero-length cell, ../source).
    /// `small_by_value`: the routine around it is `val_param`, so the
    /// pointer goes by value as any `in` scalar does (Table 5-1): the
    /// DOMAIN C compiler's SPOS_$APPLY_OVER_SOURCE_FILES, cc.m68k 6.9
    /// 0x072CF2 `movea.l (8,A6),A1; jsr (A1)`, its caller `pea` of the
    /// trampoline.  That it is declared so is an inference (bead
    /// domain-pascal-sr0t).
    /// Best effort (bead domain-pascal-iieb).
    fn routine_param(&mut self, sig: &ast::RoutineSig, small_by_value: bool, span: Span) -> (TypeId, conv::ParamConv) {
        if let Err(d) = dpc_syntax::diag::best_effort(Diagnostic::error(
            span,
            "a routine parameter (ref 5.4; the address of a cell holding the routine, one site) \
             is not supported yet",
        )) {
            self.errors.push(d);
        }
        let s = self.signature(sig);
        let t = self.new_type(TypeKind::RoutinePointer(Box::new(s)));
        self.routine_param_types.insert(t);
        let c = conv::param_conv(
            ParamMode::In,
            false,
            t,
            small_by_value,
            false,
            &self.types,
            self.target,
        );
        (t, c)
    }

    fn signature(&mut self, sig: &ast::RoutineSig) -> Signature {
        let options = self.signature_options(sig);
        let mut params = Vec::new();
        let mut arg_bytes = 0u32;
        for p in sig.params.iter().flatten() {
            match p {
                ast::Param::Data {
                    mode,
                    names,
                    univ,
                    ty,
                    ..
                } => {
                    let t = self.param_type(ty);
                    for _ in names {
                        // ref 5.2 Table 5-1, with the type's options, as for
                        // a routine heading.
                        let conv = conv::param_conv(
                            *mode,
                            *univ,
                            t,
                            options.small_by_value(),
                            options.c_param,
                            &self.types,
                            self.target,
                        );
                        arg_bytes = arg_bytes.saturating_add(conv.slot_size);
                        params.push(SigParam {
                            mode: *mode,
                            univ: *univ,
                            ty: t,
                            conv,
                        });
                    }
                }
                ast::Param::Routine { sig: rs, span } => {
                    let (t, conv) = self.routine_param(rs, options.small_by_value(), *span);
                    arg_bytes = arg_bytes.saturating_add(conv.slot_size);
                    params.push(SigParam {
                        mode: ParamMode::Value,
                        univ: false,
                        ty: t,
                        conv,
                    });
                }
            }
        }
        let result = sig.result.as_ref().map(|r| self.type_expr(r));
        let arg_pad = round_up(arg_bytes, self.target.arg_area_align()) - arg_bytes;
        let result_reg = result
            .filter(|_| self.target.native_record_results() || self.target.fp_arg_registers() > 0)
            .and_then(|t| conv::result_reg(t, &options, &self.types, self.target).ok());
        Signature {
            params,
            result,
            options,
            arg_pad,
            result_reg,
        }
    }

    /// The options of a routine pointer type (ref p. 4-146, checked in the
    /// PDF: `pptr : ^Procedure(...); EXTERN;`).  The reference documents
    /// two rules for them, both in Appendix B: message 181, "INTERNAL
    /// option is illegal for PROCEDURE^ or FUNCTION^ types", and message
    /// 182, "Incompatible VAL_PARAM options ... The type declaration did
    /// not specify val_param, but the function heading did".  So
    /// `val_param` on the type decides the convention of calls through it
    /// (Table 5-1), which the image needs: its driver dispatches push
    /// small values by value (MAC_OS_$OPEN 0xE0B3E4 `move.w (0x30,A3),-(SP)`
    /// before `jsr (A1)`; KBD_$RCV 0xE1CE56 `move.b D0,-(SP)` before `jsr
    /// (A0)`; codegen-patterns 1.6).  `d0_return` has the caller read a
    /// pointer result from D0 (ref 5.5.10, p. 5-20; the DOMAIN C compiler's
    /// PDS_$CREATE_SYMBOLS_SECTIONS, cc.a88k 0x72A34 `jsr (A0); addq.w
    /// #4,SP; move.l D0,(1054,A2)`; bead domain-pascal-tm13t).  The other
    /// `nosave` has the caller keep nothing in D2-D7/A2-A4 across the call
    /// and save them for its own caller (ref 5.5.8, p. 5-19; SR10.2
    /// /lib/pmlib run_db_fh 0x1EE9A and call_fh_cond 0x1F438, `movem.l
    /// D2-D7/A2-A4,-(SP)` and all in the frame across the `jsr (A0)` at
    /// 0x1EEC8, 0x1F4DC; bead domain-pascal-pkr4n).  The other
    /// options but `extern`, which has no effect, are refused: what
    /// `forward` means on a type is not stated, and no call through a
    /// pointer shows the effect of `a0_return`, `c_param`, `variable`,
    /// `abnormal` or `noreturn`.
    fn signature_options(&mut self, sig: &ast::RoutineSig) -> RoutineOptions {
        let mut opts = RoutineOptions::default();
        for o in &sig.options {
            let mut one = RoutineOptions::default();
            if !self.apply_option(&mut one, o) {
                continue;
            }
            if one.internal {
                self.error(
                    o.span,
                    "INTERNAL option is illegal for PROCEDURE^ or FUNCTION^ types (ref \
                     Appendix B, message 181)",
                );
                continue;
            }
            let known = RoutineOptions {
                val_param: one.val_param,
                d0_return: one.d0_return,
                // No effect: Apollo's own /sys/ins/prsvr.ins.pas writes it,
                // and a call through a pointer names no symbol (Reported by
                // ../source; bead domain-pascal-5vp90).
                extern_: one.extern_,
                nosave: one.nosave,
                ..RoutineOptions::default()
            };
            if one != known {
                // TODO(ref-question): what other options mean on a type
                // (docs/reference-clarifications.md, open question 19).
                self.unsupported(
                    o.span,
                    &format!(
                        "the routine option `{}` on a routine pointer type (only `val_param`, \
                         `d0_return`, `nosave` and `extern` are)",
                        o.name
                    ),
                );
                continue;
            }
            opts.val_param |= one.val_param;
            opts.d0_return |= one.d0_return;
            opts.nosave |= one.nosave;
        }
        // TODO(ref-question) (open question 20): 5.6.4 (p. 5-22) applies
        // default_routine_options to "every subsequent routine in that
        // module that does not specify a routine option"; whether a
        // routine pointer type counts as a routine is not stated.  The
        // convention of every call through such a type would depend on
        // it, so it is refused rather than guessed.
        if sig.options.is_empty() {
            if let Some(Sym::Options(d)) = self.lookup("default_routine_options") {
                if *d != RoutineOptions::default() {
                    self.unsupported(
                        sig.span,
                        "a routine pointer type without options under default_routine_options \
                         (whether the defaults apply to it, ref 5.6.4 p. 5-22, is not stated)",
                    );
                }
            }
        }
        opts
    }

    /// A parameter's type must be a type name (ref 5.1 p. 5-2: "you cannot
    /// specify an anonymous data type"), optionally preceded by attribute
    /// lists, `[aligned(1)] status_$t` (owner ruling, docs/reference-
    /// clarifications.md, "5.1 Attribute lists on parameter types"; Apollo's
    /// rws.ins.pas and error.ins.pas).  `[attrs] T` is the type a named
    /// `= [attrs] T` declaration would give (ref 3.15, p. 3-53: the list
    /// goes "immediately before the type"), so every attribute 3.15 allows
    /// on a type is accepted.  For an argument passed by reference the
    /// attributes describe the argument's object, which the callee may
    /// assume no more aligned than that (ref 3.15.6.8, p. 3-76).
    fn param_type(&mut self, ty: &ast::TypeExpr) -> TypeId {
        match &ty.kind {
            ast::TypeKind::Named(id) => self.named_type(id),
            ast::TypeKind::Attributed { ty: inner, .. } if Self::attributed_name(inner) => {
                self.type_expr(ty)
            }
            _ => {
                self.error(
                    ty.span,
                    "a parameter's type must be a type name (ref 5.1, p. 5-2)",
                );
                self.types.builtins.error
            }
        }
    }

    /// Whether `ty` is a type name, possibly after attribute lists.
    fn attributed_name(ty: &ast::TypeExpr) -> bool {
        match &ty.kind {
            ast::TypeKind::Named(_) => true,
            ast::TypeKind::Attributed { ty, .. } => Self::attributed_name(ty),
            _ => false,
        }
    }

    // -----------------------------------------------------------------
    // Variables
    // -----------------------------------------------------------------

    fn var_decl(
        &mut self,
        section: Option<&ast::SectionName>,
        vd: &ast::VarDecl,
        owner: Option<RoutineId>,
        vars_out: &mut Vec<VarId>,
    ) {
        self.open_len = self.open_length(vd);
        let ty = self.type_expr(&vd.ty);
        self.open_len = None;
        let kind = vd.alloc.map(|a| a.kind);
        let overlay = section.map(|s| match s {
            ast::SectionName::Ident(i) => i.name.clone(),
            ast::SectionName::Str(s, _) => s.clone(),
        });
        for name in &vd.names {
            let symbol = upper(&name.name);
            // `--size-class-layout`: a unit-level static outside an
            // overlay section without an initial value is allocated with
            // the others once the unit is complete, a frame local once
            // the routine's declarations are done.
            let mut count = None;
            let mut defer = false;
            let mut defer_big: Option<u32> = None;
            let data_section = match owner {
                Some(r) => self.routines[r.0 as usize].data_section.clone(),
                None => self.data_section.clone(),
            };
            let section = overlay.clone().unwrap_or(data_section);
            let mut kind = kind;
            if owner.is_none() && self.pre_defined.contains(&name.name) {
                // ref 7.2.3 p. 7-6, Method 3: `define x;` then
                // `x : extern T := v;` defines x here; so does any other
                // clause, or none, as a `define` after the declaration
                // does ([`Self::define_item`]; /sys/mgrs/hostent_ascii,
                // Reported by ../source, bead domain-pascal-d0kod).
                kind = Some(ast::AllocKind::Define);
            }
            let static_offset = match (kind, owner) {
                (Some(ast::AllocKind::Define | ast::AllocKind::Static), _) | (None, None) => {
                    let overlaid = overlay.is_some();
                    // Where the source states the stored order itself,
                    // without `--size-class-layout`: a variable of 8 bytes
                    // or more at a multiple of 8, when it has no initial
                    // value (Reported by ../source: /sys/dm/dm main `what`
                    // +80 after 76 bytes, `startup` +1120 for 1114;
                    // /usr/apollo/bin/crp +0xCF0 after +0xCEA; /com/pst's
                    // and /com/db eval's stored offsets).  With an initial
                    // value a record too (/sys/mgrs/global/tcp's entry
                    // vectors +88, +224; /sys/mgrs/dds +80, +216), an array
                    // at its own alignment (/com/db dump `tbl_mario` +0xC,
                    // dbcmds `cmd_table` after a word; /lib/dialoglib topam).
                    // An explicit `static` keeps its own (/sys/dm/dm
                    // dmlogin; bead domain-pascal-cfhn5), and so do Rev
                    // 8.89 (cc.m68k c_lex_pp's 16384 bytes at +11092) and the
                    // kernel's modules (bead domain-pascal-k4bhg).
                    // The compiler of early 1988 (`v2050`) aligns an array
                    // with an initial value too, but for a string of `char`
                    // (/etc/netmain `screens` +0x1528, log_anal `syndromes`
                    // +0x40; `what_string` +0x14FE, bead
                    // domain-pascal-p2wdt).
                    let early = self.compiler_revision.as_deref().is_some_and(|r| r.starts_with("v20"));
                    let own = match self.types.kind(self.types.canon(ty)) {
                        TypeKind::Array { elem, .. } => {
                            vd.init.is_some()
                                && (!early || matches!(self.types.kind(self.types.canon(*elem)), TypeKind::Char))
                        }
                        _ => false,
                    };
                    // One of 4 to 7 bytes starts at a multiple of 4
                    // (/etc/netmain get_data's 5-byte arrays +0x694, +0x69C,
                    // +0x6A4, box_pick's set `raw_regions` +0x2F50,
                    // `log_helps` +0x14EC; no unit against it).
                    let step = match self.types.size(ty) {
                        FRAME_BIG_SIZE.. => FRAME_BIG_ALIGN,
                        4.. => 4,
                        _ => 1,
                    };
                    // Nor the older compilers (/com/em3270, 1986, `params`
                    // +0x54; /com/lbr, 1987, `lib_name` +628; from April
                    // 1988 on: /etc/netmain get_data `rec_times` +272,
                    // `offsets` +328, bead domain-pascal-p2wdt; between
                    // them Uncertain), nor a table past what A5 reaches
                    // (/com/lst `avg`, 40000 bytes, +0x571C; /sys/alarm
                    // alarm_msg `msgs`, 61380, +0x2FFC; get_data's 150140
                    // at +2788).  An alignment attribute on the type
                    // stands (/sau7/salvol first_pass, whose +0x64 and
                    // +0x1476 no rule gives).
                    let dated = crate::dates::aligned_statics(self.compiler_date);
                    if self.user_mode()
                        && dated
                        && self.compiler_revision.as_deref() != Some("8.89")
                        && self.types.size(ty) <= A5_DATA_LIMIT
                        && self.types.get(ty).align_attr.is_none()
                        && !self.size_class_layout
                        && !overlaid
                        && owner.is_none()
                        && kind != Some(ast::AllocKind::Static)
                        && !own
                        && step > 1
                    {
                        self.alloc_bytes(&section, 0, step);
                    }
                    self.static_decl(&section, ty, overlaid, owner, name, &mut defer)
                }
                _ => 0,
            };
            let storage = match (kind, owner) {
                // ref 7.2 p. 7-3: extern "tells Pascal to not allocate the
                // variable".
                (Some(ast::AllocKind::Extern), _) => Storage::Extern { symbol },
                // define: "allocate the variable in a static data area and
                // make its name externally accessible".
                (Some(ast::AllocKind::Define), _) => Storage::Static {
                    offset: static_offset,
                    symbol,
                    global: true,
                    section,
                },
                // static: "allocate the variable in a static data area and
                // keep its name local".  A unit-level var without a clause
                // is in the unit's data area too (ref 5.7.1 p. 5-24); its
                // name is treated as local (TODO(ref-question): 7.2 does not
                // say whether it is exported).
                (Some(ast::AllocKind::Static), _) | (None, None) => Storage::Static {
                    offset: static_offset,
                    symbol,
                    global: false,
                    section,
                },
                (None, Some(_)) => {
                    if overlay.is_some() {
                        Storage::Static {
                            offset: self.alloc_static(&section, ty, false),
                            symbol,
                            global: false,
                            section,
                        }
                    } else if self.out_of_frame(ty) {
                        // A local beyond `link.w`'s reach: out of the frame,
                        // reached through a pointer slot of its own (the
                        // DOMAIN C compiler's ra_$collapse_conflict_graph,
                        // reported: cc.a88k 0x26AE56 `link.w A6,#-120;
                        // suba.l #0x40000,SP; movem.l ...; lea (32,SP),A0;
                        // move.l A0,(-106,A6)`).  Best effort (not
                        // byte-identical; bead domain-pascal-338r, domain-c's
                        // gap 40; no kernel site).
                        if let Err(d) = dpc_syntax::diag::best_effort(Diagnostic::error(
                            name.span,
                            "a local that takes the frame past 24 KB (out of it, through a pointer \
                             slot; no kernel site) is not supported yet",
                        )) {
                            self.errors.push(d);
                        }
                        // Under `--size-class-layout` the pointer slot comes
                        // after the size classes (Reported by ../source:
                        // SR10.2 /com/ld list_dir, PRISM 8.7(226), the slots
                        // at -0x4D2 and -0x4D6, after the byte class;
                        // [`Checker::place_local_classes`]).
                        let size = self.types.size(ty);
                        let slot = if self.size_class_layout {
                            0
                        } else {
                            self.alloc_local(self.types.builtins.univ_ptr)
                        };
                        let ctx = self.ctx.last_mut().expect("a local outside a routine");
                        let at = ctx.big_bytes;
                        if self.size_class_layout {
                            defer_big = Some(at);
                        } else {
                            ctx.big.push((slot, at));
                        }
                        ctx.big_bytes = round_up(at.saturating_add(size), 4);
                        Storage::OutOfFrame { slot }
                    } else if self.size_class_layout {
                        defer = true;
                        Storage::Frame { offset: 0 }
                    } else if let Some(depth) = self.count_only(&name.name, ty) {
                        count = Some(depth);
                        Storage::Frame { offset: 0 }
                    } else if self.size_class_frames {
                        defer = true;
                        Storage::Frame { offset: 0 }
                    } else {
                        Storage::Frame {
                            offset: self.alloc_local(ty),
                        }
                    }
                }
            };
            let frame_var = matches!(storage, Storage::Frame { .. } | Storage::OutOfFrame { .. });
            let id = self.add_var(Var {
                name: name.name.clone(),
                ty,
                storage,
                owner: if frame_var { owner } else { None },
                static_in: if frame_var { None } else { owner },
                init: None,
                span: name.span,
            });
            if let (true, Some(r)) = (frame_var, owner) {
                self.routines[r.0 as usize].frame_vars.push(id);
            }
            if let Some(depth) = count {
                self.ctx.last_mut().unwrap().count_vars.push((id, depth));
            }
            if let Some(at) = defer_big {
                self.ctx.last_mut().unwrap().big_deferred.push((id, at));
            }
            if defer {
                if frame_var {
                    self.ctx.last_mut().unwrap().deferred.push(id);
                } else if owner.is_some() {
                    self.deferred_routine_statics.push(id);
                } else {
                    self.deferred_statics.push(id);
                }
            }
            if let (Storage::Extern { .. }, Some(sec)) =
                (&self.vars[id.0 as usize].storage, &overlay)
            {
                self.extern_sections.insert(id.0, sec.clone());
            }
            if let Some(sec) = &overlay {
                self.overlay_decls.push((sec.clone(), id, name.span));
                if matches!(self.vars[id.0 as usize].storage, Storage::Static { .. }) {
                    self.overlay_allocs.push((sec.clone(), id));
                }
            }
            vars_out.push(id);
            // A variable is in scope in its own initial value, so
            // `addr(itself)` is its own address; a variable declared
            // later in the var part is not (owner's ruling,
            // docs/reference-clarifications.md "A variable's own address
            // in its initializer"; ../source network/network.pas
            // network_$rqst_done_ec).  Its type and storage are settled
            // above.
            self.declare(name, Sym::Var(id));
            let init = match &vd.init {
                None => None,
                Some(init) => {
                    if frame_var {
                        // ref 3.2.2 p. 3-4: a routine's variable can be
                        // initialised only if it is static.
                        self.error(
                            init.span(),
                            "a routine's variable can be initialised only if it is static (ref 3.2.2, p. 3-4)",
                        );
                        None
                    } else {
                        let mut stores = Vec::new();
                        // A variable an initial value names (`addr(v)`,
                        // ref 3.13.4) is a relocation in the data, not an
                        // access by the routine's body: keep it out of
                        // the routine's `static_refs`.
                        let refs = self
                            .ctx
                            .last()
                            .map(|c| (c.id, self.routines[c.id.0 as usize].static_refs.len()));
                        self.init(ty, 0, init, &mut stores);
                        if let Some((r, n)) = refs {
                            self.routines[r.0 as usize].static_refs.truncate(n);
                        }
                        Some(stores)
                    }
                }
            };
            self.vars[id.0 as usize].init = init;
        }
    }

    /// Once the unit is complete: every overlay section's members must
    /// have been allocated in declaration order, those not allocated (an
    /// `extern` never `define`d here) after all the others.  ref 3.14
    /// (p. 3-52) allocates the variables of a `var (section_name)` part
    /// "sequentially within the specified section", and another unit
    /// shares the section by position (7.2.4, Method 4, p. 7-7); but an
    /// `extern` member takes its slot only when a `define` allocates it
    /// (`define_item`, ref 7.2.2), so an `extern` before other members, or
    /// `define`s out of declaration order, would place the members
    /// elsewhere than another unit's view of the same declarations does.
    /// Whether an `extern` member reserves its slot at its declaration is
    /// an open question (docs/reference-clarifications.md, question 48);
    /// until it is ruled, such a unit is refused (bead domain-pascal-m15q).
    /// A `var (name)` naming one of the unit's own data sections is the
    /// unit's block, which no other unit shares: not checked.
    fn check_overlay_order(&mut self) {
        let decls = std::mem::take(&mut self.overlay_decls);
        let allocs = std::mem::take(&mut self.overlay_allocs);
        let own = |c: &Self, n: &str| {
            n == c.data_section || c.routines.iter().any(|r| r.data_section == n)
        };
        let mut done: Vec<&str> = Vec::new();
        for (sec, _, _) in &decls {
            if done.contains(&sec.as_str()) || own(self, sec) {
                continue;
            }
            done.push(sec);
            let decl: Vec<(VarId, Span)> = decls
                .iter()
                .filter(|(s, _, _)| s == sec)
                .map(|&(_, v, sp)| (v, sp))
                .collect();
            let alloc: Vec<VarId> = allocs
                .iter()
                .filter(|(s, _)| s == sec)
                .map(|&(_, v)| v)
                .collect();
            // The first member out of place; none, or only past the
            // allocated ones (an unallocated `extern` tail), is fine.
            let first = (0..decl.len()).find(|&i| alloc.get(i) != Some(&decl[i].0));
            if let Some(i) = first.filter(|&i| i < alloc.len()) {
                let (v, span) = decl[i];
                let name = self.vars[v.0 as usize].name.clone();
                self.unsupported(
                    span,
                    &format!(
                        "overlay section `{sec}` member `{name}` out of its slot in declaration \
                         order (an `extern` member takes no slot until a `define` allocates it, \
                         so another unit's view of the section would disagree; ref 3.14 p. 3-52, \
                         docs/reference-clarifications.md question 48)"
                    ),
                );
            }
        }
    }

    /// Once the unit is complete, every name in a define part must have
    /// been declared as a variable or a routine, and a defined routine
    /// must have its body in this unit.
    fn check_defines(&mut self) {
        let mut seen = HashSet::new();
        for (name, span, before) in std::mem::take(&mut self.defines) {
            if !seen.insert(name.clone()) {
                continue;
            }
            match self.lookup(&name).cloned() {
                None => self.error(
                    span,
                    format!("`{name}` is named in a define statement but never declared"),
                ),
                Some(Sym::Var(_)) => {}
                // ref 7.3.4 p. 7-11: "define exponent; -- Use a define
                // statement to tell the compiler that exponent is a global
                // symbol defined in module math2"; a routine with only an
                // `extern` heading here is not defined here.
                Some(Sym::Routine(r)) => {
                    if self.routines[r.0 as usize].body.is_none() {
                        self.error(
                            span,
                            format!(
                                "routine `{name}` is named in a define statement but has no body in this unit (ref 7.3.4, p. 7-11)"
                            ),
                        );
                    }
                }
                // Defined after the define part: `define_item` reported it.
                Some(_) if !before => {}
                Some(_) => self.error(span, format!("`{name}` cannot be defined")),
            }
        }
    }

    /// The number of elements the initial value of `x : array[lo..*] of T :=
    /// v` gives the array's first dimension (ref 3.11.1.5, p. 3-42: "The
    /// compiler defines the upper bound once it has counted the number of
    /// initializers"): a string's characters, or the values of a list, to
    /// the last one a key names.  `None`: no `*` there, or nothing to count.
    fn open_length(&mut self, vd: &ast::VarDecl) -> Option<i64> {
        let ast::TypeKind::Array { indices, .. } = &vd.ty.kind else {
            return None;
        };
        let ast::TypeKind::Subrange { lo, hi: ast::Bound::Star(_) } = &indices.first()?.kind else {
            return None;
        };
        // What is wrong with the value is reported where it is laid out.
        let reported = self.errors.len();
        let n = match vd.init.as_ref()? {
            ast::Init::Expr(e) => match self.expr(e).value {
                Some(ConstValue::Str(s)) => Some(s.len() as i64),
                Some(ConstValue::Char(_)) => Some(1),
                _ => None,
            },
            ast::Init::List { items, .. } => (|| {
                let l = self.const_int(lo)?;
                let (mut next, mut most) = (0, 0);
                for it in items {
                    next = match it {
                        ast::InitItem::Value(_) => next + 1,
                        ast::InitItem::Repeat { count, .. } => next + self.const_int(count.as_ref()?)?,
                        ast::InitItem::Keyed { key, key_hi: None, .. } => self.const_int(key)? - l + 1,
                        ast::InitItem::Keyed { key_hi: Some(ast::Bound::Expr(h)), .. } => self.const_int(h)? - l + 1,
                        _ => return None,
                    };
                    most = most.max(next);
                }
                Some(most)
            })(),
        };
        self.errors.truncate(reported);
        n.filter(|&n| n > 0)
    }

    /// `define x [:= v];` (ref 7.2.2, p. 7-5).
    fn define_item(&mut self, item: &ast::DefineItem) {
        let sym = self.lookup(&item.name.name).cloned();
        self.defines
            .push((item.name.name.clone(), item.name.span, sym.is_none()));
        let Some(sym) = sym else {
            // Method 3 (p. 7-6): the define comes first.
            self.pre_defined.insert(item.name.name.clone());
            if item.init.is_some() {
                self.error(
                    item.span,
                    "an initial value in `define` needs the variable declared first (ref 7.2.2)",
                );
            }
            return;
        };
        match sym {
            Sym::Var(v) => {
                let (ty, storage) = {
                    let var = &self.vars[v.0 as usize];
                    (var.ty, var.storage.clone())
                };
                // Allocated in the section of its `var (section_name)`
                // part, if it had one (ref 3.14, p. 3-52).
                let section = self
                    .extern_sections
                    .get(&v.0)
                    .cloned()
                    .unwrap_or_else(|| self.data_section.clone());
                let mut defer = false;
                let new = match storage {
                    Storage::Extern { symbol } => {
                        let overlay = self.extern_sections.contains_key(&v.0);
                        if overlay {
                            self.overlay_allocs.push((section.clone(), v));
                        }
                        // `--size-class-layout`: allocated with the
                        // unit's other statics, initial value or not (as
                        // `static_decl`).
                        let offset = if self.size_class_layout && !overlay {
                            defer = true;
                            0
                        } else {
                            self.alloc_static(&section, ty, !overlay)
                        };
                        Storage::Static {
                            offset,
                            symbol,
                            global: true,
                            section,
                        }
                    }
                    Storage::Static {
                        symbol,
                        section,
                        offset,
                        ..
                    } => Storage::Static {
                        symbol,
                        global: true,
                        section,
                        offset,
                    },
                    _ => {
                        self.error(item.span, "only unit-level variables can be defined");
                        return;
                    }
                };
                self.vars[v.0 as usize].storage = new;
                if defer {
                    self.deferred_statics.push(v);
                }
                if let Some(init) = &item.init {
                    let mut stores = Vec::new();
                    self.init(ty, 0, init, &mut stores);
                    self.vars[v.0 as usize].init = Some(stores);
                }
            }
            // ref 7.3.4 p. 7-11: a define part may also name routines,
            // but "you cannot assign an initial value to a procedure or
            // function symbol".
            Sym::Routine(_) => {
                if item.init.is_some() {
                    self.error(
                        item.span,
                        format!(
                            "`{}` is a routine: a define item for a routine cannot have an initial value (ref 7.3.4, p. 7-11)",
                            item.name.name
                        ),
                    );
                }
            }
            _ => self.error(
                item.name.span,
                format!("`{}` cannot be defined", item.name.name),
            ),
        }
    }

    /// The link-time address an initial value `x` denotes, if it is
    /// `addr(...)` of an object with a static address (owner's ruling on
    /// 3.13.4, p. 3-51; docs/reference-clarifications.md "3.13.4
    /// addr(...) as an initial value"): a routine (`addr(r)`, already
    /// limited to top-level routines that are not `internal`, ref 3.13.3
    /// p. 3-50), or a unit-level, `static`, `define`d or `extern`
    /// variable, or a field or element of one at a constant offset.
    /// `Err(Some(msg))`: an `addr` with no static address; `Err(None)`:
    /// not an `addr` at all.
    fn static_addr(&self, x: &Expr) -> Result<StaticAddr, Option<String>> {
        match &x.kind {
            ExprKind::RoutineAddr(r) => Ok(StaticAddr {
                base: StaticBase::Routine(*r),
                offset: 0,
            }),
            ExprKind::Builtin {
                builtin: Builtin::Addr,
                args,
            } if args.len() == 1 => self.static_designator(&args[0]).map_err(Some),
            _ => Err(None),
        }
    }

    /// The static address of designator `d` (see [`Checker::static_addr`]).
    fn static_designator(&self, d: &Expr) -> Result<StaticAddr, String> {
        match &d.kind {
            ExprKind::Var { var, .. } => match &self.vars[var.0 as usize].storage {
                Storage::Static { .. } | Storage::Extern { .. } => Ok(StaticAddr {
                    base: StaticBase::Var(*var),
                    offset: 0,
                }),
                Storage::Frame { .. }
                | Storage::Param { .. }
                | Storage::HiddenResult { .. }
                | Storage::OutOfFrame { .. } => {
                    Err(format!(
                        "`addr` of `{}` is not a valid initial value: a routine's variable or \
                         parameter has no static address (ref 3.13.4, p. 3-51)",
                        self.vars[var.0 as usize].name
                    ))
                }
            },
            // A packed record's field that is a whole byte, word or
            // longword has an address, `offset` (ref 3.10.7; as
            // `addr` of one in a statement); a bit field has none and
            // `addr` has already refused it.
            ExprKind::Field { base, offset, .. } if !self.is_bit_field(d) => {
                let mut a = self.static_designator(base)?;
                a.offset += i64::from(*offset);
                Ok(a)
            }
            ExprKind::Index {
                base,
                index,
                lo,
                elem_size,
                elem_bits,
            } => {
                if elem_bits.is_some() {
                    return Err(
                        "`addr` of an element of a packed array of bits (ref 3.11.4.2) is not a \
                         valid initial value"
                            .into(),
                    );
                }
                let mut a = self.static_designator(base)?;
                let Some(k) = index.value.as_ref().and_then(|v| v.ordinal()) else {
                    return Err(
                        "`addr` of an element with a variable index is not a valid initial value"
                            .into(),
                    );
                };
                a.offset += (k - lo) * i64::from(*elem_size);
                Ok(a)
            }
            _ => Err(
                "`addr` of an object with no static address is not a valid initial value \
                 (ref 3.13.4, p. 3-51)"
                    .into(),
            ),
        }
    }

    /// Flatten an initialiser for an object of type `ty` at byte `base`.
    fn init(&mut self, ty: TypeId, base: u32, init: &ast::Init, out: &mut Vec<InitStore>) {
        match init {
            ast::Init::Expr(e) => {
                let x = self.expr(e);
                // ref 3.11.1.1 p. 3-39: one character initialises element
                // 1 of a char array (`blank_line : STRING := chr(10)').
                let char_into_array = self.types.char_array_len(ty).is_some_and(|n| n > 0)
                    && self.types.is_char(x.ty);
                if !char_into_array && !self.check_assignable(ty, &x, e.span) {
                    return;
                }
                if self.types.is_error(x.ty) {
                    return;
                }
                let value = match x.value {
                    Some(value) => InitDatum::Const(value),
                    None => match self.static_addr(&x) {
                        Ok(a) => InitDatum::Addr(a),
                        Err(Some(msg)) => return self.error(e.span, msg),
                        Err(None) => return self.error(e.span, "initial value must be a constant"),
                    },
                };
                out.push(InitStore {
                    offset: base,
                    ty,
                    value,
                    bits: None,
                });
            }
            ast::Init::List { items, span } => match self.types.kind(ty).clone() {
                TypeKind::Set { elem } => {
                    let mut members = Vec::new();
                    for it in items {
                        let (lo, hi) = match it {
                            ast::InitItem::Value(ast::Init::Expr(e)) => (e, None),
                            ast::InitItem::Range { lo, hi, .. } => (lo, Some(hi)),
                            _ => {
                                self.error(*span, "malformed set initialiser");
                                continue;
                            }
                        };
                        let l = self.set_member(elem, lo);
                        let h = hi.map(|h| self.set_member(elem, h)).unwrap_or(l);
                        let Some((l, h)) = l.zip(h) else {
                            continue;
                        };
                        // A member outside the set's base type has no bit
                        // in the set (ref 3.9.3 p. 3-16); refused, not
                        // enumerated (bead domain-pascal-1dn: `[0..
                        // 2147483647]` for a `set of 0..31` ran for ever).
                        let (elo, ehi) = self.types.ordinal_range(elem).unwrap_or((0, 1023));
                        if l <= h && (l < elo || h > ehi) {
                            self.error(
                                lo.span,
                                format!("set element out of range {elo}..{ehi} of the set's type"),
                            );
                            continue;
                        }
                        members.extend(l..=h);
                    }
                    members.sort_unstable();
                    members.dedup();
                    out.push(InitStore {
                        offset: base,
                        ty,
                        value: InitDatum::Const(ConstValue::Set(members)),
                        bits: None,
                    });
                }
                TypeKind::Array { index, elem, .. } => {
                    let (lo, hi) = self.types.ordinal_range(index).unwrap_or((0, -1));
                    let esize = self.types.stride(elem);
                    // A packed array of 1-, 2- or 4-bit elements (ref
                    // 3.11.4.2, 3.15.5 p. 3-62): element k is the bits
                    // (k - lo) * n .. of the array from the most
                    // significant bit of its first byte, initialised like a
                    // packed record's bit field.
                    let ebits = self.types.packed_elem_bits(ty);
                    let mut next = lo;
                    let at = |k: i64| base + ((k - lo) as u32) * esize;
                    let one =
                        |c: &mut Self, k: i64, v: &ast::Init, out: &mut Vec<InitStore>| match ebits
                        {
                            Some(n) => {
                                let bit = (k - lo) as u32 * n;
                                let pos = BitPos { bit, width: n };
                                c.init_bits(elem, base + bit / 8, pos, v, out)
                            }
                            None => c.init(elem, at(k), v, out),
                        };
                    for it in items {
                        match it {
                            ast::InitItem::Value(v) => {
                                if next > hi {
                                    self.error(*span, "too many initial values for the array");
                                    return;
                                }
                                one(self, next, v, out);
                                next += 1;
                            }
                            ast::InitItem::Repeat { count, value, .. } => {
                                let n = match count {
                                    Some(c) => self.const_int(c).unwrap_or(0),
                                    None => hi - next + 1,
                                };
                                for _ in 0..n {
                                    if next > hi {
                                        self.error(*span, "too many initial values for the array");
                                        return;
                                    }
                                    one(self, next, value, out);
                                    next += 1;
                                }
                            }
                            ast::InitItem::Keyed {
                                key, key_hi, value, ..
                            } => {
                                let k = self.const_index(index, key);
                                let kh = match key_hi {
                                    None => k,
                                    Some(ast::Bound::Expr(e)) => self.const_index(index, e),
                                    Some(ast::Bound::Star(_)) => Some(hi),
                                };
                                let (Some(k), Some(kh)) = (k, kh) else {
                                    continue;
                                };
                                for j in k..=kh {
                                    one(self, j, value, out);
                                }
                                next = kh + 1;
                            }
                            ast::InitItem::Range { lo: l, .. } => {
                                self.error(l.span, "a range is only valid in a set initialiser");
                            }
                        }
                    }
                }
                TypeKind::Record(rec) => {
                    // ref 3.10.4 pp. 3-21..3-22: `field := value' or a
                    // bare value for the field after the previous one;
                    // a variant's field by name ("the third field in the
                    // variant portion ... lb := 'a'").  A bare value
                    // after a variant's field (the "next" field across
                    // arms) is not covered by the text.
                    let mut next = Some(0usize);
                    for it in items {
                        let f = match it {
                            ast::InitItem::Value(v) => {
                                let Some(i) = next else {
                                    self.unsupported(
                                        *span,
                                        "a positional initial value after a variant's field",
                                    );
                                    return;
                                };
                                // Past the fixed fields of a record with an
                                // untagged variant part: the first arm's
                                // fields in order (/usr/apollo/bin/emt,
                                // Apollo's emt.pas line 291, `var a, b: ptr_t
                                // := [0]`, ptr_t's arms `l: integer32` and
                                // `p: ^integer`; Reported by ../source).  Ref
                                // 3.10.4 does not cover it: dpc's reading,
                                // best effort (zero is the same bytes in any
                                // arm of emt's).
                                let f = match rec.fields.get(i) {
                                    Some(f) => f.clone(),
                                    None => {
                                        let first_arm = rec.variant.as_ref().and_then(|vp| {
                                            if vp.tag.is_some() {
                                                return None;
                                            }
                                            vp.arms
                                                .first()
                                                .and_then(|a| a.fields.get(i - rec.fields.len()))
                                                .cloned()
                                        });
                                        match first_arm {
                                            Some(f) => {
                                                if let Err(d) = dpc_syntax::diag::best_effort(
                                                    Diagnostic::error(
                                                        *span,
                                                        "a positional initial value for a \
                                                         variant's field (the first arm's \
                                                         fields in order; ref 3.10.4 silent) is \
                                                         not supported yet",
                                                    ),
                                                ) {
                                                    self.errors.push(d);
                                                    return;
                                                }
                                                f
                                            }
                                            None => {
                                                if rec.variant.is_some() {
                                                    self.unsupported(
                                                        *span,
                                                        "a positional initial value for a variant's \
                                                         field",
                                                    );
                                                } else {
                                                    self.error(
                                                        *span,
                                                        "too many initial values for the record",
                                                    );
                                                }
                                                return;
                                            }
                                        }
                                    }
                                };
                                next = Some(i + 1);
                                Some((f, v))
                            }
                            ast::InitItem::Keyed {
                                key,
                                key_hi: None,
                                value,
                                ..
                            } => {
                                let ast::ExprKind::Name(id) = &key.kind else {
                                    self.error(key.span, "field name expected");
                                    continue;
                                };
                                if let Some(i) = rec.fields.iter().position(|f| f.name == id.name) {
                                    next = Some(i + 1);
                                    Some((rec.fields[i].clone(), value))
                                } else if let Some(f) = rec.field(&id.name) {
                                    next = None;
                                    Some((f.clone(), value))
                                } else {
                                    self.error(id.span, format!("no field `{}`", id.name));
                                    None
                                }
                            }
                            _ => {
                                self.error(*span, "malformed record initialiser");
                                None
                            }
                        };
                        let Some((f, v)) = f else { continue };
                        // A packed record's field that is whole bytes
                        // holding the whole object of its type
                        // (status_$t's `all', ref 3.10.7 Table 3-3) is
                        // initialised like an unpacked one; any other is
                        // a bit field.
                        match f.bits {
                            Some(bits) if bits.whole_bytes() != Some(self.types.size(f.ty)) => {
                                self.init_bits(f.ty, base + f.offset, bits, v, out)
                            }
                            _ => self.init(f.ty, base + f.offset, v, out),
                        }
                    }
                }
                _ => self.error(
                    *span,
                    "a bracketed initialiser needs a set, array or record",
                ),
            },
        }
    }

    /// Initialise bit field `bits` of a packed record whose first bit is
    /// in byte `byte` (ref 3.10.7, p. 3-35: "Pascal allocates fields left
    /// to right within bytes and then by increasing byte address"): the
    /// value's ordinal in the field's bits, most significant bit first
    /// ([`BitPos`]).  A boolean is one bit, set for true; an enumeration
    /// its ordinal; a subrange its value, two's complement for negative
    /// ones (p. 3-37: `-100..40` takes 8 bits "because it can take a
    /// range of 140 values").  Image: KBD's kbd_$state_table at WIRED_DATA
    /// 0xE2DDE4+0xC0, `FB 20 E8 31 ...`: a char, then two 4-bit
    /// subranges in one byte, the first in its high bits.  The two's
    /// complement of a negative value in the data is not seen in the
    /// image; stores of such values are masked to the field
    /// (0xE31DF2..0xE31E00, codegen-patterns 5.3).
    ///
    /// A set field that is not whole bytes is refused: where its
    /// elements lie within the field is not stated (Table 3-3, p. 3-36,
    /// gives only its size) and no read of one is catalogued (bead
    /// domain-pascal-bk8k).
    fn init_bits(
        &mut self,
        ty: TypeId,
        byte: u32,
        bits: BitPos,
        init: &ast::Init,
        out: &mut Vec<InitStore>,
    ) {
        let span = match init {
            ast::Init::Expr(e) => e.span,
            ast::Init::List { span, .. } => *span,
        };
        let set = matches!(self.types.kind(ty), TypeKind::Set { .. });
        if set && bits.whole_bytes() == Some(1) {
            // A set of 0..7 in one byte: the byte as a `[byte] set of
            // 0..7`, member k at bit k, as its reads and writes
            // ([`Self::byte_field_type`]; XPD_$INHERIT_PTRACE_OPTIONS
            // 0xE5B17C `btst #3,(13,A0)` for `3 in opts.flags2`).
            let t = self.byte_field_type(ty);
            return self.init(t, byte, init, out);
        }
        if set {
            // Best effort (not byte-identical; bead domain-pascal-eoc6):
            // member k at bit k of the field's value, as the code reads
            // and writes it (codegen-patterns 5.3).
            if let Err(d) = dpc_syntax::diag::best_effort(Diagnostic::error(
                span,
                "initialising a set field of a packed record that is not whole bytes (where its \
                 elements lie is not stated, ref 3.10.7 Table 3-3) is not supported yet",
            )) {
                self.errors.push(d);
                return;
            }
        }
        if !set && !matches!(init, ast::Init::Expr(_)) {
            return self.error(span, "a packed record's bit field needs a single value");
        }
        let mut one = Vec::new();
        self.init(ty, byte, init, &mut one);
        for mut st in one {
            if let InitDatum::Const(ConstValue::Set(members)) = &st.value {
                let mask = members
                    .iter()
                    .filter(|&&k| (0..i64::from(bits.width)).contains(&k))
                    .fold(0i64, |m, k| m | (1 << k));
                st.value = InitDatum::Const(ConstValue::Int(mask));
            }
            if !matches!(&st.value, InitDatum::Const(c) if c.ordinal().is_some()) {
                return self.unsupported(span, "this initial value of a packed bit field");
            }
            st.bits = Some(BitPos {
                bit: bits.bit % 8,
                width: bits.width,
            });
            out.push(st);
        }
    }

    fn set_member(&mut self, elem: TypeId, e: &ast::Expr) -> Option<i64> {
        let x = self.expr(e);
        if !self.ordinal_compatible(x.ty, elem) {
            self.error(e.span, "set element has the wrong type");
            return None;
        }
        let v = x.value.and_then(|v| v.ordinal());
        if v.is_none() {
            self.error(e.span, "set element must be a constant");
        }
        v
    }

    fn const_index(&mut self, index: TypeId, e: &ast::Expr) -> Option<i64> {
        let x = self.expr(e);
        if !self.ordinal_compatible(x.ty, index) {
            self.error(e.span, "index has the wrong type");
            return None;
        }
        match x.value.and_then(|v| v.ordinal()) {
            Some(k) => {
                let (lo, hi) = self.types.ordinal_range(index).unwrap_or((k, k));
                if k < lo || k > hi {
                    self.error(e.span, "index out of range");
                    return None;
                }
                Some(k)
            }
            None => {
                self.error(e.span, "index must be a constant");
                None
            }
        }
    }

    fn const_int(&mut self, e: &ast::Expr) -> Option<i64> {
        let x = self.expr(e);
        match x.value {
            Some(ConstValue::Int(v)) => Some(v),
            _ => {
                if !self.types.is_error(x.ty) {
                    self.error(e.span, "integer constant expected");
                }
                None
            }
        }
    }

    // -----------------------------------------------------------------
    // Routines
    // -----------------------------------------------------------------

    /// Process a routine declaration (heading, and body if any).
    fn routine(&mut self, r: &ast::Routine, parent: Option<RoutineId>) -> Option<RoutineId> {
        // For the driver's internal-error backstop (`diag::set_context`).
        let outer = dpc_syntax::diag::set_context(Some(r.span));
        let id = self.routine_in_context(r, parent);
        dpc_syntax::diag::set_context(outer);
        id
    }

    fn routine_in_context(
        &mut self,
        r: &ast::Routine,
        parent: Option<RoutineId>,
    ) -> Option<RoutineId> {
        // A body for a routine declared `forward` or `extern` earlier in
        // this scope (ref 5.5.2 p. 5-16; 7.3.4 p. 7-11).
        let earlier = self.scopes.last().unwrap().names.get(&r.name.name).cloned();
        let id = match earlier {
            Some(Sym::Routine(id))
                if r.body.is_some() && self.routines[id.0 as usize].body.is_none() =>
            {
                self.complete_heading(id, r);
                // A nested routine declared `forward` is emitted where its
                // body is: after every heading before it (`dpc-ir`,
                // `lower_tree`; beads domain-pascal-338r, -4a4wo).
                if let Some(p) = parent {
                    let nested = &mut self.routines[p.0 as usize].nested;
                    nested.retain(|&n| n != id);
                    nested.push(id);
                }
                id
            }
            _ => {
                let id = self.heading(r, parent);
                self.declare(&r.name, Sym::Routine(id));
                id
            }
        };
        if let Some(body) = &r.body {
            self.routine_body(id, body);
        }
        Some(id)
    }

    /// Check a body's heading against the earlier declaration.
    fn complete_heading(&mut self, id: RoutineId, r: &ast::Routine) {
        let rt = &self.routines[id.0 as usize];
        if rt.kind != r.kind {
            self.error(
                r.name.span,
                "routine kind differs from its earlier declaration",
            );
        }
        if let Some(params) = &r.params {
            let n: usize = params
                .iter()
                .map(|p| match p {
                    ast::Param::Data { names, .. } => names.len(),
                    ast::Param::Routine { .. } => 1,
                })
                .sum();
            if n != self.routines[id.0 as usize].params.len() {
                self.error(
                    r.name.span,
                    "parameter list differs from the earlier declaration",
                );
            } else {
                // An ordinal parameter the body's heading types differently
                // from the earlier `extern` heading, at the same size and
                // mode: the body sees the body's type, the convention is
                // unchanged (Reported by ../source: /lib/streams pad stubs
                // define `in sid: ios_$id_t` (0..127) against
                // /sys/ins/pad.ins.pas's `stream_$id_t`, and compare it
                // unsigned, `bls`; bead domain-pascal-q17e).
                let mut k = 0;
                for p in params {
                    match p {
                        ast::Param::Data { mode, names, univ, ty, .. } => {
                            let t = self.param_type(ty);
                            for _ in names {
                                let old = &self.routines[id.0 as usize].params[k];
                                let (oty, var) = (old.ty, old.var);
                                if old.mode == *mode
                                    && old.univ == *univ
                                    && t != oty
                                    && self.types.ordinal_range(t).is_some()
                                    && self.types.ordinal_range(oty).is_some()
                                    && self.types.size(t) == self.types.size(oty)
                                {
                                    self.routines[id.0 as usize].params[k].ty = t;
                                    self.vars[var.0 as usize].ty = t;
                                }
                                k += 1;
                            }
                        }
                        ast::Param::Routine { .. } => k += 1,
                    }
                }
            }
        }
        // `internal` at the body of a routine an earlier heading (often an
        // insert's `extern`) made global: the earlier options stand.  dpc's
        // own warning; Appendix B has no message for it (it hid a clash of
        // names in ../source's /etc/netmain; bead domain-pascal-ozx28).
        let mut body = RoutineOptions::default();
        for o in &r.options {
            self.apply_option(&mut body, o);
        }
        if body.internal && !self.routines[id.0 as usize].options.internal {
            self.warnings.push(Diagnostic::warning(
                r.name.span,
                format!(
                    "`internal` has no effect: `{}` is declared earlier without it, and stays global",
                    r.name.name
                ),
            ));
        }
        let rt = &mut self.routines[id.0 as usize];
        rt.external = false;
        rt.span = r.span;
        for a in &r.attrs {
            let ast::RoutineAttr::Section { code, data, .. } = a;
            if let Some(c) = code {
                rt.code_section = c.name.clone();
            }
            if let Some(d) = data {
                rt.data_section = d.name.clone();
            }
        }
    }

    fn heading(&mut self, r: &ast::Routine, parent: Option<RoutineId>) -> RoutineId {
        // Options (ref 5.5, 5.6).
        let mut opts = RoutineOptions::default();
        let mut interface_given = false;
        for o in &r.options {
            if self.apply_option(&mut opts, o)
                && !matches!(o.name.as_str(), "forward" | "extern" | "internal")
            {
                interface_given = true;
            }
        }
        // ref 5.6.4 p. 5-22: default_routine_options apply to "every
        // subsequent routine in that module that does not specify a routine
        // option".  TODO(ref-question): whether `forward`, `extern` or
        // `internal` alone count as "specifying a routine option" is not
        // stated; they are linkage, not interface, options (5.6.1 forbids
        // them in a routine_option part), so here they do not cancel the
        // defaults.
        if !interface_given {
            if let Some(Sym::Options(d)) = self.lookup("default_routine_options") {
                let d = *d;
                merge_options(&mut opts, &d);
            }
        }
        let level = parent.map_or(0, |p| self.routines[p.0 as usize].level + 1);
        // A routine a main program defines is nested in the program: /com's
        // .blocks give acl's procedures level 2, its list_req at 0x825C is
        // called with `bsr.w`, it inherits A5, and 0x8DBE pushes a word by
        // value (`move.w (-6,A6),-(SP)`, read as `(16,A6)` at 0x89D0).  One
        // declared `extern` is another unit's.  It stays at level 0 here: a
        // program's variables are static, so there is no frame to link to.
        let nested = parent.is_some() || (!self.is_module && !opts.extern_);
        // Nested routines take small value parameters by value, like
        // `internal` routines: PMAP_$FLUSH calls its nested routine at
        // 0xE1359C with `move.w D6,-(SP); move.l D5,-(SP); pea (A2)`
        // (0xE13920..0xE1392A; codegen-patterns 6).  The reference does not
        // state this rule.
        let small_by_value = opts.small_by_value() || nested;
        // The 8.6 and 8.7 compilers pass an `internal` routine's small `in`
        // scalars by address unless it is also val_param (Reported by
        // ../source: /lib/awslib, 8.7(127), binding.pas `check_addr(in
        // addr: integer32; ...): boolean; internal;` reads it through
        // (8,A6), 0xB88C; the disasm library's use_rn and
        // determine_size_and_direction, 8.6(12) and 8.7(127), their
        // callers `pea` the operand), its value-mode ones by value (db's
        // disk_que print_csr `move.w (8,A6)`).  The reference's "Currently,
        // however, internal routines are treated the same as val_param
        // routines" (5.2 p. 5-4, December 1990) is the kernel's.
        // Nested routines likewise, a main program's routines among them
        // (Reported by ../source: SR10.2 /lib/swtlib fu, 8.7, is_dir's
        // caller `pea` its `in` parameter, the routine reading it through
        // `movea.l (8,A6),A0; tst.l (A0)`, its value parameters by value;
        // /com/xsubs, 8.6(11), err 0x81F8 `in name_len: integer` read as
        // `movea.l (20,A6),A3`, passed on `pea (A3)`; bead domain-pascal-esz6).
        let early_internal_in = (opts.internal || nested)
            && !opts.val_param
            && !opts.c_param
            && self
                .compiler_revision
                .as_deref()
                .is_some_and(|r| r.starts_with("8.6") || r.starts_with("8.7"));
        let (code_section, data_section) = match parent {
            Some(p) => {
                let pr = &self.routines[p.0 as usize];
                (pr.code_section.clone(), pr.data_section.clone())
            }
            None => (self.code_section.clone(), self.data_section.clone()),
        };
        let (mut code_section, mut data_section) = (code_section, data_section);
        for a in &r.attrs {
            // ref 5.7.1 p. 5-24: "If you omit either the codesect or the
            // datasect, the present default continues to take effect."
            let ast::RoutineAttr::Section { code, data, .. } = a;
            if let Some(c) = code {
                code_section = c.name.clone();
            }
            if let Some(d) = data {
                data_section = d.name.clone();
            }
        }

        let id = RoutineId(self.routines.len() as u32);
        self.routines.push(Routine {
            name: r.name.name.clone(),
            symbol: upper(&r.name.name),
            kind: r.kind,
            // ref 5.5.4 p. 5-17: top-level routines are global symbols
            // unless internal.
            global: !nested && !opts.internal,
            external: opts.extern_,
            parent,
            level,
            options: opts,
            params: Vec::new(),
            arg_bytes: 0,
            arg_pad: 0,
            result: None,
            code_section,
            data_section,
            frame_vars: Vec::new(),
            frame_size: 0,
            big_locals: Vec::new(),
            big_bytes: 0,
            nested: Vec::new(),
            static_refs: Vec::new(),
            body: None,
            span: r.span,
        });

        // Parameters and their frame offsets (codegen-patterns 1.1:
        // argument 1 at the first argument offset, pushed right to left).
        let mut params = Vec::new();
        let mut offset = self.target.first_arg_offset();
        // Arguments in registers (`Target::register_args`; aarch64): past
        // them the stack arguments, from the first stack slot, each at its
        // natural size and alignment under Apple's convention
        // (`Target::packed_stack_args`), one slot each under AAPCS64.
        let in_regs = self.target.register_args();
        let packed = self.target.packed_stack_args();
        let stack_base = in_regs.map(|n| {
            self.target.first_arg_offset() + (n as u32 * self.target.arg_slot_size()) as i32
        });
        let ptr = self.target.pointer_size() as i32;
        // Where a value or an address of `size` bytes lies from its place's
        // start: big-endian at the top of its slot, but packed on the
        // stack it fills its place.
        let small_at = |target: &dyn Target, place: i32, size: u32| -> i32 {
            if packed && stack_base.is_some_and(|b| place >= b) {
                0
            } else {
                target.small_arg_offset_in_slot(size) as i32
            }
        };
        // Under Apple's convention the integer and the floating point
        // arguments take their registers in order apart
        // (`Target::fp_arg_registers`); an argument whose class has no
        // register left goes to the stack.  The integer register arguments'
        // homes are at the first argument offset, 8 bytes each by integer
        // index; a floating point one arrives at a pseudo offset
        // ([`dpc_target::FP_ARG_HOME_BASE`]) and gets a home among the
        // frame objects (`PendingObject::FpHome`).
        let fp_regs = self.target.fp_arg_registers();
        // The registers taken, integer and floating point, and the bytes
        // of the stack area.
        let mut taken = (0usize, 0usize, 0i32);
        let first = self.target.first_arg_offset();
        // A record under `c_param` with the target's C convention
        // (`ParamConv::record`; aarch64, AAPCS64 C.10-C.15): an HFA takes
        // as many floating point registers as it has members (its home a
        // frame object, as a real's); another record as many integer registers
        // as it has 8-byte units, its home theirs, which are consecutive;
        // when not enough remain, the stack, and no later argument of the
        // class takes a register.
        let place = |taken: &mut (usize, usize, i32),
                         fp: bool,
                         rec: Option<conv::RecordArg>,
                         size: i32,
                         natural: i32,
                         offset: &mut i32,
                         slot: u32|
         -> (i32, Option<u8>) {
            let (int_idx, fp_idx, stack_off) = taken;
            match (in_regs, stack_base) {
                (Some(n), Some(base)) => {
                    let (align, len) = match rec {
                        Some(conv::RecordArg::FpRegs { count, size: m }) => {
                            let count = count as usize;
                            if *fp_idx + count <= fp_regs {
                                let k = *fp_idx;
                                *fp_idx += count;
                                return (dpc_target::FP_ARG_HOME_BASE - 8 * k as i32, Some(k as u8));
                            }
                            *fp_idx = fp_regs;
                            if packed {
                                (m as i32, size)
                            } else {
                                (8, (size + 7) / 8 * 8)
                            }
                        }
                        Some(conv::RecordArg::IntRegs(units)) => {
                            let units = units as usize;
                            if *int_idx + units <= n {
                                let at = first + 8 * *int_idx as i32;
                                *int_idx += units;
                                *offset = (*offset).max(at + 8 * units as i32);
                                return (at, None);
                            }
                            *int_idx = n;
                            (8, (size + 7) / 8 * 8)
                        }
                        _ => {
                            if fp && *fp_idx < fp_regs {
                                let k = *fp_idx;
                                *fp_idx += 1;
                                return (dpc_target::FP_ARG_HOME_BASE - 8 * k as i32, Some(k as u8));
                            }
                            if !fp && *int_idx < n {
                                let at = first + 8 * *int_idx as i32;
                                *int_idx += 1;
                                *offset = (*offset).max(at + 8);
                                return (at, None);
                            }
                            if packed {
                                (natural.clamp(1, 8), natural.max(1))
                            } else {
                                (8, 8)
                            }
                        }
                    };
                    *stack_off = (*stack_off + align - 1) / align * align;
                    let at = base + *stack_off;
                    *stack_off += len;
                    *offset = base + (*stack_off + 7) / 8 * 8;
                    (at, None)
                }
                _ => {
                    let at = *offset;
                    *offset = offset.saturating_add(slot as i32);
                    (at, None)
                }
            }
        };
        for p in r.params.iter().flatten() {
            match p {
                ast::Param::Data {
                    mode,
                    names,
                    univ,
                    ty,
                    ..
                } => {
                    let t = self.param_type(ty);
                    for n in names {
                        let c = conv::param_conv(
                            *mode,
                            *univ,
                            t,
                            small_by_value && !(early_internal_in && *mode == ParamMode::In),
                            opts.c_param,
                            &self.types,
                            self.target,
                        );
                        if *univ && !self.types.is_error(t) {
                            self.univ_param_warnings(n, *mode, t, &opts);
                        }
                        let natural = if c.passing == Passing::ByValue {
                            self.types.size(t).min(8) as i32
                        } else {
                            ptr
                        };
                        let fp = c.passing == Passing::ByValue
                            && matches!(self.types.kind(self.types.canon(t)), TypeKind::Real { .. });
                        let rec = c.record.filter(|_| c.passing == Passing::ByValue);
                        let size = self.types.size(t).min(MAX_OBJECT_SIZE) as i32;
                        let (slot_offset, fp_reg) = place(
                            &mut taken,
                            fp,
                            rec,
                            size,
                            natural,
                            &mut offset,
                            c.slot_size.min(MAX_OBJECT_SIZE),
                        );
                        // A record under the platform's C convention has
                        // its bytes from the slot's start (AAPCS64 C.12,
                        // C.14: as in memory); a floating point register's
                        // home is placed later.
                        let value_offset = if rec.is_some() || fp_reg.is_some() {
                            slot_offset
                        } else {
                            let n = if c.passing == Passing::ByValue {
                                self.types.size(t)
                            } else {
                                ptr as u32
                            };
                            slot_offset + small_at(self.target, slot_offset, n)
                        };
                        let var = self.add_var(Var {
                            name: n.name.clone(),
                            ty: t,
                            storage: Storage::Param {
                                index: params.len(),
                            },
                            owner: Some(id),
                            static_in: None,
                            init: None,
                            span: n.span,
                        });
                        params.push(Param {
                            name: n.name.clone(),
                            var,
                            mode: *mode,
                            univ: *univ,
                            ty: t,
                            conv: c,
                            slot_offset,
                            value_offset,
                            copy_offset: None,
                            fp_reg,
                        });
                    }
                }
                ast::Param::Routine { sig: rs, span } => {
                    let (t, c) = self.routine_param(rs, small_by_value && !early_internal_in, *span);
                    let Some(n) = rs.name.clone() else {
                        self.error(*span, "a routine parameter needs a name (ref 5.4)");
                        continue;
                    };
                    let var = self.add_var(Var {
                        name: n.name.clone(),
                        ty: t,
                        storage: Storage::Param {
                            index: params.len(),
                        },
                        owner: Some(id),
                        static_in: None,
                        init: None,
                        span: n.span,
                    });
                    self.routine_params.insert(var);
                    let (at, _) = place(&mut taken, false, None, ptr, ptr, &mut offset, c.slot_size);
                    params.push(Param {
                        name: n.name.clone(),
                        var,
                        mode: ParamMode::Value,
                        univ: false,
                        ty: t,
                        conv: c,
                        slot_offset: at,
                        value_offset: at + small_at(self.target, at, ptr as u32),
                        copy_offset: None,
                        fp_reg: None,
                    });
                }
            }
        }
        if offset == i32::MAX {
            self.error(r.span, "the routine's arguments are too large");
        }
        let arg_bytes = (offset - self.target.first_arg_offset()) as u32;
        let arg_pad = round_up(arg_bytes, self.target.arg_area_align()) - arg_bytes;

        let result = r.result.as_ref().map(|rt| {
            let t = self.type_expr(rt);
            let reg = match conv::result_reg(t, &opts, &self.types, self.target) {
                Ok(reg) => reg,
                Err(msg) => {
                    self.error(rt.span, msg);
                    conv::ResultReg::Data
                }
            };
            (t, reg)
        });
        // A result through a hidden address (codegen-patterns 3, "Record
        // results over 4 bytes"): the address is the first argument, at the
        // first argument offset (ACL_$DEFAULT_ACL 0xE4788C reads its
        // parameter at (0xc,A6), 0xE478C8 the result's address at
        // (0x8,A6)), pushed last; the parameters follow it.  No pad,
        // whatever the total: PROC2_$UPGID_TO_UID 0xE41030..0xE4103C
        // `move.w (-0xa,A6),-(SP); pea (-0x14,A6); bsr.w; addq.w #6,SP`, 6
        // bytes (one site, 0xE41038: the only pop of 2 mod 4 bytes in
        // compiled code; every other such call has 4 or 8 bytes;
        // Uncertain as a rule).  TODO(target): ABI decisions, to move
        // into the target description (bead domain-pascal-wiue).
        let hidden = matches!(result, Some((_, conv::ResultReg::Hidden)));
        let (arg_bytes, arg_pad) = if hidden && self.target.native_record_results() {
            // The address travels apart (`Target::native_record_results`;
            // aarch64: x8, Apple's arm64 convention), so the parameters
            // keep their registers; the callee keeps it in a home of its
            // own at the first argument offset, before the integer
            // registers' homes, which move up a slot.  The stack
            // arguments move up past the homes' area, which the backend
            // rounds to 16 bytes (docs/aarch64.md, "Frame").  A floating
            // point register's home is placed by the backend.
            let shift = self.target.address_slot_size() as i32;
            let stack_shift = match (in_regs, stack_base) {
                (Some(n), Some(base)) => {
                    let homes = (n as i32 + 1) * shift;
                    first + round_up(homes as u32, 16) as i32 - base
                }
                _ => shift,
            };
            let mut end = first + shift;
            for prm in &mut params {
                if prm.fp_reg.is_some() {
                    continue;
                }
                let d = match stack_base {
                    Some(base) if prm.slot_offset >= base => stack_shift,
                    _ => shift,
                };
                prm.slot_offset += d;
                prm.value_offset += d;
                end = end.max(prm.slot_offset + 8);
            }
            ((end - first) as u32, 0)
        } else if hidden && in_regs.is_some() {
            // The first argument, as on the m68k (aarch64: x0; Domain/OS
            // user code): every parameter's place again, that one taken.
            let mut taken = (1usize, 0usize, 0i32);
            let mut offset = first + self.target.address_slot_size() as i32;
            for prm in &mut params {
                let size = self.types.size(prm.ty).min(MAX_OBJECT_SIZE) as i32;
                let by_value = prm.conv.passing == Passing::ByValue;
                let fp = by_value
                    && matches!(self.types.kind(self.types.canon(prm.ty)), TypeKind::Real { .. });
                let rec = prm.conv.record.filter(|_| by_value);
                let natural = if by_value { size.min(8) } else { ptr };
                let slot = prm.conv.slot_size.min(MAX_OBJECT_SIZE);
                let (at, fp_reg) = place(&mut taken, fp, rec, size, natural, &mut offset, slot);
                prm.value_offset = if rec.is_some() || fp_reg.is_some() {
                    at
                } else {
                    let n = if by_value { self.types.size(prm.ty) } else { ptr as u32 };
                    at + small_at(self.target, at, n)
                };
                prm.slot_offset = at;
                prm.fp_reg = fp_reg;
            }
            ((offset - first) as u32, 0)
        } else if hidden {
            let shift = self.target.address_slot_size() as i32;
            for prm in &mut params {
                prm.slot_offset += shift;
                prm.value_offset += shift;
            }
            (arg_bytes + shift as u32, 0)
        } else {
            (arg_bytes, arg_pad)
        };
        let rt = &mut self.routines[id.0 as usize];
        rt.params = params;
        rt.arg_bytes = arg_bytes;
        rt.arg_pad = arg_pad;
        if let Some((t, reg)) = result {
            // The result variable is created when the body is checked;
            // until then `var` is a placeholder.
            rt.result = Some(FnResult {
                ty: t,
                reg,
                var: None,
            });
        }
        if let Some(p) = parent {
            // Source order: the emission order of nested routines
            // (codegen-patterns 6, "Order").  One declared `forward` is
            // moved to its body's place ([`Self::routine_in_context`]).
            self.routines[p.0 as usize].nested.push(id);
        }
        id
    }

    fn routine_body(&mut self, id: RoutineId, body: &ast::RoutineBody) {
        let level = self.routines[id.0 as usize].level;
        // A routine that is not a global symbol (a nested routine, or an
        // `internal` one, ref 5.5.4 p. 5-17) starts its frame with a
        // pointer-sized slot; locals follow below it (codegen-patterns 2,
        // "Frame size", and 6, "Frame"; `tools/nestsurvey.py slots`).
        // Nested: none of the image's 86 has `link #0`, none addresses
        // `(-4..-1,A6)` except three that store a static link there
        // (0xE4F3BA `move.l A1,(-4,A6)`, read by its own nested routines
        // as `(-4,A0)`; 0xE4EB40, 0xE4DFFE); 0xE1359C has `link #-4` and
        // no locals.  Unnamed, not nested: 353 of 355 have a frame and
        // leave `(-4..-1,A6)` alone (exceptions 0xE6B074 `link #0`,
        // 0xE70396), against 190 `link #0` and 320 that address it among
        // the 1194 map-named routines.
        //
        // One such slot per enclosing routine, past the first: /com/acl's
        // list_req and dolist_subs, nested three levels in the program's
        // routines (acl > list_it > lacl > them), have 12 bytes above their
        // locals (`link #-0x12C` where the locals take 0x120).  DIR's 0xE4EF42,
        // at level 2, has `link #-16` with this, and its neighbours move
        // nearer the image.  What the slots below the first hold is not
        // settled: the first is the link's (above).
        //
        // A routine nested in an `internal` one has the internal one's slot
        // too (Reported by domain-c, its gap 125: cc.a88k exception_info's
        // set_bit 0x068DF4 `link #-8`, no locals; 9 of 9 such routines,
        // against `link #-4` in public ones; bead domain-pascal-gvhlo).
        let frame = if self.routines[id.0 as usize].global {
            0
        } else {
            let mut top = id;
            while let Some(up) = self.routines[top.0 as usize].parent {
                top = up;
            }
            let internal = self.target.internal_parent_slot()
                && self.is_module
                && !self.routines[top.0 as usize].global;
            let enclosing = level + u32::from(!self.is_module || internal);
            self.target.pointer_size() * enclosing.max(1)
        };
        self.ctx.push(RoutineCtx {
            id,
            level,
            frame,
            pending: Vec::new(),
            big: Vec::new(),
            big_bytes: 0,
            big_deferred: Vec::new(),
            local_bytes: 0,
            deferred: Vec::new(),
            counts: count_only_indices(body),
            count_vars: Vec::new(),
            nonlocal_mark: 0,
        });
        self.scopes.push(Scope::default());

        // Frame order (codegen-patterns 2, "Frame size"): the slot above,
        // then local copies of value parameters (their place is
        // Uncertain), then locals in declaration order, the function
        // result variable in front of the first local smaller than it, or
        // after them all (`alloc_local`; Uncertain, bead
        // domain-pascal-67c: it fits the ten sites whose link size forces
        // the order, below a local in PKT_$NEXT_ID 0xE1248E, a word local
        // at (-2,A6) in `link #-4', the word result in D2, and
        // PROC2_$GET_PID 0xE40CBA; above one in NETBUF_$RTNVA 0xE0ED26, a
        // token at (-6,A6) under a 4-byte result in `link #-8'; in the
        // middle in SIO_$I_ERR 0xE67D9C).  The variable is created here,
        // so that nested routines can name it, and placed during or after
        // the declarations.
        // A result through a hidden address is that address's object, at
        // the first argument offset, and takes no frame space
        // (ACL_$DEFAULT_ACL 0xE4787E `link #0`, its three assignments
        // `movea.l (0x8,A6),A2; move.l (A1)+,(A2); move.l (A1)+,(0x4,A2)`;
        // codegen-patterns 3, "Record results over 4 bytes").
        let result_var = if let Some(res) = self.routines[id.0 as usize].result.clone() {
            let name = self.routines[id.0 as usize].name.clone();
            let span = self.routines[id.0 as usize].span;
            let hidden = res.reg == conv::ResultReg::Hidden;
            let storage = if hidden {
                Storage::HiddenResult {
                    slot: self.target.first_arg_offset()
                        + self.target.small_arg_offset_in_slot(self.target.pointer_size()) as i32,
                }
            } else {
                Storage::Frame { offset: 0 }
            };
            let var = self.add_var(Var {
                name,
                ty: res.ty,
                storage,
                owner: Some(id),
                static_in: None,
                init: None,
                span,
            });
            let rt = &mut self.routines[id.0 as usize];
            rt.result.as_mut().unwrap().var = Some(var);
            if hidden {
                None
            } else {
                rt.frame_vars.push(var);
                Some((var, res.ty))
            }
        } else {
            None
        };
        let nparams = self.routines[id.0 as usize].params.len();
        let mut pending = Vec::new();
        for i in 0..nparams {
            let (var, ty, copy, fp) = {
                let p = &self.routines[id.0 as usize].params[i];
                (p.var, p.ty, p.conv.local_copy, p.fp_reg.is_some())
            };
            if copy {
                pending.push((PendingObject::Copy(i), ty));
            }
            if fp {
                pending.push((PendingObject::FpHome(i), ty));
            }
            let (name, span) = {
                let v = &self.vars[var.0 as usize];
                (v.name.clone(), v.span)
            };
            self.declare(&ast::Ident { name, span }, Sym::Var(var));
        }
        // The copies are taken up last parameter first: those of one size
        // lie at rising addresses in parameter order (MSG_$SEND 0xE599FC:
        // its six word copies at -0x34 .. -0x2A, parameter 2 lowest; the
        // 17 routines with two or more entry copies, ../source's Pascal
        // compiled with `-config sau2`, all agree, against 7 taking them
        // in parameter order).  The result variable after them (its order
        // among copies of its size is not seen).
        pending.reverse();
        if let Some((var, ty)) = result_var {
            pending.push((PendingObject::Result(var), ty));
        }

        let mut locals = Vec::new();
        self.ctx.last_mut().unwrap().pending = pending;
        // Nested routines are recorded in Routine::nested by heading().
        self.decls(&body.decls, Some(id), &mut locals);
        if self.size_class_layout {
            self.place_local_classes();
        } else if self.size_class_frames {
            self.place_frame_classes();
        }
        self.place_pending(None);
        self.place_counts();
        self.ctx.last_mut().unwrap().nonlocal_mark = self.label_gotos.len();
        let block = self.block(&body.block);

        self.scopes.pop();
        let ctx = self.ctx.pop().unwrap();
        if ctx.frame > MAX_OBJECT_SIZE || ctx.big_bytes > MAX_OBJECT_SIZE {
            let span = self.routines[id.0 as usize].span;
            self.error(span, "the routine's local variables are too large");
        }
        let rt = &mut self.routines[id.0 as usize];
        rt.frame_size = ctx.frame;
        rt.big_locals = ctx.big;
        rt.big_bytes = ctx.big_bytes;
        rt.body = Some(block);
    }

    // -----------------------------------------------------------------
    // Statements
    // -----------------------------------------------------------------

    fn block(&mut self, b: &ast::Block) -> Block {
        Block {
            stmts: b.stmts.iter().map(|s| self.stmt(s)).collect(),
        }
    }

    fn stmt(&mut self, s: &ast::Stmt) -> Stmt {
        use ast::StmtKind as S;
        let kind = match &s.kind {
            S::Empty => StmtKind::Empty,
            S::Labeled { label, stmt } => {
                let name = label_name(label);
                let here = self.ctx.last().map(|c| c.id);
                match self.label_owner(&name) {
                    None => self.error(label.span(), format!("label `{name}` is not declared")),
                    // ref "Goto", p. 4-95: "(Name_of_Label) has not been
                    // declared in routine (name_of_routine)": a label is
                    // declared in the routine whose statement it prefixes.
                    Some(owner) if owner != here => self.error(
                        label.span(),
                        format!("label `{name}` is not declared in this routine (ref p. 4-95)"),
                    ),
                    Some(owner) => {
                        if self
                            .label_defs
                            .insert((owner, name.clone()), label.span())
                            .is_some()
                        {
                            self.error(
                                label.span(),
                                format!("label `{name}` prefixes more than one statement"),
                            );
                        }
                    }
                }
                StmtKind::Labeled {
                    label: name,
                    stmt: Box::new(self.stmt(stmt)),
                }
            }
            S::Assign { target, value } => self.assign(target, value),
            S::Call(e) => self.call_stmt(e),
            S::Compound(b) => StmtKind::Compound(self.block(b)),
            S::If {
                cond,
                then_branch,
                else_branch,
            } => StmtKind::If {
                cond: self.condition(cond),
                then_branch: Box::new(self.stmt(then_branch)),
                else_branch: else_branch.as_ref().map(|e| Box::new(self.stmt(e))),
            },
            S::Case {
                expr,
                arms,
                otherwise,
            } => self.case(expr, arms, otherwise.as_deref()),
            S::While { cond, body } => {
                let cond = self.condition(cond);
                self.loop_depth += 1;
                let body = Box::new(self.stmt(body));
                self.loop_depth -= 1;
                StmtKind::While { cond, body }
            }
            S::Repeat { body, cond } => {
                self.loop_depth += 1;
                let body = body.iter().map(|s| self.stmt(s)).collect();
                self.loop_depth -= 1;
                StmtKind::Repeat {
                    body,
                    cond: self.condition(cond),
                }
            }
            S::For {
                var,
                fields,
                from,
                dir,
                to,
                body,
            } => {
                let mut v = self.name_expr(&ast::Expr {
                    kind: ast::ExprKind::Name(var.clone()),
                    span: var.span,
                });
                // A field as the index variable (ref p. 4-88: "Any variable
                // declared as an ordinal type"; db's dbcmds `for
                // os_cmds_$data.asid := ...`).
                for f in fields {
                    if self.types.is_error(v.ty) {
                        break;
                    }
                    let span = Span::new(var.span.file, var.span.lo, f.span.hi);
                    v = self.field(v, f, span);
                }
                if !(matches!(v.kind, ExprKind::Var { .. })
                    || (!fields.is_empty() && v.is_designator()))
                    && !self.types.is_error(v.ty)
                {
                    self.error(var.span, "a for loop needs a variable");
                } else if !self.types.is_ordinal(v.ty) && !self.types.is_error(v.ty) {
                    self.error(var.span, "a for loop variable must be ordinal");
                }
                let f = self.expr(from);
                let t = self.expr(to);
                // Errors 75 and 77, p. 9-32.
                if !self.ordinal_compatible(f.ty, v.ty) {
                    self.error(
                        from.span,
                        "for statement initial value is not compatible with the index variable",
                    );
                }
                if !self.ordinal_compatible(t.ty, v.ty) {
                    self.error(
                        to.span,
                        "for statement limit value is not compatible with the index variable",
                    );
                }
                self.loop_depth += 1;
                let body = Box::new(self.stmt(body));
                self.loop_depth -= 1;
                // A label in the body that a nested routine's `goto`
                // reaches: a frame word for the count (db's
                // disk_$print_dvtbl `move.w #9,(-86,A6)`, the index at -84).
                let mut labels = Vec::new();
                fn collect(s: &Stmt, out: &mut Vec<String>) {
                    match &s.kind {
                        StmtKind::Labeled { label, stmt } => {
                            out.push(label.clone());
                            collect(stmt, out);
                        }
                        StmtKind::Compound(b) => b.stmts.iter().for_each(|x| collect(x, out)),
                        StmtKind::If { then_branch, else_branch, .. } => {
                            collect(then_branch, out);
                            if let Some(e) = else_branch {
                                collect(e, out);
                            }
                        }
                        StmtKind::Case { arms, otherwise, .. } => {
                            arms.iter().for_each(|a| collect(&a.stmt, out));
                            otherwise.iter().flatten().for_each(|x| collect(x, out));
                        }
                        StmtKind::While { body, .. } | StmtKind::For { body, .. } | StmtKind::With { body, .. } => {
                            collect(body, out)
                        }
                        StmtKind::Repeat { body, .. } => body.iter().for_each(|x| collect(x, out)),
                        _ => {}
                    }
                }
                collect(&body, &mut labels);
                // A routine's body only (a program body's labels keep the
                // refusal: no site).
                let nonlocal = self.ctx.last().is_some_and(|cx| {
                    let (id, mark) = (cx.id, cx.nonlocal_mark);
                    self.label_gotos[..mark.min(self.label_gotos.len())]
                        .iter()
                        .any(|(owner, name, _)| *owner == Some(id) && labels.contains(name))
                });
                let count = nonlocal.then(|| self.alloc_local(self.types.builtins.integer16));
                StmtKind::For {
                    var: v,
                    from: f,
                    dir: *dir,
                    to: t,
                    body,
                    count,
                }
            }
            S::With { items, body } => self.with(items, body),
            S::Goto(l) => {
                let name = label_name(l);
                match self.label_owner(&name) {
                    None => self.error(l.span(), format!("label `{name}` is not declared")),
                    Some(owner) => self.label_gotos.push((owner, name.clone(), l.span())),
                }
                StmtKind::Goto(name)
            }
            S::Exit | S::Next => {
                if self.loop_depth == 0 {
                    let w = if matches!(s.kind, S::Exit) {
                        "exit"
                    } else {
                        "next"
                    };
                    self.error(s.span, format!("`{w}` outside a loop (ref p. 4-77, 4-123)"));
                }
                if matches!(s.kind, S::Exit) {
                    StmtKind::Exit
                } else {
                    StmtKind::Next
                }
            }
            S::Return => StmtKind::Return,
        };
        Stmt { kind, span: s.span }
    }

    fn condition(&mut self, e: &ast::Expr) -> Expr {
        let x = self.expr(e);
        if !self.types.is_boolean(x.ty) && !self.types.is_error(x.ty) {
            self.error(e.span, "condition must be boolean");
        }
        x
    }

    /// The component type of a `file of T`.
    fn file_elem(&self, ty: TypeId) -> Option<TypeId> {
        match self.types.kind(self.types.canon(ty)) {
            TypeKind::File { elem } => Some(*elem),
            _ => None,
        }
    }

    /// `write(f, x, ...)` or `read(f, x, ...)`, `f` a `file of T`: each
    /// item copied to the buffer variable, the file variable itself, then
    /// put; or copied from it, then the next one got.  SR10.2
    /// /etc/audit/audit_daemon 0x8C30..0x8C42 (the copy to (-104,A6), `pea
    /// (-104,A6); jsr pas_$put`), 0x9678..0x968A (the copy from (-296,A6),
    /// then pas_$get); bead domain-pascal-ra1ie.
    fn record_io(&mut self, b: Builtin, span: Span, f: Expr, items: &[ast::Expr]) -> StmtKind {
        if matches!(b, Builtin::Writeln | Builtin::Readln) {
            self.error(span, "`writeln` and `readln` take a `text` file (ref 3.12)");
            return StmtKind::Empty;
        }
        if !f.is_designator() || items.is_empty() {
            self.error(span, "a file variable and an item are needed (ref pp. 4-155, 4-215)");
            return StmtKind::Empty;
        }
        let elem = self.file_elem(f.ty).expect("a file of T");
        let buffer = Expr { ty: elem, ..f.clone() };
        let mut stmts = Vec::new();
        for it in items {
            let x = self.expr(it);
            if self.types.is_error(x.ty) {
                continue;
            }
            let (target, value, step) = if b == Builtin::Write {
                self.check_assignable(elem, &x, it.span);
                (buffer.clone(), x, Builtin::Put)
            } else {
                if !x.is_designator() {
                    self.error(it.span, "a `read` item must be a variable (ref p. 4-155)");
                }
                self.check_assignable(x.ty, &buffer, it.span);
                (x, buffer.clone(), Builtin::Get)
            };
            stmts.push(Stmt { kind: StmtKind::Assign { target, value }, span });
            stmts.push(Stmt {
                kind: StmtKind::Builtin { builtin: step, args: vec![f.clone()] },
                span,
            });
        }
        StmtKind::Compound(Block { stmts })
    }

    fn assign(&mut self, target: &ast::Expr, value: &ast::Expr) -> StmtKind {
        let t = self.assign_target(target);
        let v = self.expr(value);
        // "varying := array of char" (p. 4-206): "The length of the resulting
        // string is the number of elements in the source character array",
        // an error when that is "larger than the maximum size of the
        // destination string".  In an assignment only: an argument stays
        // refused (bead domain-pascal-8aokt).
        let promoted = v.value.is_none()
            && v.is_designator()
            && matches!(
                (self.types.kind(self.types.canon(t.ty)), self.types.char_array_len(v.ty)),
                (TypeKind::Varying { max, .. }, Some(n)) if n <= *max
            );
        if !self.types.is_error(t.ty) && !promoted {
            // Error 79, p. 9-32.
            self.check_assignable(t.ty, &v, value.span);
        }
        StmtKind::Assign {
            target: t,
            value: v,
        }
    }

    /// `target` as a designator of the result variable of an enclosing
    /// function, or an element or field of it; `None` when its innermost
    /// name is not such a function.
    fn result_designator(&mut self, target: &ast::Expr) -> Option<Expr> {
        match &target.kind {
            ast::ExprKind::Name(id) => {
                let Some(Sym::Routine(r)) = self.lookup(&id.name) else {
                    return None;
                };
                let r = *r;
                let inside = self.ctx.iter().any(|c| c.id == r);
                let rt = &self.routines[r.0 as usize];
                if !inside || rt.kind != RoutineKind::Function {
                    return None;
                }
                let ty = rt.result.as_ref().map_or(self.types.builtins.error, |x| x.ty);
                let uplevel = self.cur_level() - rt.level;
                Some(Expr {
                    kind: ExprKind::Result { routine: r, uplevel },
                    ty,
                    value: None,
                    span: target.span,
                })
            }
            ast::ExprKind::Index { base, indices } => {
                let mut b = self.result_designator(base)?;
                for ix in indices {
                    b = self.index(b, ix, target.span);
                }
                Some(b)
            }
            ast::ExprKind::Field { base, field } => {
                let b = self.result_designator(base)?;
                Some(self.field(b, field, target.span))
            }
            _ => None,
        }
    }

    fn assign_target(&mut self, target: &ast::Expr) -> Expr {
        let err = self.types.builtins.error;
        if let ast::ExprKind::Name(id) = &target.kind {
            if let Some(Sym::Routine(r)) = self.lookup(&id.name) {
                let r = *r;
                // `f := e` inside function f (or a routine nested in it).
                let inside = self.ctx.iter().any(|c| c.id == r);
                let rt = &self.routines[r.0 as usize];
                if inside && rt.kind == RoutineKind::Function {
                    let ty = rt.result.as_ref().map_or(err, |x| x.ty);
                    let uplevel = self.cur_level() - rt.level;
                    return Expr {
                        kind: ExprKind::Result {
                            routine: r,
                            uplevel,
                        },
                        ty,
                        value: None,
                        span: target.span,
                    };
                }
                self.error(target.span, format!("cannot assign to `{}` here", id.name));
                return self.error_expr(target.span);
            }
        }
        // An element or field of the result of the enclosing function: `f[i]
        // := x`, `f.a := x` (Reported by ../source: SR9's /com/lbr,
        // pas 7.3808, fix_oname a function returning a char array assigned
        // `fix_oname[i] := ...`; bind_sr9.7).
        if matches!(target.kind, ast::ExprKind::Index { .. } | ast::ExprKind::Field { .. }) {
            if let Some(t) = self.result_designator(target) {
                return t;
            }
        }
        let t = self.expr(target);
        if self.types.is_error(t.ty) {
            return t;
        }
        if !t.is_designator() && t.transfers_variable() {
            // Ref p. 4-197 says nothing of a transfer as a variable (open
            // question 46); no ../source site assigns to one (bead
            // domain-pascal-w0rj).
            self.unsupported(
                target.span,
                "assigning to a type transfer of a variable or a field or element of one \
                 (whether it is a variable: open question 46, ref p. 4-197)",
            );
            return self.error_expr(target.span);
        }
        if !t.is_designator() {
            self.error(
                target.span,
                "the left side of an assignment must be a variable",
            );
            return self.error_expr(target.span);
        }
        if let ExprKind::Var { var, .. } = &t.kind {
            if let Storage::Param { index } = self.vars[var.0 as usize].storage {
                let owner = self.vars[var.0 as usize].owner.unwrap();
                if self.routines[owner.0 as usize].params[index].mode == ParamMode::In {
                    // ref 5.3.2 p. 5-7.
                    self.error(target.span, "Assignment to IN argument (ref 5.3.2)");
                }
            }
        } else if self.in_param_part(&t) {
            let d = Diagnostic::error(
                target.span,
                "assigning to a field or element of an `in` parameter (ref 5.3.2 p. 5-7: the \
                 routine \"is not allowed to alter its value\") is not supported yet",
            );
            // Of a `univ` one Apollo's compiler took it, writing the
            // caller's object: /lib/ftnlib inq_error 0x9066 `bclr #7,(A2)`,
            // `st.fail := false` of `in st: univ status_$t` (Reported by
            // ../source; bead domain-pascal-jpbco).  Best effort, as for
            // an `out` argument below.
            if !self.in_param_univ(&t) {
                self.errors.push(d);
            } else if let Err(d) = dpc_syntax::diag::best_effort(d) {
                self.errors.push(d);
            }
        }
        t
    }

    /// Whether the `in` parameter that designator `e` is a part of is
    /// `univ`, read through no `with`.
    fn in_param_univ(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Var { var, .. } => match self.vars[var.0 as usize].storage {
                Storage::Param { index } => {
                    let owner = self.vars[var.0 as usize].owner.unwrap();
                    self.routines[owner.0 as usize].params[index].univ
                }
                _ => false,
            },
            ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => self.in_param_univ(base),
            _ => false,
        }
    }

    /// Whether designator `e` is an `in` parameter or a field or element of
    /// one (not an object it points to).  ref 5.3.2 p. 5-7: the routine
    /// "is not allowed to alter its value".  Callers rely on that: the
    /// original holds a parameter in a register across a call that takes
    /// its address for an `in` or value parameter (codegen-patterns 12.2,
    /// MST_$TOUCH 0xE0DEFC), and so does `dpc` (bead domain-pascal-pe9);
    /// such a callee must not write the caller's object through any path.
    fn in_param_part(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Var { var, .. } => match self.vars[var.0 as usize].storage {
                Storage::Param { index } => {
                    let owner = self.vars[var.0 as usize].owner.unwrap();
                    self.routines[owner.0 as usize].params[index].mode == ParamMode::In
                }
                _ => false,
            },
            ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => self.in_param_part(base),
            ExprKind::WithRecord(w) => self.in_withs.contains(&w.0),
            _ => false,
        }
    }

    fn call_stmt(&mut self, e: &ast::Expr) -> StmtKind {
        let (callee, args): (&ast::Expr, &[ast::Expr]) = match &e.kind {
            ast::ExprKind::Call { callee, args } => (callee, args),
            _ => (e, &[]),
        };
        if let ast::ExprKind::Name(id) = &callee.kind {
            match self.lookup(&id.name).cloned() {
                // Appendix E (pp. E-3, E-4): procedures without arguments.
                // E.2 (p. E-2): they "generate privileged instructions and
                // may only be executed from supervisor mode"; that is a
                // run-time matter, not a compile-time restriction.
                Some(Sym::Builtin(b @ (Builtin::Disable | Builtin::Enable))) => {
                    if !args.is_empty() {
                        self.error(e.span, format!("`{}` takes no arguments", id.name));
                    }
                    return StmtKind::Builtin {
                        builtin: b,
                        args: Vec::new(),
                    };
                }
                // "Discard", p. 4-62: "discard (exp) {discard is a
                // procedure.}"; exp is "Any expression, including a function
                // call".
                Some(Sym::Builtin(Builtin::Discard)) => {
                    if args.len() != 1 {
                        self.error(e.span, "`discard` takes 1 argument");
                        return StmtKind::Empty;
                    }
                    let x = self.expr(&args[0]);
                    return StmtKind::Builtin {
                        builtin: Builtin::Discard,
                        args: vec![x],
                    };
                }
                // "Write, Writeln", pp. 4-215..4-220: to the standard
                // output (a first argument `output` is that file) or to a
                // `text` file variable named first, each item with an
                // optional field width and digits.  Best effort in the
                // code (bead domain-pascal-338r, domain-c's gap 4; text
                // files: owner 2026-12-11, bead domain-pascal-6t2v).
                Some(Sym::Builtin(b @ (Builtin::Write | Builtin::Writeln))) => {
                    let mut items = args;
                    let mut file = None;
                    let mut first = None;
                    match items.first() {
                        Some(ast::Expr {
                            kind: ast::ExprKind::Name(f),
                            ..
                        }) if f.name == "output" && self.lookup("output").is_none() => {
                            items = &items[1..];
                        }
                        Some(ast::Expr {
                            kind: ast::ExprKind::FieldWidth { .. },
                            ..
                        }) => {}
                        Some(a) => {
                            let x = self.expr(a);
                            if self.file_elem(x.ty).is_some() {
                                return self.record_io(b, e.span, x, &items[1..]);
                            }
                            if matches!(self.types.kind(self.types.canon(x.ty)), TypeKind::Text) {
                                if !x.is_designator() {
                                    self.error(a.span, "a file must be a `text` variable (ref 3.12)");
                                }
                                file = Some(x);
                                items = &items[1..];
                            } else {
                                first = Some(x);
                            }
                        }
                        None => {}
                    }
                    if b == Builtin::Write && items.is_empty() {
                        self.error(e.span, "`write` needs an item to write");
                        return StmtKind::Empty;
                    }
                    let no_field = |s: &mut Self, span: Span| Expr {
                        kind: ExprKind::Const,
                        ty: s.types.builtins.integer32,
                        value: Some(ConstValue::Int(NO_FIELD)),
                        span,
                    };
                    let mut out: Vec<Expr> = file.into_iter().collect();
                    for it in items {
                        let (v, w, d) = match &it.kind {
                            ast::ExprKind::FieldWidth {
                                value,
                                width,
                                digits,
                            } => (&**value, Some(&**width), digits.as_deref()),
                            _ => (it, None, None),
                        };
                        let x = match first.take() {
                            Some(x) => x,
                            None => self.expr(v),
                        };
                        if !self.types.is_error(x.ty) && !self.writable_item(x.ty) {
                            self.error(
                                v.span,
                                "a `write` item must be an integer, real, char, boolean, \
                                 enumeration, array of char, varying string or string (ref \
                                 p. 4-215)",
                            );
                        }
                        out.push(x);
                        for f in [w, d] {
                            match f {
                                Some(f) => {
                                    let fx = self.expr(f);
                                    if !self.types.is_error(fx.ty) && !self.types.is_integer(fx.ty) {
                                        self.error(f.span, "a field width must be an integer");
                                    }
                                    out.push(fx);
                                }
                                None => out.push(no_field(self, it.span)),
                            }
                        }
                    }
                    return StmtKind::Builtin {
                        builtin: b,
                        args: out,
                    };
                }
                // "Open" p. 4-130, "Rewrite" p. 4-168, "Close" p. 4-41 on a
                // `text` file variable (ref 3.12 p. 3-48).  `open` in the
                // form SR10.2 /com/siotf and /com/bind use, four
                // arguments, the pathname and history string constants
                // (Reported by ../source: the image passes them as code
                // constants with their lengths); a name or history in a
                // variable, and the buffer size, are not supported yet.
                // Best effort, as `write` is (owner 2026-12-11, bead
                // domain-pascal-6t2v).
                Some(Sym::Builtin(
                    b @ (Builtin::Open
                    | Builtin::Rewrite
                    | Builtin::Close
                    | Builtin::Reset
                    | Builtin::Put
                    | Builtin::Get),
                )) => {
                    let want = if b == Builtin::Open { 4 } else { 1 };
                    if b == Builtin::Open && args.len() == 5 {
                        self.unsupported(
                            e.span,
                            "`open` with a buffer size (ref p. 4-130)",
                        );
                        return StmtKind::Empty;
                    }
                    // The error status is optional ("Open", p. 4-130):
                    // SR10.2 /etc/audit/audit_daemon 0x8BFA..0x8C16 passes
                    // 6 for the number of arguments and no status.
                    let no_status = b == Builtin::Open && args.len() == 3;
                    if args.len() != want && !no_status {
                        self.error(e.span, format!("`{}` takes {want} argument(s)", id.name));
                        return StmtKind::Empty;
                    }
                    let f = self.expr(&args[0]);
                    if self.types.is_error(f.ty) {
                        return StmtKind::Empty;
                    }
                    let text = matches!(self.types.kind(self.types.canon(f.ty)), TypeKind::Text);
                    if !(text || self.file_elem(f.ty).is_some()) || !f.is_designator() {
                        self.error(
                            args[0].span,
                            format!("`{}` takes a file variable (ref 3.12)", id.name),
                        );
                        return StmtKind::Empty;
                    }
                    if text && matches!(b, Builtin::Put | Builtin::Get) {
                        self.unsupported(e.span, &format!("`{}` of a `text` file", id.name));
                        return StmtKind::Empty;
                    }
                    let mut out = vec![f];
                    if b == Builtin::Open {
                        for a in &args[1..3] {
                            let x = self.expr(a);
                            if self.types.is_error(x.ty) {
                                return StmtKind::Empty;
                            }
                            if !matches!(x.value, Some(ConstValue::Str(_) | ConstValue::Char(_))) {
                                self.unsupported(
                                    a.span,
                                    "an `open` pathname or history other than a string constant \
                                     (ref p. 4-130)",
                                );
                                return StmtKind::Empty;
                            }
                            out.push(x);
                        }
                        if no_status {
                            return StmtKind::Builtin { builtin: b, args: out };
                        }
                        let st = self.expr(&args[3]);
                        if self.types.is_error(st.ty) {
                            return StmtKind::Empty;
                        }
                        if !st.is_designator()
                            || !self.types.is_integer(st.ty)
                            || self.types.size(st.ty) != 4
                        {
                            self.error(
                                args[3].span,
                                "the error status of `open` must be an integer32 variable (ref \
                                 p. 4-131)",
                            );
                            return StmtKind::Empty;
                        }
                        out.push(st);
                    }
                    return StmtKind::Builtin { builtin: b, args: out };
                }
                // "Read, Readln", p. 4-155: from the standard input (a
                // first argument `input` is that file) or a `text` variable
                // named first (SR10.2 /etc/netmain help 0x18E92; bead
                // domain-pascal-qca0i), each item a variable.  Best effort in
                // the code (owner 2026-11-26; bead domain-pascal-54tf).
                Some(Sym::Builtin(b @ (Builtin::Read | Builtin::Readln))) => {
                    let mut items = args;
                    if let Some(ast::Expr {
                        kind: ast::ExprKind::Name(f),
                        ..
                    }) = items.first()
                    {
                        if f.name == "input" && self.lookup("input").is_none() {
                            items = &items[1..];
                        }
                    }
                    if b == Builtin::Read && items.is_empty() {
                        self.error(e.span, "`read` needs a variable to read into");
                        return StmtKind::Empty;
                    }
                    let mut out = Vec::new();
                    for (i, it) in items.iter().enumerate() {
                        let x = self.expr(it);
                        if self.types.is_error(x.ty) {
                            continue;
                        }
                        if i == 0 && self.file_elem(x.ty).is_some() {
                            return self.record_io(b, e.span, x, &items[1..]);
                        }
                        if i == 0
                            && x.is_designator()
                            && matches!(self.types.kind(self.types.canon(x.ty)), TypeKind::Text)
                        {
                            if b == Builtin::Read && items.len() == 1 {
                                self.error(e.span, "`read` needs a variable to read into");
                            }
                            out.push(x);
                            continue;
                        }
                        if !x.is_designator() {
                            self.error(it.span, "a `read` item must be a variable (ref p. 4-155)");
                        } else if matches!(self.types.kind(self.types.canon(x.ty)), TypeKind::StringLit { .. })
                            || !self.writable_item(x.ty)
                            || self.types.is_pointer(x.ty)
                        {
                            self.error(
                                it.span,
                                "a `read` item must be an integer, real, char, boolean, \
                                 enumeration, array of char or varying string (ref p. 4-155)",
                            );
                        }
                        out.push(x);
                    }
                    return StmtKind::Builtin {
                        builtin: b,
                        args: out,
                    };
                }
                // "New", p. 4-117, and "Dispose", p. 4-64: the short form,
                // `new(p)` / `dispose(p)`, `p` a pointer variable.  The
                // long form's tag constants (a variant record's size) are
                // not supported yet.
                // "Append", p. 4-21: `append(dst_string, s1, ..., s9)`,
                // dst_string "A variable-length string" ("the first
                // parameter must be a variable-length string", p. 4-22),
                // each s "A variable-length string, character array, or
                // character-string constant".  Character arrays are not
                // supported yet (no site; bead domain-pascal-gttw).
                Some(Sym::Builtin(Builtin::Append)) => {
                    if !(2..=10).contains(&args.len()) {
                        self.error(
                            e.span,
                            "`append` takes a variable-length string variable and 1 to 9 \
                             strings (ref p. 4-21)",
                        );
                        return StmtKind::Empty;
                    }
                    let dst = self.expr(&args[0]);
                    if self.types.is_error(dst.ty) {
                        return StmtKind::Empty;
                    }
                    if !matches!(self.types.kind(self.types.canon(dst.ty)), TypeKind::Varying { .. })
                        || !dst.is_designator()
                    {
                        self.error(
                            args[0].span,
                            "the first argument of `append` must be a variable-length string \
                             variable (ref p. 4-22)",
                        );
                        return StmtKind::Empty;
                    }
                    if self.in_param_part(&dst) {
                        self.error(args[0].span, "Assignment to IN argument");
                        return StmtKind::Empty;
                    }
                    let mut out = vec![dst];
                    for a in &args[1..] {
                        let x = self.expr(a);
                        if self.types.is_error(x.ty) {
                            return StmtKind::Empty;
                        }
                        let varying =
                            matches!(self.types.kind(self.types.canon(x.ty)), TypeKind::Varying { .. });
                        if !varying && !matches!(x.value, Some(ConstValue::Str(_) | ConstValue::Char(_))) {
                            if self.types.char_array_len(x.ty).is_some() {
                                self.unsupported(
                                    a.span,
                                    "a character array appended to a variable-length string (ref \
                                     p. 4-21; no site)",
                                );
                            } else {
                                self.error(
                                    a.span,
                                    "`append` appends variable-length strings, character arrays \
                                     and string constants (ref p. 4-21)",
                                );
                            }
                            return StmtKind::Empty;
                        }
                        out.push(x);
                    }
                    return StmtKind::Builtin {
                        builtin: Builtin::Append,
                        args: out,
                    };
                }
                // `ptoc(string)`, `ctop(string)` ("string A variable-length
                // string", pp. 4-149, 4-61), which they change.
                Some(Sym::Builtin(b @ (Builtin::Ptoc | Builtin::Ctop))) => {
                    let [a] = &args[..] else {
                        self.error(
                            e.span,
                            format!("`{}` takes a variable-length string variable (ref pp. 4-61, 4-149)", id.name),
                        );
                        return StmtKind::Empty;
                    };
                    let s = self.expr(a);
                    if self.types.is_error(s.ty) {
                        return StmtKind::Empty;
                    }
                    if !matches!(self.types.kind(self.types.canon(s.ty)), TypeKind::Varying { .. })
                        || !s.is_designator()
                    {
                        self.error(
                            a.span,
                            format!("`{}` takes a variable-length string variable (ref pp. 4-61, 4-149)", id.name),
                        );
                        return StmtKind::Empty;
                    }
                    if self.in_param_part(&s) {
                        self.error(a.span, "Assignment to IN argument");
                        return StmtKind::Empty;
                    }
                    return StmtKind::Builtin { builtin: b, args: vec![s] };
                }
                Some(Sym::Builtin(b @ (Builtin::New | Builtin::Dispose))) => {
                    if args.is_empty() {
                        self.error(e.span, format!("`{}` takes a pointer variable", id.name));
                        return StmtKind::Empty;
                    }
                    let x = self.expr(&args[0]);
                    if self.types.is_error(x.ty) {
                        return StmtKind::Empty;
                    }
                    if !matches!(self.types.kind(x.ty), TypeKind::Pointer { .. }) || !x.is_designator()
                    {
                        self.error(
                            args[0].span,
                            format!("`{}` takes a pointer variable", id.name),
                        );
                        return StmtKind::Empty;
                    }
                    if self.in_param_part(&x) {
                        self.error(args[0].span, "Assignment to IN argument");
                        return StmtKind::Empty;
                    }
                    let mut out = vec![x];
                    if args.len() > 1 {
                        // The long form, `new(p, tag1, ..., tagN)` (ref
                        // "New", pp. 4-117..4-118; "Dispose", p. 4-64): the
                        // size of the fixed part and the variants the tag
                        // constants select, passed on as a second argument.
                        let target = match self.types.kind(out[0].ty) {
                            TypeKind::Pointer { target } => *target,
                            _ => unreachable!("checked above"),
                        };
                        let mut tags = Vec::new();
                        for a in &args[1..] {
                            let t = self.expr(a);
                            match t.value.as_ref().and_then(|v| v.ordinal()) {
                                Some(n) => tags.push(n),
                                None if self.types.is_error(t.ty) => return StmtKind::Empty,
                                None => {
                                    self.error(a.span, "a tag of `new` must be a constant (ref p. 4-117)");
                                    return StmtKind::Empty;
                                }
                            }
                        }
                        let Some(size) = self.types.variant_size(target, &tags) else {
                            self.error(
                                e.span,
                                "the tags of `new` must select variants of the record it allocates \
                                 (ref p. 4-118: no more tags than its tag fields)",
                            );
                            return StmtKind::Empty;
                        };
                        let int = self.types.builtins.integer32;
                        out.push(self.konst(ConstValue::Int(size as i64), int, e.span));
                    }
                    return StmtKind::Builtin { builtin: b, args: out };
                }
                Some(Sym::Routine(r)) => {
                    if self.routines[r.0 as usize].kind == RoutineKind::Function {
                        self.error(
                            callee.span,
                            format!("function `{}` called as a procedure", id.name),
                        );
                    }
                    let call = self.call_args(
                        Callee::Routine(r),
                        r_sig(&self.routines[r.0 as usize]),
                        args,
                        e.span,
                    );
                    return StmtKind::Call(call);
                }
                // A routine parameter called by its name (ref 5.4): a call
                // through the routine pointer it holds.
                Some(Sym::Var(v)) if self.routine_params.contains(&v) => {
                    let p = self.var_ref(v, callee.span);
                    if let TypeKind::RoutinePointer(sig) = self.types.kind(p.ty).clone() {
                        if sig.result.is_some() {
                            self.error(callee.span, "function parameter called as a procedure");
                        }
                        let params = self.sig_params(&sig);
                        let call =
                            self.call_args(Callee::Pointer(Box::new(p)), params, args, e.span);
                        return StmtKind::Call(call);
                    }
                }
                Some(Sym::Builtin(_)) => {
                    self.error(callee.span, format!("`{}` is a function", id.name));
                    return StmtKind::Empty;
                }
                None => {
                    self.error(callee.span, format!("undefined identifier `{}`", id.name));
                    return StmtKind::Empty;
                }
                _ => {}
            }
        }
        // A call through a procedure pointer: `p^(args)` or `p^`.
        if let ast::ExprKind::Deref(inner) = &callee.kind {
            let p = self.expr(inner);
            if let TypeKind::RoutinePointer(sig) = self.types.kind(p.ty).clone() {
                if self.call_result_deref(&p, callee.span) {
                    return StmtKind::Empty;
                }
                if sig.result.is_some() {
                    self.error(callee.span, "function pointer called as a procedure");
                }
                let params = self.sig_params(&sig);
                let call = self.call_args(Callee::Pointer(Box::new(p)), params, args, e.span);
                return StmtKind::Call(call);
            }
        }
        self.error(e.span, "procedure call expected");
        StmtKind::Empty
    }

    fn case(
        &mut self,
        expr: &ast::Expr,
        arms: &[ast::CaseArm],
        otherwise: Option<&[ast::Stmt]>,
    ) -> StmtKind {
        let x = self.expr(expr);
        if !self.types.is_ordinal(x.ty) && !self.types.is_error(x.ty) {
            self.error(expr.span, "case selector must be ordinal");
        }
        let mut seen = HashMap::new();
        let mut out = Vec::new();
        for arm in arms {
            let mut labels = Vec::new();
            for l in &arm.labels {
                let e = self.expr(l);
                if !self.ordinal_compatible(e.ty, x.ty) {
                    self.error(l.span, "case label does not match the selector type");
                }
                match e.value.as_ref().and_then(|v| v.ordinal()) {
                    Some(o) => {
                        // Message 46 (p. 9-11): "ERROR Constant has already
                        // occurred as a CASE constant on line number."
                        match seen.entry(o) {
                            Entry::Vacant(first) => {
                                first.insert(l.span);
                                labels.push(o);
                            }
                            Entry::Occupied(first) => {
                                let first = *first.get();
                                self.error(
                                    l.span,
                                    "constant has already occurred as a case constant (message \
                                     46, p. 9-11)",
                                );
                                self.error(first, "the first case label with that constant");
                            }
                        }
                    }
                    None => {
                        if !self.types.is_error(e.ty) {
                            self.error(l.span, "case label must be a constant")
                        }
                    }
                }
            }
            out.push(CaseArm {
                labels,
                stmt: self.stmt(&arm.stmt),
            });
        }
        StmtKind::Case {
            expr: x,
            arms: out,
            otherwise: otherwise.map(|ss| ss.iter().map(|s| self.stmt(s)).collect()),
        }
    }

    /// `with` (ref pp. 4-211..4-214): each item opens a scope with the
    /// record's fields, or binds the alias (p. 4-212).
    fn with(&mut self, items: &[ast::WithItem], body: &ast::Stmt) -> StmtKind {
        let mut bound = Vec::new();
        let mut pushed = 0;
        for it in items {
            // `with f do` inside function f: its result variable (Reported
            // by ../source: db's eval find_add_symbol fills its record
            // result so), as `f.a := x` ([`Self::result_designator`]).
            let r = match &it.record.kind {
                ast::ExprKind::Name(_) | ast::ExprKind::Index { .. } | ast::ExprKind::Field { .. } => {
                    match self.result_designator(&it.record) {
                        Some(r) => r,
                        None => self.expr(&it.record),
                    }
                }
                _ => self.expr(&it.record),
            };
            let wid = WithId(self.next_with);
            self.next_with += 1;
            if self.in_param_part(&r) {
                self.in_withs.insert(wid.0);
            }
            let rec = match self.types.kind(r.ty) {
                TypeKind::Record(rec) => Some(rec.clone()),
                TypeKind::Error => None,
                _ => {
                    self.error(it.record.span, "with needs a record");
                    None
                }
            };
            if !r.is_designator() && r.transfers_variable() {
                // Open question 46 ([`Self::assign_target`]).
                self.unsupported(
                    it.record.span,
                    "`with` over a type transfer of a variable or a field or element of one \
                     (whether it is a variable: open question 46, ref p. 4-197)",
                );
            } else if !r.is_designator()
                && !self.types.is_error(r.ty)
                && !(matches!(r.kind, ExprKind::Call(_)) && rec.is_some())
            {
                // A call's record result is accepted (db's asm `with
                // find_add_symbol(...) do`; `dpc-ir` binds its temporary).
                self.error(it.record.span, "with needs a record variable");
            }
            let mut scope = Scope::default();
            match (&it.alias, rec) {
                (Some(alias), _) => {
                    scope.names.insert(
                        alias.name.clone(),
                        Sym::WithAlias {
                            with: wid,
                            rec_ty: r.ty,
                            span: it.record.span,
                        },
                    );
                }
                (None, Some(rec)) => {
                    for f in rec.all_fields() {
                        scope.names.insert(
                            f.name.clone(),
                            Sym::WithField {
                                with: wid,
                                rec_ty: r.ty,
                                span: it.record.span,
                            },
                        );
                    }
                }
                (None, None) => {}
            }
            self.scopes.push(scope);
            pushed += 1;
            bound.push((wid, r));
        }
        let body = Box::new(self.stmt(body));
        for _ in 0..pushed {
            self.scopes.pop();
        }
        StmtKind::With { items: bound, body }
    }

    // -----------------------------------------------------------------
    // Expressions
    // -----------------------------------------------------------------

    fn error_expr(&self, span: Span) -> Expr {
        Expr {
            kind: ExprKind::Const,
            ty: self.types.builtins.error,
            value: None,
            span,
        }
    }

    fn konst(&mut self, value: ConstValue, ty: TypeId, span: Span) -> Expr {
        Expr {
            kind: ExprKind::Const,
            ty,
            value: Some(value),
            span,
        }
    }

    /// The type of an integer constant: integer16 if it fits, else
    /// integer32 (ref 3.2.3 p. 3-5: constants are held as 32 bits; their
    /// range is -2147483648..+2147483647), else dpc's integer64
    /// ([`TypeKind::Integer64`], not in the reference).
    fn int_const(&mut self, v: i64, span: Span) -> Expr {
        let b = self.types.builtins;
        let ty = if (-32768..=32767).contains(&v) {
            b.integer16
        } else if (i32::MIN as i64..=i32::MAX as i64).contains(&v) {
            b.integer32
        } else {
            b.integer64
        };
        self.konst(ConstValue::Int(v), ty, span)
    }

    /// An integer constant `v`, or an error when it overflowed 64 bits.
    fn int_const_checked(&mut self, v: Option<i64>, span: Span) -> Expr {
        match v {
            Some(v) => self.int_const(v, span),
            None => {
                self.error(span, "integer constant out of range (more than 64 bits)");
                self.error_expr(span)
            }
        }
    }

    fn string_type(&mut self, len: u32) -> TypeId {
        if let Some(t) = self.string_types.get(&len) {
            return *t;
        }
        let t = self.new_type(TypeKind::StringLit { len });
        self.string_types.insert(len, t);
        t
    }

    pub(crate) fn expr(&mut self, e: &ast::Expr) -> Expr {
        use ast::ExprKind as E;
        let span = e.span;
        match &e.kind {
            E::Int(v) => {
                // ref 3.2.3 p. 3-5: "You can specify an integer constant
                // anywhere in the range -2147483648 to +2147483647"; ref
                // 3.4 NOTE p. 3-10: "constants larger than 2147483647 are
                // not valid".  dpc's integer64 extends the range to 64
                // bits (owner, 2026-11-12; such a constant is an
                // integer64).  `-2147483648` and `-9223372036854775808` are
                // [`Checker::unary`]'s.
                if *v > i64::MAX as u64 {
                    self.error(
                        span,
                        "integer constant out of range: larger than an integer64 \
                         (9223372036854775807)",
                    );
                    return self.error_expr(span);
                }
                self.int_const(*v as i64, span)
            }
            E::BasedInt(v) => {
                // ref 3.4 NOTE p. 3-10: "constants with an explicit base
                // with the signed bit set ... the compiler treats them as
                // negative numbers (for example, 16#FFFFFFFF)": the
                // literal is a 32-bit pattern.  One wider than 32 bits is
                // dpc's integer64 (not in the reference), a 64-bit
                // pattern, negative when bit 63 is set.
                if *v > u32::MAX as u64 {
                    return self.int_const(*v as i64, span);
                }
                let mut c = self.int_const(*v as u32 as i32 as i64, span);
                if *v >= 1 << 31 {
                    c.ty = self.types.builtins.pattern32;
                }
                c
            }
            // A real constant (ref 2.1.2, p. 2-3): a double, as the
            // DOMAIN C compiler's 8-byte inline constants are (reported by
            // domain-c: `round(n * 0.9)`'s `dmul_i`); a single where one
            // is stored (bead domain-pascal-338r, gap 7).
            E::Real(text) => match text.to_ascii_lowercase().parse::<f64>() {
                Ok(v) => self.real_const(v, self.types.builtins.double, span),
                Err(_) => {
                    self.error(span, format!("malformed real constant `{text}`"));
                    self.error_expr(span)
                }
            },
            E::FieldWidth { .. } => {
                self.error(
                    span,
                    "a field width (`:`) is allowed only in `write` and `writeln` (ref p. 4-215)",
                );
                self.error_expr(span)
            }
            E::Str(parts) => self.string(parts, span),
            E::Name(_) => self.name_expr(e),
            E::Set(elems) => self.set_cons(elems, span),
            E::Unary { op, operand } => self.unary(*op, operand, span),
            E::Binary { op, lhs, rhs } => self.binary(*op, lhs, rhs, span),
            E::Call { callee, args } => self.call_expr(callee, args, span),
            E::Index { base, indices } => {
                let at_addr = self.addr_operand == Some(span);
                if at_addr {
                    self.addr_operand = None;
                }
                let mut b = self.expr(base);
                for (k, ix) in indices.iter().enumerate() {
                    self.lenient_index = at_addr && k + 1 == indices.len();
                    b = self.index(b, ix, span);
                }
                b
            }
            E::Field { base, field } => {
                let b = self.expr(base);
                self.field(b, field, span)
            }
            E::Deref(inner) => {
                let p = self.expr(inner);
                // `xp^` of a function pointer with no argument list calls
                // it (ref "Invoking Procedure and Function Pointers",
                // p. 4-145: `flag := xp^`).
                if let TypeKind::RoutinePointer(sig) = self.types.kind(p.ty).clone() {
                    if self.call_result_deref(&p, span) {
                        return self.error_expr(span);
                    }
                    let Some(res) = sig.result else {
                        self.error(span, "procedure pointer used as a value");
                        return self.error_expr(span);
                    };
                    let params = self.sig_params(&sig);
                    let call = self.call_args(Callee::Pointer(Box::new(p)), params, &[], span);
                    return Expr {
                        kind: ExprKind::Call(call),
                        ty: res,
                        value: None,
                        span,
                    };
                }
                let ty = match self.types.kind(p.ty) {
                    TypeKind::Pointer { target } => *target,
                    TypeKind::Error => p.ty,
                    TypeKind::UnivPtr => {
                        self.error(span, "a univ_ptr cannot be dereferenced");
                        self.types.builtins.error
                    }
                    _ => {
                        self.error(span, "only a pointer can be dereferenced");
                        self.types.builtins.error
                    }
                };
                Expr {
                    kind: ExprKind::Deref(Box::new(p)),
                    ty,
                    value: None,
                    span,
                }
            }
            E::Paren(inner) => {
                let mut x = self.expr(inner);
                x.span = span;
                x
            }
        }
    }

    fn string(&mut self, parts: &[ast::StrPart], span: Span) -> Expr {
        let mut bytes = Vec::new();
        for p in parts {
            match p {
                ast::StrPart::Text(t) => {
                    for ch in t.chars() {
                        let c = ch as u32;
                        if c > 255 {
                            self.error(span, "character outside ISO Latin-1");
                        }
                        bytes.push(c as u8);
                    }
                }
                ast::StrPart::Code(e) => {
                    // ref 2.1.5.1 p. 2-5.
                    match self.const_int(e) {
                        Some(v) if (0..=255).contains(&v) => bytes.push(v as u8),
                        Some(_) => self.error(e.span, "character code out of range"),
                        None => {}
                    }
                }
            }
        }
        if bytes.len() == 1 {
            let c = self.types.builtins.char;
            return self.konst(ConstValue::Char(bytes[0]), c, span);
        }
        let ty = self.string_type(bytes.len() as u32);
        self.konst(ConstValue::Str(bytes), ty, span)
    }

    fn name_expr(&mut self, e: &ast::Expr) -> Expr {
        let span = e.span;
        let ast::ExprKind::Name(id) = &e.kind else {
            return self.expr(e);
        };
        let Some(sym) = self.lookup(&id.name).cloned() else {
            self.error(span, format!("undefined identifier `{}`", id.name));
            return self.error_expr(span);
        };
        match sym {
            Sym::Const { value, ty } => self.konst(value, ty, span),
            // A function parameter without parameters, named in an
            // expression: a call of it (ref 5.4's example, `cube := a * a
            // * a`).
            Sym::Var(v) if self.routine_params.contains(&v) => {
                let p = self.var_ref(v, span);
                match self.types.kind(p.ty).clone() {
                    TypeKind::RoutinePointer(sig) if sig.params.is_empty() => {
                        let Some(res) = sig.result else {
                            self.error(span, "procedure parameter used as a value");
                            return self.error_expr(span);
                        };
                        let call = self.call_args(Callee::Pointer(Box::new(p)), Vec::new(), &[], span);
                        Expr {
                            kind: ExprKind::Call(call),
                            ty: res,
                            value: None,
                            span,
                        }
                    }
                    _ => p,
                }
            }
            Sym::Var(v) => self.var_ref(v, span),
            Sym::WithField {
                with,
                rec_ty,
                span: with_span,
            } => {
                self.with_hiding_warning(id, with, with_span, span);
                let base = Expr {
                    kind: ExprKind::WithRecord(with),
                    ty: rec_ty,
                    value: None,
                    span,
                };
                self.field(base, id, span)
            }
            Sym::WithAlias {
                with,
                rec_ty,
                span: with_span,
            } => {
                self.with_hiding_warning(id, with, with_span, span);
                Expr {
                    kind: ExprKind::WithRecord(with),
                    ty: rec_ty,
                    value: None,
                    span,
                }
            }
            Sym::Routine(r) => {
                // A parameterless function call (standard Pascal).
                if self.routines[r.0 as usize].kind == RoutineKind::Procedure {
                    self.error(span, format!("procedure `{}` used as a value", id.name));
                    return self.error_expr(span);
                }
                self.call_expr_routine(r, &[], span)
            }
            Sym::Type(_) => {
                self.error(span, format!("type `{}` used as a value", id.name));
                self.error_expr(span)
            }
            // Without a file, the standard input ("Eof", p. 4-73; "Eoln",
            // p. 4-75).
            Sym::Builtin(b @ (Builtin::Eof | Builtin::Eoln)) => self.builtin_fn(b, &id.name, &[], span),
            Sym::Builtin(_) => {
                self.error(span, format!("`{}` needs arguments", id.name));
                self.error_expr(span)
            }
            Sym::Options(_) | Sym::Attributes(_) | Sym::Label(_) => {
                self.error(span, format!("`{}` is not a value", id.name));
                self.error_expr(span)
            }
        }
    }

    fn var_ref(&mut self, v: VarId, span: Span) -> Expr {
        let var = &self.vars[v.0 as usize];
        let uplevel = match var.owner {
            Some(o) => self.cur_level() - self.routines[o.0 as usize].level,
            None => 0,
        };
        if var.owner.is_none() {
            if let Some(c) = self.ctx.last() {
                let refs = &mut self.routines[c.id.0 as usize].static_refs;
                if !refs.iter().any(|&(x, _)| x == v) {
                    refs.push((v, span));
                }
            }
        }
        Expr {
            kind: ExprKind::Var { var: v, uplevel },
            ty: var.ty,
            value: None,
            span,
        }
    }

    /// A field of a packed record that is not a whole object of its type
    /// at an address the type can be accessed at (ref 3.10.7): its bits
    /// are part of a byte, word or longword and it has no address of its
    /// own.  See [`crate::types::BitPos::is_whole_object`].
    pub(crate) fn is_bit_field(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Field { bits: Some(b), .. } => {
                !self.types.is_error(e.ty)
                    && !b.is_whole_object(self.types.size(e.ty), self.types.unaligned_access)
            }
            _ => false,
        }
    }

    fn field(&mut self, base: Expr, field: &ast::Ident, span: Span) -> Expr {
        let rec = match self.types.kind(base.ty) {
            TypeKind::Record(r) => r,
            TypeKind::Error => return self.error_expr(span),
            // A varying string's `length` and `body` fields, "using the
            // same syntax and semantics you would use for a normal
            // record" (ref 3.11.2, p. 3-45; bead domain-pascal-cze5).
            TypeKind::Varying { .. } => {
                let (length, body) = self.varying_fields(base.ty);
                let (ty, offset) = match field.name.as_str() {
                    "length" => (length, 0),
                    "body" => (body, 2),
                    _ => {
                        self.error(
                            field.span,
                            format!(
                                "no field `{}` (a varying string has `length` and `body`, \
                                 ref 3.11.2, p. 3-45)",
                                field.name
                            ),
                        );
                        return self.error_expr(span);
                    }
                };
                return Expr {
                    kind: ExprKind::Field {
                        base: Box::new(base),
                        name: field.name.clone(),
                        offset,
                        bits: None,
                    },
                    ty,
                    value: None,
                    span,
                };
            }
            _ => {
                self.error(span, "only a record has fields");
                return self.error_expr(span);
            }
        };
        match rec.field(&field.name) {
            Some(f) => {
                let (ty, offset, bits) = (f.ty, f.offset, f.bits);
                let ty = match bits {
                    Some(b) if b.whole_bytes() == Some(1) => self.byte_field_type(ty),
                    _ => ty,
                };
                Expr {
                    kind: ExprKind::Field {
                        base: Box::new(base),
                        name: field.name.clone(),
                        offset,
                        bits,
                    },
                    ty,
                    value: None,
                    span,
                }
            }
            None => {
                self.error(field.span, format!("no field `{}`", field.name));
                self.error_expr(span)
            }
        }
    }

    /// The field types of the varying string type `ty` (ref 3.11.2,
    /// p. 3-45, the declaration a `varying[max] of char` stands for):
    /// `length : 0..65535` (a word, 5.3.4.1) and `body : packed
    /// array[1..max] of char`.  One pair per varying type, so that two
    /// references to the bodies of one type have the same type.
    fn varying_fields(&mut self, ty: TypeId) -> (TypeId, TypeId) {
        if let Some(&t) = self.varying_fields.get(&ty) {
            return t;
        }
        let TypeKind::Varying { max, elem } = *self.types.kind(ty) else {
            unreachable!("varying_fields of a non-varying type")
        };
        let length = self.new_type(TypeKind::Subrange {
            base: self.types.builtins.integer32,
            lo: 0,
            hi: 65535,
        });
        let index = self.new_type(TypeKind::Subrange {
            base: self.types.builtins.integer16,
            lo: 1,
            hi: max as i64,
        });
        let body = self.new_type(TypeKind::Array {
            index,
            elem,
            packed: true,
        });
        self.varying_fields.insert(ty, (length, body));
        (length, body)
    }

    /// The type of a packed record field of type `ty` that takes the 8
    /// bits of one byte (ref 3.10.7 Table 3-3, p. 3-36): a set of 0..7
    /// (`set of 0..7` alone is a word, 3.9.3), an integer subrange of 8
    /// bits (`0..255`, `-128..127`, stored in a word unpacked, 3.8.1).
    /// It is the byte as an object of `ty` with a size attribute of a byte
    /// (`[byte] set of 0..7`, `[byte] 0..255`; [`TypeTable::sized`],
    /// compatible with `ty`), read and written as one, member k of a set
    /// at bit k.  Image: a set, XPD_$RESET_PTRACE_OPTS 0xE5B15E `clr.b
    /// (12,A0)`, XPD_$INHERIT_PTRACE_OPTIONS 0xE5B17C `btst #3,(13,A0)`;
    /// a subrange, `status_$t.modc` read as `clr.w D0; move.b (1,A0),D0`
    /// (0xE1AAB8), DBUF's `e_flags.block_type := 0` as `clr.b (13,A2)`
    /// (0xE3AC6A).  Any other type keeps its own (a char is a byte; an
    /// enumeration of 129..256 values is not seen).
    fn byte_field_type(&mut self, ty: TypeId) -> TypeId {
        if self.types.size(ty) <= 1
            || !(matches!(self.types.kind(ty), TypeKind::Set { .. }) || self.types.is_integer(ty))
        {
            return ty;
        }
        if let Some(&t) = self.byte_fields.get(&ty) {
            return t;
        }
        let t = self.types.sized(ty, 8);
        self.byte_fields.insert(ty, t);
        t
    }

    fn index(&mut self, base: Expr, ix: &ast::Expr, span: Span) -> Expr {
        let lenient = std::mem::take(&mut self.lenient_index);
        let i = self.expr(ix);
        let mut str_len = None;
        let (index, elem) = match self.types.kind(base.ty) {
            TypeKind::Array { index, elem, .. } => (*index, *elem),
            // A string constant indexed as the `array[1..n] of char` its
            // cell holds (Reported by ../source: SR10.2 /com/send_alarm
            // send_messages, `for i := 1 to 31 do home[rec.name.len + i] :=
            // user_mbx[i]`, `lea (0x9edc,PC),A0; ...; move.b
            // (-1,A0,D1.w),...` from the code section).  The reference does
            // not say a constant may be indexed: dpc's reading of the image,
            // best effort.
            TypeKind::StringLit { len } if base.value.is_some() => {
                let len = *len as i64;
                if let Err(d) = dpc_syntax::diag::best_effort(Diagnostic::error(
                    span,
                    "indexing a string constant (its code-section cell as an `array[1..n] of \
                     char`; not in the reference) is not supported yet",
                )) {
                    self.errors.push(d);
                    return self.error_expr(span);
                }
                str_len = Some(len);
                (self.types.builtins.integer16, self.types.builtins.char)
            }
            TypeKind::Error => return self.error_expr(span),
            TypeKind::Varying { .. } => {
                self.unsupported(span, "indexing a varying string");
                return self.error_expr(span);
            }
            _ => {
                self.error(span, "only an array can be indexed");
                return self.error_expr(span);
            }
        };
        if !self.ordinal_compatible(i.ty, index) {
            self.error(ix.span, "index has the wrong type");
        }
        let range = match str_len {
            Some(n) => Some((1, n)),
            None => self.types.ordinal_range(index),
        };
        let lo = range.map_or(0, |r| r.0);
        if let Some(k) = i.value.as_ref().and_then(|v| v.ordinal()) {
            if let Some((lo, hi)) = range {
                if k < lo || k > hi {
                    // Best effort: the last index of `addr`'s operand (a
                    // C-style end pointer, `addr(a[hi + 1])`,
                    // rem_file/server.pas): the address computed from the
                    // index as for any other; no element is accessed.
                    // Any access stays an error, as does `--strict`.
                    let warned = lenient
                        && dpc_syntax::diag::best_effort(Diagnostic::error(
                            ix.span,
                            "a constant index out of range in the operand of `addr` (an \
                             address past the array, computed from the index) is not \
                             supported yet",
                        ))
                        .is_ok();
                    if !warned {
                        self.error(ix.span, "index out of range");
                    }
                }
            }
        }
        // A constant element of a string constant: that char.
        if let (Some(_), Some(ConstValue::Str(bytes)), Some(k)) = (
            str_len,
            &base.value,
            i.value.as_ref().and_then(|v| v.ordinal()),
        ) {
            if let Some(&b) = usize::try_from(k - 1).ok().and_then(|j| bytes.get(j)) {
                return self.konst(ConstValue::Char(b), elem, span);
            }
        }
        // The stride (`TypeTable::stride`): the element's size, rounded up
        // for a record raised by Apollo's 1988-10 rule.
        let elem_size = self.types.stride(elem);
        let elem_bits = self.types.packed_elem_bits(base.ty);
        Expr {
            kind: ExprKind::Index {
                base: Box::new(base),
                index: Box::new(i),
                lo,
                elem_size,
                elem_bits,
            },
            ty: elem,
            value: None,
            span,
        }
    }

    /// The type of a set constructor: a set of the elements' host type;
    /// integer elements give `set of 0..hi`, `hi` the largest constant
    /// member, or 1023 (the largest set, ref 3.9.3) if any element is not
    /// constant.  `[]` is a set of the error type, compatible with every
    /// set.
    fn set_cons(&mut self, elems: &[ast::SetElem], span: Span) -> Expr {
        let mut out = Vec::new();
        let mut host: Option<TypeId> = None;
        let mut all_const = true;
        let mut members = Vec::new();
        let mut max = 0i64;
        for el in elems {
            let lo = self.expr(&el.lo);
            let hi = el.hi.as_ref().map(|h| self.expr(h));
            for x in std::iter::once(&lo).chain(hi.as_ref()) {
                match self.types.ordinal_base(x.ty) {
                    Some(b) => {
                        let b = if self.types.is_integer(b) {
                            self.types.builtins.integer16
                        } else {
                            b
                        };
                        match host {
                            None => host = Some(b),
                            Some(h) if h != b => {
                                self.error(x.span, "set elements have different types")
                            }
                            _ => {}
                        }
                    }
                    None => {
                        if !self.types.is_error(x.ty) {
                            self.error(x.span, "set elements must be ordinal");
                        }
                    }
                }
            }
            let l = lo.value.as_ref().and_then(|v| v.ordinal());
            let h = match &hi {
                Some(h) => h.value.as_ref().and_then(|v| v.ordinal()),
                None => l,
            };
            match (l, h) {
                (Some(l), Some(h)) => {
                    if l < 0 || h > 1023 {
                        self.error(el.lo.span, "set element out of range 0..1023 (ref 3.9.3)");
                    } else {
                        members.extend(l..=h);
                        max = max.max(h);
                    }
                }
                _ => all_const = false,
            }
            out.push((lo, hi));
        }
        let elem = match host {
            None => self.types.builtins.error,
            Some(h) if self.types.is_integer(h) => {
                let hi = if all_const { max } else { 1023 };
                self.new_type(TypeKind::Subrange {
                    base: self.types.builtins.integer16,
                    lo: 0,
                    hi,
                })
            }
            Some(h) => h,
        };
        let ty = self.new_type(TypeKind::Set { elem });
        if all_const {
            members.sort_unstable();
            members.dedup();
            return self.konst(ConstValue::Set(members), ty, span);
        }
        Expr {
            kind: ExprKind::SetCons(out),
            ty,
            value: None,
            span,
        }
    }

    fn unary(&mut self, op: UnOp, operand: &ast::Expr, span: Span) -> Expr {
        // `-2147483648` (ref 3.2.3 p. 3-5, the least integer constant;
        // 3.4 p. 3-10: `signed_32 = -2147483648..2147483647`): the
        // decimal literal alone does not fit 32 bits (ref 2.1.2 p. 2-2:
        // "The first character of an integer must be a positive sign (+),
        // a negative sign (-), or a digit").  A based `16#80000000` is
        // already -2147483648 (3.4 NOTE), so `-16#80000000` is
        // +2147483648, out of range like any other overflow.
        if let (UnOp::Neg, ast::ExprKind::Int(v)) = (op, &operand.kind) {
            if *v == 1 << 31 {
                return self.int_const(i32::MIN as i64, span);
            }
            if *v == 1 << 63 {
                return self.int_const(i64::MIN, span);
            }
        }
        let x = self.expr(operand);
        if self.types.is_error(x.ty) {
            return self.error_expr(span);
        }
        let (ty, value) = match op {
            UnOp::Not => {
                if !self.types.is_boolean(x.ty) {
                    self.error(span, "`not` needs a boolean operand");
                    return self.error_expr(span);
                }
                let v = match &x.value {
                    Some(ConstValue::Bool(b)) => Some(ConstValue::Bool(!b)),
                    _ => None,
                };
                (self.types.builtins.boolean, v)
            }
            UnOp::Neg | UnOp::Plus if self.is_real(x.ty) => {
                if let Some(v) = x.value.as_ref().and_then(|v| v.number()) {
                    let v = if op == UnOp::Neg { -v } else { v };
                    return self.real_const(v, x.ty, span);
                }
                (x.ty, None)
            }
            UnOp::BitNot | UnOp::Neg | UnOp::Plus => {
                if !self.types.is_integer(x.ty) {
                    self.error(span, "operator needs an integer operand");
                    return self.error_expr(span);
                }
                let base = self.types.ordinal_base(x.ty).unwrap();
                match &x.value {
                    Some(ConstValue::Int(v)) => {
                        let wide = base == self.types.builtins.integer64;
                        let r = match op {
                            // ~ on a constant: complement within its 32-bit
                            // representation (ref 3.2.3), or 64 bits for
                            // an integer64.
                            UnOp::BitNot if wide => Some(!v),
                            UnOp::BitNot => Some(!(*v as i32) as i64),
                            UnOp::Neg => v.checked_neg(),
                            _ => Some(*v),
                        };
                        return self.int_const_checked(r, span);
                    }
                    _ => (base, None),
                }
            }
        };
        Expr {
            kind: ExprKind::Unary {
                op,
                operand: Box::new(x),
            },
            ty,
            value,
            span,
        }
    }

    /// The type of `lshft(x, n)` and `rshft(x, n)` (owner's ruling,
    /// reference-clarifications "Lshft of a 16-bit operand; the sign of a
    /// shift of an unsigned word"; "Rshft", p. 4-171): an operand smaller
    /// than 32 bits is expanded to 32 bits by its sign (a `0..65535` or
    /// `[byte] 0..255` value with zeros) and shifted, the result an
    /// integer32, narrowed only where it is stored into a smaller
    /// target; the shift of an unsigned run-time value is unsigned (ref
    /// 4.3.3, pp. 4-6..4-7: compares, `div` and `mod` in their unsigned
    /// forms), the type an `integer32` subrange `0..2147483647` as for
    /// any unsigned longword (bead domain-pascal-4rfc).  `arshft`
    /// likewise ("expands num to a 32-bit integer, performs the shift",
    /// p. 4-29; bead domain-pascal-vik2).
    fn shift_result(&mut self, x: &Expr) -> TypeId {
        let bi = self.types.builtins;
        // dpc's integer64: shifted at 64 bits.
        if self.types.ordinal_base(x.ty) == Some(bi.integer64) {
            return bi.integer64;
        }
        if x.value.is_some() || !self.types.unsigned_integer(x.ty) {
            return bi.integer32;
        }
        self.shift_result_unsigned()
    }

    /// The `integer32` subrange `0..2147483647` of [`Self::unsigned32`].
    fn shift_result_unsigned(&mut self) -> TypeId {
        let bi = self.types.builtins;
        match self.unsigned32 {
            Some(t) => t,
            None => {
                let t = self.new_type(TypeKind::Subrange {
                    base: bi.integer32,
                    lo: 0,
                    hi: 0x7fff_ffff,
                });
                self.unsigned32 = Some(t);
                t
            }
        }
    }

    /// The type of `abs(x)` of a run-time integer `x` ("Abs", p. 4-12:
    /// "an integer value"): a non-negative subrange, which the image
    /// treats as unsigned (codegen-patterns 8, "abs"; the "Max"/"Min"
    /// entries, pp. 4-111, 4-113: "The unsigned scalar data types are
    /// non-negative subranges of integers").  Of a 32-bit `x`,
    /// `0..2147483647` (p. 4-12: "number cannot be -2147483648"), compared
    /// unsigned with constants and unsigned longwords (TIME_$ADJUST_TIME_
    /// OF_DAY 0xE168FA `cmpi.l #8000,D0; bls`, LOCATE_SERVER 0xE4A44E
    /// `cmp.l (0x20,A5),D0; bls`).  Of a 16-bit `x`, `0..32767` stored in
    /// a word with an `integer32` host, unsigned as `0..65535` is (its
    /// sums in 32 bits, zero-extended: TPAD_$DATA 0xE69284 `clr.l D0;
    /// ...; move.w D5w,D0w; addi.l #0xa,D0`, 0xE6976A..0xE69778; compared
    /// unsigned with a constant, 0xE69674 `cmpi.w #0x5,D0w; bls`); its
    /// compare with a signed word is `dpc-ir`'s (`widen_operands`).
    fn abs_result(&mut self, x: TypeId) -> TypeId {
        let bi = self.types.builtins;
        // dpc's integer64: an integer64 (-2**63 has no positive
        // counterpart, as -2147483648 has none in 32 bits, p. 4-12).
        if self.int_result(x, bi.integer16) == bi.integer64 {
            return bi.integer64;
        }
        if self.int_result(x, bi.integer16) == bi.integer32 {
            return self.shift_result_unsigned();
        }
        match self.abs16 {
            Some(t) => t,
            None => {
                let t = self.new_type(TypeKind::Subrange {
                    base: bi.integer32,
                    lo: 0,
                    hi: 32767,
                });
                self.abs16 = Some(t);
                t
            }
        }
    }

    /// The wider of two integer types (ref 4.3.1 p. 4-5: 16-bit operands
    /// are expanded to 32 bits when necessary; an integer64 operand makes
    /// the operation 64-bit).
    fn int_result(&self, a: TypeId, b: TypeId) -> TypeId {
        let bi = self.types.builtins;
        let kind = |t: TypeId| self.types.ordinal_base(t).map(|x| self.types.kind(x));
        if [a, b]
            .iter()
            .any(|&t| matches!(kind(t), Some(TypeKind::Integer64)))
        {
            bi.integer64
        } else if [a, b]
            .iter()
            .any(|&t| matches!(kind(t), Some(TypeKind::Integer32)))
        {
            bi.integer32
        } else {
            bi.integer16
        }
    }

    /// Whether a value of type `t` can be a `write` item (ref p. 4-215).
    fn writable_item(&self, t: TypeId) -> bool {
        self.types.is_ordinal(t)
            || self.is_real(t)
            // A pointer, written as an integer32 (the DOMAIN C compiler's
            // format 0x0A31 for pointers, reported by domain-c; the
            // reference does not list pointers).
            || self.types.is_pointer(t)
            || self.types.char_array_len(t).is_some()
            || matches!(
                self.types.kind(self.types.canon(t)),
                TypeKind::Varying { .. } | TypeKind::StringLit { .. }
            )
    }

    /// Whether `t` is `real` or `double` (ref 3.3).
    fn is_real(&self, t: TypeId) -> bool {
        matches!(self.types.kind(self.types.canon(t)), TypeKind::Real { .. })
    }

    /// Whether `t` is a single (`real`, ref 3.3).
    fn is_single(&self, t: TypeId) -> bool {
        matches!(self.types.kind(self.types.canon(t)), TypeKind::Real { size: 4 })
    }

    /// An integer or a real.
    fn is_numeric(&self, t: TypeId) -> bool {
        self.is_real(t) || self.types.is_integer(t)
    }

    /// The type of real arithmetic on `a` and `b`: a single when one is a
    /// single and the other a single or an integer, else a double.
    fn real_result(&self, a: TypeId, b: TypeId) -> TypeId {
        let single = |t: TypeId| {
            matches!(self.types.kind(self.types.canon(t)), TypeKind::Real { size: 4 })
        };
        let bi = self.types.builtins;
        if (single(a) && (single(b) || self.types.is_integer(b)))
            || (single(b) && self.types.is_integer(a))
        {
            bi.real
        } else {
            bi.double
        }
    }

    /// A real constant of type `ty`.
    fn real_const(&mut self, v: f64, ty: TypeId, span: Span) -> Expr {
        Expr {
            kind: ExprKind::Const,
            ty,
            value: Some(ConstValue::Real(v.to_bits())),
            span,
        }
    }

    fn binary(&mut self, op: BinOp, lhs: &ast::Expr, rhs: &ast::Expr, span: Span) -> Expr {
        let mut l = self.expr(lhs);
        let mut r = self.expr(rhs);
        let bi = self.types.builtins;
        if self.types.is_error(l.ty) || self.types.is_error(r.ty) {
            return self.error_expr(span);
        }
        if matches!(
            op,
            BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge
        ) {
            // A product of constants is compared as an integer32 whatever
            // its value (MEM_$PARITY_LOG SAU7 0x3C40C75C `ext.l D1; cmpi.l
            // #8,D1`, twice the board's 4 megabytes; 0x3C40C754 `cmpi.w
            // #4,D0` for one board; Reported by ../source, bead
            // domain-pascal-v6xl2).  Not a sum (SAU2 MST_$ALLOC_TABLE_PAGE
            // 0xE43F66 `cmpi.w #12,D0`).  Its type elsewhere, as an
            // argument, is not known: unchanged there.
            for (x, e) in [(&mut l, lhs), (&mut r, rhs)] {
                let product = matches!(e.kind, ast::ExprKind::Binary { op: BinOp::Mul, .. });
                if product && x.ty == bi.integer16 && x.value.is_some() {
                    x.ty = bi.integer32;
                }
            }
            // A character array compared with a shorter string constant:
            // the constant padded with blanks to the array's length, as an
            // assignment pads it (ref p. 4-26).  Reported by ../source:
            // SR10.2 /com/siorf, Apollo's own source `if filename =
            // 'stdout'` with a 256-character filename, compares against
            // the 256-byte blank-padded cell 0xA234 (`cmpm.l` over 64
            // longwords, `dbne`).
            let n_l = self.types.char_array_len(l.ty);
            let n_r = self.types.char_array_len(r.ty);
            if let (Some(n), None) = (n_l, n_r) {
                if let Some(x) = self.padded_string(&r, n) {
                    r = x;
                }
            } else if let (None, Some(n)) = (n_l, n_r) {
                if let Some(x) = self.padded_string(&l, n) {
                    l = x;
                }
            }
        }
        let lset = matches!(self.types.kind(l.ty), TypeKind::Set { .. });
        let rset = matches!(self.types.kind(r.ty), TypeKind::Set { .. });
        let ints = self.types.is_integer(l.ty) && self.types.is_integer(r.ty);
        let bools = self.types.is_boolean(l.ty) && self.types.is_boolean(r.ty);
        let li = l.value.as_ref().and_then(|v| match v {
            ConstValue::Int(i) => Some(*i),
            _ => None,
        });
        let ri = r.value.as_ref().and_then(|v| match v {
            ConstValue::Int(i) => Some(*i),
            _ => None,
        });
        let (ty, value): (TypeId, Option<ConstValue>) = match op {
            BinOp::Add | BinOp::Sub | BinOp::Mul if lset || rset => {
                if !(lset && rset && self.sets_compatible(l.ty, r.ty)) {
                    self.error(span, "incompatible set operands");
                    return self.error_expr(span);
                }
                let v = match (&l.value, &r.value) {
                    (Some(ConstValue::Set(a)), Some(ConstValue::Set(b))) => {
                        let s: Vec<i64> = match op {
                            BinOp::Add => {
                                let mut s: Vec<i64> = a.iter().chain(b).copied().collect();
                                s.sort_unstable();
                                s.dedup();
                                s
                            }
                            BinOp::Sub => a.iter().filter(|x| !b.contains(x)).copied().collect(),
                            _ => a.iter().filter(|x| b.contains(x)).copied().collect(),
                        };
                        Some(ConstValue::Set(s))
                    }
                    _ => None,
                };
                // The non-constructor operand's type, if any.
                let ty = if matches!(r.kind, ExprKind::Const | ExprKind::SetCons(_)) {
                    l.ty
                } else {
                    r.ty
                };
                // A run-time constructor of integers with a constant whose
                // members fit a longword: a longword, not the constructor's
                // 1024 elements (Reported by ../source: /sys/boot_shell
                // 0x817F4C `move.w (-154,A6),D1; clr.l D2; subq.w #1,D1;
                // bset D1,D2; andi.l #-26738689,D2; bne`, `[sig - 1] -
                // keep_set <> []`; bead domain-pascal-d172u).
                let members = match (&l.kind, &l.value, &r.kind, &r.value) {
                    (ExprKind::SetCons(_), None, _, Some(ConstValue::Set(m)))
                    | (_, Some(ConstValue::Set(m)), ExprKind::SetCons(_), None) => Some(m),
                    _ => None,
                };
                let ty = match (members, self.types.kind(ty)) {
                    (Some(m), TypeKind::Set { elem })
                        if self.types.ordinal_base(*elem).is_some_and(|b| self.types.is_integer(b))
                            && m.iter().all(|k| (0..32).contains(k)) =>
                    {
                        let elem = self.new_type(TypeKind::Subrange {
                            base: self.types.builtins.integer16,
                            lo: 0,
                            hi: 31,
                        });
                        self.new_type(TypeKind::Set { elem })
                    }
                    _ => ty,
                };
                (ty, v)
            }
            // Real arithmetic (ref 4.3, "Expressions": an integer operand
            // converted; the result a double where either operand is one
            // or both are integers, else a single).  Best effort in the
            // code (bead domain-pascal-338r, gap 7).
            // `**` (ref 4.3, Table 4-2, p. 4-4) with a real operand, as the
            // others (the DOMAIN C compiler's ra.pas, `2.0 ** (depth *
            // 4.0)`, reported); of two integers it is an integer power,
            // below.
            BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::RealDiv | BinOp::Pow
                if (self.is_real(l.ty) || self.is_real(r.ty) || op == BinOp::RealDiv)
                    && self.is_numeric(l.ty)
                    && self.is_numeric(r.ty) =>
            {
                let real_const = |e: &Expr| matches!(e.value, Some(ConstValue::Real(_)));
                let ty = if op == BinOp::RealDiv
                    && self.types.is_integer(l.ty)
                    && self.types.is_integer(r.ty)
                {
                    // An integer quotient is a single: SR10.2 /com/lst
                    // 0x899E `sfltu32_v; sstore_a; sfltu32_v; sdiv_a`
                    // (`fstore / nfiles`, two linteger), /com/db
                    // vol_$validate_vtoc 0x2452C (bead domain-pascal-m1i5;
                    // the DOMAIN C compiler's Rev 8.89 divides in double).
                    bi.real
                } else if (real_const(&r) && self.is_single(l.ty))
                    || (real_const(&l) && self.is_single(r.ty))
                {
                    // Ref 3.3.3, p. 3-7: a real constant is a double, but
                    // "when you use a real constant in a mathematical
                    // operation with a single-precision number, Domain
                    // Pascal automatically rounds the constant to a
                    // single-precision number": a single (/com/lvolfs
                    // 0x88EA `smul_i 0x42C80000`, 100.0 inline as a
                    // single; /com/db 0x24608).
                    bi.real
                } else {
                    self.real_result(l.ty, r.ty)
                };
                if let (Some(a), Some(b)) = (
                    l.value.as_ref().and_then(|v| v.number()),
                    r.value.as_ref().and_then(|v| v.number()),
                ) {
                    let v = match op {
                        BinOp::Add => a + b,
                        BinOp::Sub => a - b,
                        BinOp::Mul => a * b,
                        BinOp::Pow => a.powf(b),
                        _ => a / b,
                    };
                    return self.real_const(v, ty, span);
                }
                (ty, None)
            }
            BinOp::Add
            | BinOp::Sub
            | BinOp::Mul
            | BinOp::Div
            | BinOp::Mod
            | BinOp::BitAnd
            | BinOp::BitOr => {
                if !ints {
                    self.error(span, "operator needs integer operands");
                    return self.error_expr(span);
                }
                if let (Some(a), Some(b)) = (li, ri) {
                    let wide = self.int_result(l.ty, r.ty) == bi.integer64;
                    let v = match op {
                        BinOp::Add | BinOp::Sub | BinOp::Mul => {
                            let v = match op {
                                BinOp::Add => a.checked_add(b),
                                BinOp::Sub => a.checked_sub(b),
                                _ => a.checked_mul(b),
                            };
                            if v.is_none() {
                                return self.int_const_checked(None, span);
                            }
                            v
                        }
                        // Constant folding of div/mod with negative
                        // operands is left to run time until the M$ARITH
                        // sign rules are modelled (CLAUDE.md 6.5).
                        BinOp::Div if b > 0 && a >= 0 => Some(a / b),
                        BinOp::Mod if b > 0 && a >= 0 => Some(a % b),
                        BinOp::Div | BinOp::Mod if b == 0 => {
                            self.error(span, "division by zero");
                            None
                        }
                        // Within the constants' 32-bit representation (ref
                        // 3.2.3), or 64 bits for an integer64.
                        BinOp::BitAnd if wide => Some(a & b),
                        BinOp::BitOr if wide => Some(a | b),
                        BinOp::BitAnd => Some(((a as i32) & (b as i32)) as i64),
                        BinOp::BitOr => Some(((a as i32) | (b as i32)) as i64),
                        _ => None,
                    };
                    if let Some(v) = v {
                        return self.int_const(v, span);
                    }
                }
                (self.int_result(l.ty, r.ty), None)
            }
            // The power of two integers (ref 4.3, Table 4-1, p. 4-3:
            // "Numeric **"): a longword, both operands as longwords
            // (Reported by ../source: /lib/ftnlib 0xBC94..0xBCA8 `2 ** bits`,
            // `m$eis$lll`; bead domain-pascal-jpbco).  A zero base is left
            // to run time, where the routine answers 0 for every exponent.
            BinOp::Pow if ints => {
                if let (Some(a), Some(b)) = (li, ri) {
                    if a != 0 && b >= 0 {
                        let v = match a {
                            1 => Some(1),
                            -1 => Some(if b % 2 == 0 { 1 } else { -1 }),
                            _ => u32::try_from(b).ok().and_then(|b| a.checked_pow(b)),
                        };
                        return match v {
                            Some(v) => self.int_const(v, span),
                            None => self.int_const_checked(None, span),
                        };
                    }
                }
                if self.types.size(l.ty) > 4 || self.types.size(r.ty) > 4 {
                    self.unsupported(span, "the power of an integer64");
                    return self.error_expr(span);
                }
                (bi.integer32, None)
            }
            BinOp::RealDiv | BinOp::Pow => {
                self.unsupported(span, "real arithmetic");
                return self.error_expr(span);
            }
            BinOp::And | BinOp::Or | BinOp::AndThen | BinOp::OrElse => {
                if !bools {
                    self.error(span, "operator needs boolean operands");
                    return self.error_expr(span);
                }
                let v = match (&l.value, &r.value) {
                    (Some(ConstValue::Bool(a)), Some(ConstValue::Bool(b))) => {
                        Some(ConstValue::Bool(match op {
                            BinOp::And | BinOp::AndThen => *a && *b,
                            _ => *a || *b,
                        }))
                    }
                    _ => None,
                };
                (bi.boolean, v)
            }
            BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                let ordered = !matches!(op, BinOp::Eq | BinOp::Ne);
                let ok = if self.types.is_ordinal(l.ty) && self.types.is_ordinal(r.ty) {
                    self.ordinal_compatible(l.ty, r.ty)
                } else if (self.is_real(l.ty) || self.is_real(r.ty))
                    && self.is_numeric(l.ty)
                    && self.is_numeric(r.ty)
                {
                    // Reals with reals or integers (ref Table 4-1).
                    if let (Some(a), Some(b)) = (
                        l.value.as_ref().and_then(|v| v.number()),
                        r.value.as_ref().and_then(|v| v.number()),
                    ) {
                        let v = match op {
                            BinOp::Eq => a == b,
                            BinOp::Ne => a != b,
                            BinOp::Lt => a < b,
                            BinOp::Le => a <= b,
                            BinOp::Gt => a > b,
                            _ => a >= b,
                        };
                        return self.konst(ConstValue::Bool(v), bi.boolean, span);
                    }
                    true
                } else if lset && rset {
                    // Sets: =, <>, <= (subset), >= (superset) (Table 4-1).
                    self.sets_compatible(l.ty, r.ty) && !matches!(op, BinOp::Lt | BinOp::Gt)
                } else if self.types.is_pointer(l.ty) && self.types.is_pointer(r.ty) {
                    // Table 4-1: < > etc. are for "Non-pointer types".
                    !ordered && self.pointers_compatible(l.ty, r.ty)
                } else if self.strings_compatible(l.ty, r.ty) {
                    true
                } else if self.varying_comparable(&l, &r) {
                    true
                } else if self.is_structured(l.ty) && self.same_type(l.ty, r.ty) {
                    // Table 4-1 p. 4-2: `=` and `<>` apply to "All types",
                    // records and arrays among them.  Ordering them (the
                    // table's "Non-pointer types" row) has no meaning the
                    // reference gives: not supported.
                    if ordered {
                        self.unsupported(span, "ordering records or arrays (`<`, `>`, ...)");
                        return self.error_expr(span);
                    }
                    true
                } else {
                    false
                };
                if !ok {
                    self.error(span, "operands of the comparison are not compatible");
                    return self.error_expr(span);
                }
                let v = match (
                    l.value.as_ref().and_then(|v| v.ordinal()),
                    r.value.as_ref().and_then(|v| v.ordinal()),
                ) {
                    (Some(a), Some(b)) => Some(ConstValue::Bool(match op {
                        BinOp::Eq => a == b,
                        BinOp::Ne => a != b,
                        BinOp::Lt => a < b,
                        BinOp::Le => a <= b,
                        BinOp::Gt => a > b,
                        _ => a >= b,
                    })),
                    _ => None,
                };
                (bi.boolean, v)
            }
            BinOp::In => {
                let elem = match self.types.kind(r.ty) {
                    TypeKind::Set { elem } => *elem,
                    _ => {
                        self.error(rhs.span, "`in` needs a set on the right");
                        return self.error_expr(span);
                    }
                };
                if !self.types.is_ordinal(l.ty) {
                    self.error(lhs.span, "`in` needs an ordinal on the left");
                    return self.error_expr(span);
                }
                if !self.types.is_error(elem) && !self.ordinal_compatible(l.ty, elem) {
                    self.error(span, "element type does not match the set");
                    return self.error_expr(span);
                }
                // A constructor written here, not a named constant: the
                // selection may depend on it ([`ExprKind::SetCons`]).
                if r.value.is_some() && matches!(rhs.kind, ast::ExprKind::Set(_)) {
                    r.kind = ExprKind::SetCons(Vec::new());
                }
                let v = match (l.value.as_ref().and_then(|v| v.ordinal()), &r.value) {
                    (Some(k), Some(ConstValue::Set(m))) => Some(ConstValue::Bool(m.contains(&k))),
                    _ => None,
                };
                (bi.boolean, v)
            }
        };
        Expr {
            kind: ExprKind::Binary {
                op,
                lhs: Box::new(l),
                rhs: Box::new(r),
            },
            ty,
            value,
            span,
        }
    }

    fn call_expr(&mut self, callee: &ast::Expr, args: &[ast::Expr], span: Span) -> Expr {
        if let ast::ExprKind::Name(id) = &callee.kind {
            match self.lookup(&id.name).cloned() {
                Some(Sym::Routine(r)) => {
                    if self.routines[r.0 as usize].kind == RoutineKind::Procedure {
                        self.error(span, format!("procedure `{}` used as a value", id.name));
                        return self.error_expr(span);
                    }
                    return self.call_expr_routine(r, args, span);
                }
                Some(Sym::Type(t)) => return self.transfer(t, args, span),
                Some(Sym::Builtin(b)) => return self.builtin_fn(b, &id.name, args, span),
                // A function parameter called by its name (ref 5.4).
                Some(Sym::Var(v)) if self.routine_params.contains(&v) => {
                    let p = self.var_ref(v, callee.span);
                    if let TypeKind::RoutinePointer(sig) = self.types.kind(p.ty).clone() {
                        let Some(res) = sig.result else {
                            self.error(span, "procedure parameter used as a value");
                            return self.error_expr(span);
                        };
                        let params = self.sig_params(&sig);
                        let call = self.call_args(Callee::Pointer(Box::new(p)), params, args, span);
                        return Expr {
                            kind: ExprKind::Call(call),
                            ty: res,
                            value: None,
                            span,
                        };
                    }
                }
                None => {
                    self.error(callee.span, format!("undefined identifier `{}`", id.name));
                    return self.error_expr(span);
                }
                _ => {}
            }
        }
        if let ast::ExprKind::Deref(inner) = &callee.kind {
            let p = self.expr(inner);
            if let TypeKind::RoutinePointer(sig) = self.types.kind(p.ty).clone() {
                if self.call_result_deref(&p, span) {
                    return self.error_expr(span);
                }
                let Some(res) = sig.result else {
                    self.error(span, "procedure pointer used as a value");
                    return self.error_expr(span);
                };
                let params = self.sig_params(&sig);
                let call = self.call_args(Callee::Pointer(Box::new(p)), params, args, span);
                return Expr {
                    kind: ExprKind::Call(call),
                    ty: res,
                    value: None,
                    span,
                };
            }
        }
        self.error(span, "function call expected");
        self.error_expr(span)
    }

    /// `addr(r)` (ref p. 4-145): "Although the addr function has been
    /// declared to return a univ_ptr, the compiler adds extra type checking
    /// whenever you try to pass a procedure or function address to a
    /// specific procedure or function pointer" ([`Checker::check_assignable`]).
    /// 3.13.3 (p. 3-50): "You may obtain the addresses only of top-level
    /// procedures and functions; you cannot obtain the addresses of nested
    /// or explicitly declared internal procedures and functions."
    ///
    /// `passed`: an argument for a routine parameter, or for a parameter
    /// of a routine pointer type (ref 5.4), which may be a nested routine:
    /// the DOMAIN C compiler passes a trampoline built in the frame
    /// (cc.m68k 6.9 0x0C5506, 0x0ABCB2; codegen-patterns 1.6).  The value
    /// holds the enclosing frame's address, so it must not be kept after
    /// the enclosing routine returns (not checked).
    fn routine_addr(&mut self, r: RoutineId, span: Span, passed: bool) -> Expr {
        let rt = &self.routines[r.0 as usize];
        if rt.parent.is_some() && passed {
            if self.target.nested_pointer().is_none() {
                self.unsupported(span, "a nested routine as an argument on this target");
                return self.error_expr(span);
            }
        } else if rt.parent.is_some() {
            self.error(
                span,
                "the address of a nested routine cannot be taken (ref 3.13.3, p. 3-50)",
            );
            return self.error_expr(span);
        }
        if rt.options.internal {
            self.error(
                span,
                "the address of an internal routine cannot be taken (ref 3.13.3, p. 3-50)",
            );
            return self.error_expr(span);
        }
        if rt.options.nosave {
            // ref 5.5.8 p. 5-19: a nosave routine does not preserve
            // D2-D7/A2-A4, and only a direct call of one, or one through
            // a pointer whose type is `nosave` too
            // ([`Checker::signature_options`]), is compiled as clobbering
            // them.  Its address, a `univ_ptr` here, would let it be
            // called through any routine pointer with nothing clobbered:
            // assigned or passed to a routine
            // pointer, or to a `univ_ptr`, which
            // the reference leaves unchecked (p. 4-146, "If, however, the
            // assignment is to a univ_ptr ... the compiler cannot do this
            // extra type checking") and which a type transfer or an
            // initial value (3.13.4) can turn into one.  `addr` is the
            // only way to a routine's address here (routine parameters,
            // 5.4, are refused), so refusing it covers every route.
            // TODO(ref-question): whether the p. 4-146 "must exactly
            // match the template" check (Appendix B message 344,
            // "Incompatible routine OPTIONS", p. 9-44) covers `nosave`,
            // so that `pptr := addr(ns)` is an error rather than allowed.
            self.unsupported(
                span,
                "the address of an `options(nosave)` routine (ref 5.5.8, p. 5-19; calls \
                 through a routine pointer do not clobber D2-D7/A2-A4)",
            );
            return self.error_expr(span);
        }
        Expr {
            kind: ExprKind::RoutineAddr(r),
            ty: self.types.builtins.univ_ptr,
            value: None,
            span,
        }
    }

    /// `rf^^` or `getfp^(...)`: a routine pointer returned by a function
    /// call, dereferenced to call it.  Ref "Invoking Procedure and Function
    /// Pointers", p. 4-145: "You cannot use the following assignment
    /// `flag := rf^^;` because you cannot de-reference the return value of
    /// a function call."  Reports the error and returns true.
    fn call_result_deref(&mut self, p: &Expr, span: Span) -> bool {
        if !matches!(p.kind, ExprKind::Call(_)) {
            return false;
        }
        self.error(
            span,
            "the return value of a function call cannot be dereferenced (ref p. 4-145)",
        );
        true
    }

    /// Whether routine `r` matches routine pointer signature `sig` exactly
    /// (ref p. 4-146: "the declaration for proc2 must exactly match the
    /// template for the procedure type of pptr"; 5.3.4.1 p. 5-13: the
    /// parameter types must be name compatible, `pinteger` is not
    /// `integer`; Appendix B messages 180 and 182: the parameter-passing
    /// conventions and `val_param` must agree).
    /// `lax`: a routine parameter's type (ref 5.4, which gives its
    /// parameters no options): the options need not match where every
    /// parameter's convention does (the conventions decide the code; open
    /// question for the owner, bead domain-pascal-338r).
    fn routine_matches(&self, r: RoutineId, sig: &Signature, lax: bool) -> bool {
        let rt = &self.routines[r.0 as usize];
        rt.params.len() == sig.params.len()
            && rt.params.iter().zip(&sig.params).all(|(a, b)| {
                a.mode == b.mode
                    && a.univ == b.univ
                    // A parameter of any pointer type fits a `univ_ptr` one
                    // of the template (ref 3.13.2, p. 3-50: "Formal or
                    // actual parameter for any pointer type"), as Apollo's
                    // entry vectors have it (domain_examples/streams/sasc,
                    // /lib/streams vte_ios_epv; reference-clarifications
                    // question 35, bead domain-pascal-4d00k).  Not the
                    // other way round: no site.
                    && (self.types.canon(a.ty) == self.types.canon(b.ty)
                        || matches!(self.types.kind(self.types.canon(b.ty)), TypeKind::UnivPtr)
                            && self.types.is_pointer(a.ty))
                    // `[aligned(n)] T` is `T` for compatibility, but an
                    // alignment attribute changes a record's size (ref
                    // 3.15.6.2, Figure 3-21 p. 3-67): a parameter of
                    // another size does not "exactly match" (p. 4-146).
                    && self.types.size(a.ty) == self.types.size(b.ty)
                    && a.conv == b.conv
            })
            && rt.result.as_ref().map(|x| x.ty) == sig.result
            && (lax || rt.options.small_by_value() == sig.options.small_by_value())
            // Where the caller looks for a pointer result (ref 5.5.10):
            // a routine that leaves it in A0 only does not fit a type read
            // from D0; one with `d0_return` fits both.
            && (!sig.options.d0_return || rt.options.d0_return || rt.options.c_param
                || !sig.result.is_some_and(|t| self.types.is_pointer(t)))
    }

    fn call_expr_routine(&mut self, r: RoutineId, args: &[ast::Expr], span: Span) -> Expr {
        let rt = &self.routines[r.0 as usize];
        let ty = rt
            .result
            .as_ref()
            .map_or(self.types.builtins.error, |x| x.ty);
        let params = r_sig(rt);
        let call = self.call_args(Callee::Routine(r), params, args, span);
        Expr {
            kind: ExprKind::Call(call),
            ty,
            value: None,
            span,
        }
    }

    /// Parameters of a routine-pointer signature, with their conventions
    /// (decided from the type's options, [`Checker::signature`]).
    fn sig_params(&self, sig: &Signature) -> Vec<(ParamMode, bool, TypeId, conv::ParamConv)> {
        sig.params
            .iter()
            .map(|p| (p.mode, p.univ, p.ty, p.conv))
            .collect()
    }

    fn call_args(
        &mut self,
        callee: Callee,
        params: Vec<(ParamMode, bool, TypeId, conv::ParamConv)>,
        args: &[ast::Expr],
        span: Span,
    ) -> Call {
        let variable = match &callee {
            Callee::Routine(r) => self.routines[r.0 as usize].options.variable,
            Callee::Pointer(_) => false,
        };
        // ref 5.5.5 p. 5-17: `variable` routines may get fewer arguments.
        if args.len() > params.len() || (args.len() < params.len() && !variable) {
            self.error(
                span,
                format!(
                    "wrong number of arguments: {} given, {} expected",
                    args.len(),
                    params.len()
                ),
            );
        }
        let mut out = Vec::new();
        for (i, (a, (mode, univ, ty, c))) in args.iter().zip(params).enumerate() {
            // A routine passed to a routine parameter (ref 5.4): its
            // address, checked against the parameter's signature
            // ([`Self::check_assignable`]).
            let routine_arg = match (&a.kind, self.types.kind(ty)) {
                (ast::ExprKind::Name(id), TypeKind::RoutinePointer(_)) => match self.lookup(&id.name)
                {
                    Some(Sym::Routine(r)) => Some(Ok(*r)),
                    // A routine parameter passed on: the pointer it holds.
                    Some(Sym::Var(v)) if self.routine_params.contains(v) => Some(Err(*v)),
                    _ => None,
                },
                _ => None,
            };
            let x = match routine_arg {
                Some(Ok(r)) => self.routine_addr(r, a.span, true),
                Some(Err(v)) => self.var_ref(v, a.span),
                None => self.expr(a),
            };
            if univ {
                self.univ_conversion_warning(&callee, i, &x, ty, a.span);
            }
            if matches!(mode, ParamMode::Var | ParamMode::Out | ParamMode::InOut)
                && self.in_param_part(&x)
            {
                // ref 5.3.2 p. 5-7 forbids altering an `in` parameter (see
                // [`Checker::in_param_part`]), but Apollo's compiler passed
                // one on to an `out` parameter (reported, not the kernel:
                // SR10.2 /lib/dblib's xptb, get_coff_block_line's `name`
                // to strl_$copy, an `in` because get_coff_source passes it
                // a code constant; bead domain-pascal-15kt): best effort.
                // A caller that holds the object in a register across the
                // call does not see what the callee writes there.
                if let Err(d) = dpc_syntax::diag::best_effort(Diagnostic::error(
                    a.span,
                    "passing an `in` parameter (or a part of one) to a `var`, `out` or `in out` \
                     parameter (ref 5.3.2 p. 5-7: the routine \"is not allowed to alter its \
                     value\") is not supported yet",
                )) {
                    self.errors.push(d);
                }
            }
            if self.is_bit_field(&x) {
                // ref 3.10.3 p. 3-21: "you cannot pass a field from a packed
                // record as an argument to a procedure (including
                // predeclared procedures like read)".  A field that is a
                // whole object at a byte (or, longer, word) address has an
                // address and is passed as usual: the reference itself
                // passes `err_stat.all` of the packed status_$t (9.1.1).
                if matches!(mode, ParamMode::Var | ParamMode::Out | ParamMode::InOut) {
                    self.error(
                        a.span,
                        "a field of a packed record that is not a whole byte, word or longword \
                         cannot be passed to a `var`, `out` or `in out` parameter (ref 3.10.3)",
                    );
                } else if let Err(d) = dpc_syntax::diag::best_effort(Diagnostic::error(
                    a.span,
                    "passing a field of a packed record that is not a whole byte, word or \
                     longword (ref 3.10.3) is not supported yet",
                )) {
                    self.errors.push(d);
                }
                // A value or `in` parameter takes the field's value, as it
                // takes any expression's: by value in its slot, or by
                // address of a copy (Table 5-1, p. 5-5).  Best effort (not
                // byte-identical; bead domain-pascal-eoc6): ref 3.10.3
                // forbids it, the image has no site; accepted so that the
                // kernel's translation compiles.
            }
            if !univ {
                match mode {
                    // ref 5.3.1 p. 5-6: "You must pass a variable as an
                    // argument to a variable parameter."
                    ParamMode::Var | ParamMode::Out | ParamMode::InOut => {
                        if !x.is_designator() && x.transfers_variable() {
                            // As for an assignment ([`Self::assign_target`]).
                            self.unsupported(
                                a.span,
                                "a type transfer of a variable or a field or element of one \
                                 passed to a `var`, `out` or `in out` parameter (whether it is \
                                 a variable: open question 46, ref p. 4-197)",
                            );
                        } else if !x.is_designator() && !self.types.is_error(x.ty) {
                            self.error(a.span, "a variable is needed for this parameter");
                        } else if self.same_type(x.ty, ty)
                            || self.univ_ptr_param(x.ty, ty)
                            // ref Appendix D, ISO 6.6.3.5/6.6.3.6, p. D-3;
                            // clarification Q38: integer and subrange of
                            // integer, same size, accepted quietly.
                            || self.integer_subrange_param(x.ty, ty)
                        {
                            // Compatible.
                        } else if self.integer_subrange_mix(x.ty, ty) {
                            // Q38's mix of another size: the callee would
                            // read or write the wrong bytes.
                            self.error(
                                a.span,
                                format!(
                                    "argument type {} ({}) does not match parameter type {} \
                                     ({}): an integer or subrange argument for a `var`, `out` \
                                     or `in out` parameter must have the parameter's size",
                                    self.types.display(x.ty),
                                    bytes(self.types.size(x.ty)),
                                    self.types.display(ty),
                                    bytes(self.types.size(ty))
                                ),
                            );
                        } else {
                            self.error(
                                a.span,
                                format!(
                                    "argument type {} does not match parameter type {}",
                                    self.types.display(x.ty),
                                    self.types.display(ty)
                                ),
                            );
                        }
                    }
                    ParamMode::Value | ParamMode::In => {
                        self.check_assignable(ty, &x, a.span);
                    }
                }
            } else if matches!(mode, ParamMode::Var | ParamMode::InOut)
                && x.value.is_some()
                && !self.types.is_error(x.ty)
            {
                // A constant for a `univ` `var` or `in out` parameter: its
                // cell's address, as for an `in` one (ref 5.3.1 p. 5-6 wants
                // a variable; Apollo's compiler passed the constant:
                // reported, not the kernel, SR10.2 /etc/invol 0x105DC, the 0
                // for vfmt_$decode2's `in out` a2; bead domain-pascal-hi5e).
                // Best effort: a callee that writes it writes the cell.
                if let Err(d) = dpc_syntax::diag::best_effort(Diagnostic::error(
                    a.span,
                    "a constant passed to a `univ` `var` or `in out` parameter (ref 5.3.1 p. \
                     5-6: a variable is needed) is not supported yet",
                )) {
                    self.errors.push(d);
                }
            } else if matches!(mode, ParamMode::Var | ParamMode::Out | ParamMode::InOut)
                && !x.is_designator()
            {
                self.error(a.span, "a variable is needed for this parameter");
            }
            // A value or `in` argument of another size than the parameter
            // (an `integer32` variable for an `integer` parameter, ref 5.3.2
            // p. 5-7: assignment compatible) cannot be passed by its own
            // address: the callee would read the wrong bytes; the caller
            // must pass a converted copy.
            let other_size = !univ
                && matches!(mode, ParamMode::Value | ParamMode::In)
                && !self.types.is_error(x.ty)
                && self.types.size(x.ty) != self.types.size(ty);
            let needs_temp = c.passing == Passing::ByAddress && (!x.is_designator() || other_size);
            out.push(Arg {
                expr: x,
                conv: c,
                needs_temp,
            });
        }
        Call { callee, args: out }
    }

    /// Ref 5.3.3 p. 5-11 (checked in the PDF): "When you pass an
    /// expression argument (as opposed to a variable argument) to a univ
    /// parameter, Domain Pascal extends the expression to be the same size
    /// as the univ parameter.  In addition, the compiler issues the
    /// following message: Expression passed to UNIV formal NAME was
    /// converted to NEWTYPE." (Appendix B, message 246, a WARNING.)  Given
    /// for an expression smaller than the parameter; whether the original
    /// also warned for an expression of equal size and another type is not
    /// known.  A formal of a routine-pointer type has no name in its
    /// signature: dpc names it by its position (`#2`).
    fn univ_conversion_warning(
        &mut self,
        callee: &Callee,
        index: usize,
        x: &Expr,
        ty: TypeId,
        span: Span,
    ) {
        if x.is_designator()
            || self.types.is_error(x.ty)
            || self.types.size(x.ty) >= self.types.size(ty)
        {
            return;
        }
        let name = match callee {
            Callee::Routine(r) => self.routines[r.0 as usize].params[index].name.clone(),
            Callee::Pointer(_) => format!("#{}", index + 1),
        };
        self.warnings.push(Diagnostic::warning(
            span,
            format!(
                "Expression passed to UNIV formal {name} was converted to {}.",
                self.types.display(ty)
            ),
        ));
    }

    /// A declared `univ` parameter.  Without a mode: "UNIV parameter name
    /// should not be passed as a value parameter" (Diagnostic Messages, 244,
    /// a WARNING; ref 5.3.3, NOTE).  Where `univ` takes back an explicit
    /// `val_param` or `c_param` (Table 5-1, "UNIV: Cancels the effect of
    /// val_param and internal"), dpc's own: the argument goes by address,
    /// which a reconstructed declaration may not mean (../source's
    /// /sys/mgrs/global/tcp, image 0x8E96 `move.l (-132,A6),-(SP)`; bead
    /// domain-pascal-iqrt4).
    fn univ_param_warnings(&mut self, n: &ast::Ident, mode: ParamMode, t: TypeId, opts: &RoutineOptions) {
        if mode == ParamMode::Value {
            self.warnings.push(Diagnostic::warning(
                n.span,
                format!("UNIV parameter {} should not be passed as a value parameter.", n.name),
            ));
        }
        // Not in an included file: Apollo's own inserts declare such
        // parameters on purpose (dp.ins.pas, pad_ext.ins.pas).
        if (opts.val_param || opts.c_param)
            && n.span.file.index() == 0
            && conv::param_conv(mode, false, t, true, opts.c_param, &self.types, self.target).passing
                == Passing::ByValue
        {
            self.warnings.push(Diagnostic::warning(
                n.span,
                format!(
                    "`univ` cancels the effect of `{}` for parameter {}: it is passed by address \
                     (ref 5.2, Table 5-1)",
                    if opts.val_param { "val_param" } else { "c_param" },
                    n.name
                ),
            ));
        }
    }

    /// A name the body of a `with` uses that is one of the with's fields
    /// (or its alias) and also an identifier of an enclosing scope.  The
    /// field wins (ref p. 4-211: within the with "you can simply specify
    /// X to refer to the contents of the field"; standard Pascal scoping),
    /// which is legal and silent in the original compiler (Appendix B has
    /// no such message).  dpc warns once per with and name, with a note
    /// at the with and one at the hidden declaration where it has one,
    /// because a translation can mean the outer name: ../source's
    /// ethernet/find_adjacent.pas compared a parameter `chan` that a with
    /// field `chan` hid, where the image compares the parameter (sau9
    /// 0x3C48197A `move.w (0x10,A6),D0`; 0x3C4819AA `cmp.w
    /// (0x110e,A1),D0`).  Bead domain-pascal-ohla.  A hidden type,
    /// builtin, label, routine-option or attribute name cannot be used
    /// as a value and gives no warning; a hidden enumeration constant
    /// and routine do.
    fn with_hiding_warning(&mut self, id: &ast::Ident, with: WithId, with_span: Span, span: Span) {
        // The scopes below the with's.
        let mut below = self.scopes.iter().rev().skip_while(|s| {
            !matches!(
                s.names.get(&id.name),
                Some(Sym::WithField { with: w, .. } | Sym::WithAlias { with: w, .. }) if *w == with
            )
        });
        below.next();
        let hidden = below.find_map(|s| s.names.get(&id.name)).cloned();
        let name = &id.name;
        let (what, decl) = match hidden {
            Some(Sym::Var(v)) => {
                let var = &self.vars[v.0 as usize];
                let what = match var.storage {
                    Storage::Param { .. } => "parameter",
                    Storage::Frame { .. }
                    | Storage::HiddenResult { .. }
                    | Storage::OutOfFrame { .. } => "local variable",
                    Storage::Static { .. } | Storage::Extern { .. } => "variable",
                };
                (
                    format!("the {what} `{name}`"),
                    Some((var.span, format!("the hidden {what} is declared here"))),
                )
            }
            Some(Sym::Const { .. }) => (format!("the constant `{name}`"), None),
            Some(Sym::Routine(_)) => (format!("the routine `{name}`"), None),
            Some(Sym::WithField { span, .. }) => (
                format!("the field `{name}` of an enclosing with"),
                Some((span, "the enclosing with over this record".to_string())),
            ),
            Some(Sym::WithAlias { span, .. }) => (
                format!("the alias `{name}` of an enclosing with"),
                Some((span, "the enclosing with over this record".to_string())),
            ),
            Some(
                Sym::Type(_)
                | Sym::Builtin(_)
                | Sym::Options(_)
                | Sym::Attributes(_)
                | Sym::Label(_),
            )
            | None => return,
        };
        if !self.with_hiding_warned.insert((with.0, name.clone())) {
            return;
        }
        self.warnings.push(Diagnostic::warning(
            span,
            format!(
                "`{name}` is a field of the with here and hides {what} \
                 (legal, ref p. 4-211; check which one is meant)"
            ),
        ));
        self.warnings.push(Diagnostic {
            severity: dpc_syntax::diag::Severity::Note,
            span: Some(with_span),
            message: "the with over this record".to_string(),
        });
        if let Some((decl_span, msg)) = decl {
            self.warnings.push(Diagnostic {
                severity: dpc_syntax::diag::Severity::Note,
                span: Some(decl_span),
                message: msg,
            });
        }
    }

    /// `T(x)` (ref "Type Transfer Functions", p. 4-197): "the size of the
    /// argument must be the same as the size of the destination type ...
    /// integer subranges are always compatible regardless of their sizes."
    fn transfer(&mut self, t: TypeId, args: &[ast::Expr], span: Span) -> Expr {
        if args.len() != 1 {
            self.error(span, "a type transfer takes one argument");
            return self.error_expr(span);
        }
        let x = self.expr(&args[0]);
        if self.types.is_error(x.ty) || self.types.is_error(t) {
            return self.error_expr(span);
        }
        let ints = self.types.is_integer(x.ty) && self.types.is_integer(t);
        // An integer *constant* to a pointer type of another size: allowed
        // by the owner's ruling (reference-clarifications, "Type Transfer
        // Functions" (p. 4-197): integer constant to a pointer type; bead
        // domain-pascal-gqp): Apollo's `ec2_$ptr_t( ec2_$always_ready_ec )`
        // (streams/sasc misc.pas), the constant 1 a sentinel.  The value
        // is known, so the pointer is that address.  A negative constant
        // too, as a 32-bit integer (owner ruling 2026-10-21, "Allow,
        // 32-bit"; reference-clarifications "Type transfer of a negative
        // constant to a pointer type"; ref 3.2.3 p. 3-5, an integer
        // constant is represented as a 32-bit integer; bead
        // domain-pascal-j1bt): `p(-1)` is 16#FFFFFFFF, as
        // `p(integer32(-1))`.  A run-time integer of another size
        // stays refused (the p. 4-197 size rule).  An integer32 constant
        // (equal sizes, p. 4-197: the bits are kept, negative or not) is
        // a pointer constant too, so that `ptr_t(16#20000)` goes where
        // `ptr_t(1)` goes (a static variable's initial value).
        let int_const = match &x.value {
            Some(ConstValue::Int(v)) if self.types.is_integer(x.ty) => Some(*v),
            _ => None,
        };
        if let Some(v) = int_const.filter(|_| self.types.is_pointer(t)) {
            // A constant, so that it goes where constants go (a stored
            // immediate, a code-section cell passed by address,
            // codegen-patterns 1.5).
            return Expr {
                kind: ExprKind::Transfer(Box::new(x)),
                ty: t,
                value: Some(ConstValue::Int(v)),
                span,
            };
        }
        // An integer constant to `char` (0..255) or to another 4-byte type,
        // as Apollo's own inserts and programs write them: /sys/ins/kbd.ins.
        // pas lines 209-214 `KBD_$NUMERIC_KEYPAD = char(16#9E)` (an integer16
        // constant to a 1-byte char), /usr/apollo/bin/emt's `ptr_t(0)` (a
        // 4-byte variant record) (Reported by ../source, evidence/usr/
        // apollo/bin/emt).  The constant's value, as the owner's ruling
        // reads an integer constant for a pointer of another size (a 32-bit
        // integer, ref 3.2.3 p. 3-5; reference-clarifications, "Type
        // transfer of a negative constant to a pointer type"); dpc's reading
        // for these two, sent to the owner to confirm.
        let mut x = x;
        if let Some(v) = int_const {
            if self.types.is_char(t) && (0..=255).contains(&v) {
                return self.konst(ConstValue::Char(v as u8), t, span);
            }
            if self.types.size(t) == 4 && self.types.size(x.ty) != 4 {
                x.ty = self.types.builtins.integer32;
            }
        }
        if !ints && self.types.size(x.ty) != self.types.size(t) {
            self.error(
                span,
                format!(
                    "type transfer needs equal sizes: {} is {} bytes, {} is {}",
                    self.types.display(x.ty),
                    self.types.size(x.ty),
                    self.types.display(t),
                    self.types.size(t)
                ),
            );
            return self.error_expr(span);
        }
        let value = match &x.value {
            Some(ConstValue::Int(v)) if ints => Some(ConstValue::Int(self.reinterpret(*v, t))),
            // An integer constant to a 4-byte record (`status_$t(16#CC0001)`):
            // a constant of the record's type, so that it goes where
            // constants go, a code-section cell when passed by address
            // (Reported by ../source: SR10.2 /com/ios_test, cmd_$parse's
            // status constants as cells, codegen-patterns 1.5).
            Some(ConstValue::Int(v))
                if self.types.size(t) == 4
                    && matches!(self.types.kind(t), TypeKind::Record(_)) =>
            {
                Some(ConstValue::Int(*v))
            }
            _ => None,
        };
        Expr {
            kind: ExprKind::Transfer(Box::new(x)),
            ty: t,
            value,
            span,
        }
    }

    /// Integer constant `v` transferred to integer type `t` (ref p. 4-197:
    /// "the type transfer function does not change any bits"): its low
    /// `size(t)` bytes read as `t` reads them, as the code computes it at
    /// run time (`dpc-ir`'s `sign_of`: a subrange stored in fewer bytes
    /// than its integer32 host, e.g. `0..65535`, is unsigned, any other
    /// integer type signed), so `0..65535(-1)` is 65535 and
    /// `integer16(16#18000)` is -32768 (a narrowing truncates, as
    /// p. 4-198's `INTEGER16(x + y)` "ignores the possibility of integer
    /// overflow").
    fn reinterpret(&self, v: i64, t: TypeId) -> i64 {
        let size = self.types.size(t);
        let bits = size * 8;
        if !(1..64).contains(&bits) {
            return v;
        }
        let mut w = v & ((1i64 << bits) - 1);
        let unsigned = self
            .types
            .ordinal_base(t)
            .is_some_and(|host| size < self.types.size(host));
        if !unsigned && w >= 1i64 << (bits - 1) {
            w -= 1i64 << bits;
        }
        w
    }

    fn builtin_fn(&mut self, b: Builtin, name: &str, args: &[ast::Expr], span: Span) -> Expr {
        let bi = self.types.builtins;
        // "Eof", p. 4-73: "If you do not specify filename, Domain Pascal
        // assumes that the file is standard input (input)"; "Eoln", p. 4-75,
        // the same.  `input` is that file whatever the program's heading
        // names: the compiler ignores its file list (2.2.1).
        if matches!(b, Builtin::Eof | Builtin::Eoln) {
            let standard = match args {
                [] => true,
                [ast::Expr { kind: ast::ExprKind::Name(f), .. }] => {
                    if f.name == "output" && self.lookup("output").is_none() {
                        // Its error, ref 9: "Procedure cannot be performed on
                        // OUTPUT file."
                        self.error(span, format!("`{name}` cannot be used on the standard output"));
                        return self.error_expr(span);
                    }
                    f.name == "input" && self.lookup("input").is_none()
                }
                _ => false,
            };
            if standard {
                return Expr {
                    kind: ExprKind::Builtin { builtin: b, args: Vec::new() },
                    ty: bi.boolean,
                    value: None,
                    span,
                };
            }
        }
        let want = match b {
            Builtin::Disable
            | Builtin::Enable
            | Builtin::Discard
            | Builtin::New
            | Builtin::Dispose
            | Builtin::Write
            | Builtin::Writeln
            | Builtin::Open
            | Builtin::Rewrite
            | Builtin::Close
            | Builtin::Reset
            | Builtin::Put
            | Builtin::Get
            | Builtin::Read
            | Builtin::Readln
            | Builtin::Append
            | Builtin::Ptoc
            | Builtin::Ctop => {
                self.error(span, format!("`{name}` is a procedure"));
                return self.error_expr(span);
            }
            Builtin::Sizeof | Builtin::Firstof | Builtin::Lastof => {
                return self.type_inquiry(b, name, args, span);
            }
            Builtin::Lshft | Builtin::Rshft | Builtin::Arshft | Builtin::Xor => 2,
            Builtin::Max | Builtin::Min => 2,
            Builtin::Substr => 3,
            _ => 1,
        };
        if args.len() != want {
            self.error(span, format!("`{name}` takes {want} argument(s)"));
            return self.error_expr(span);
        }
        if b == Builtin::Addr {
            // C.3.5, p. C-7: addr returns "the virtual address of the
            // specified variable or routine".
            if let ast::ExprKind::Name(id) = &args[0].kind {
                if let Some(Sym::Routine(r)) = self.lookup(&id.name) {
                    let r = *r;
                    return self.routine_addr(r, span, false);
                }
            }
        }
        let saved = self.addr_operand.take();
        if b == Builtin::Addr && args.len() == 1 {
            self.addr_operand = Some(args[0].span);
        }
        let xs: Vec<Expr> = args.iter().map(|a| self.expr(a)).collect();
        self.addr_operand = saved;
        if xs.iter().any(|x| self.types.is_error(x.ty)) {
            return self.error_expr(span);
        }
        let ty = match b {
            // "Addr", p. 4-13: "x Can be a variable declared as any data
            // type ... x can also be a string constant but it cannot be a
            // constant of any type other than string."  "The addr function
            // returns an univ_ptr value."  Of a routine (C.3.5, above): not
            // supported yet.  Of a string constant, or a character one (/com/args
            // `addr(nl)`, `nl = chr(10)`), its cell in the code section.
            Builtin::Addr if matches!(xs[0].value, Some(ConstValue::Str(_) | ConstValue::Char(_))) => {
                bi.univ_ptr
            }
            Builtin::Addr => {
                if !xs[0].is_designator() && xs[0].transfers_variable() {
                    // Open question 46 ([`Self::assign_target`]).
                    self.unsupported(
                        span,
                        "`addr` of a type transfer of a variable or a field or element of one \
                         (whether it is a variable: open question 46, ref p. 4-197)",
                    );
                    return self.error_expr(span);
                }
                if !xs[0].is_designator() {
                    self.error(span, "`addr` needs a variable (ref p. 4-13)");
                    return self.error_expr(span);
                }
                // `addr` of an `in` parameter, or of a field or element
                // of one, is accepted (bead domain-pascal-mbtx): p. 4-13
                // excepts only routines with the internal attribute (the
                // one `addr` message of chapter 9, "Cannot take the
                // address of internal routine"), and 5.3.2 (p. 5-7)
                // forbids only "us[ing] the parameter on the left side of
                // an assignment statement".  Writing through the address
                // breaks 5.3.2's "not allowed to alter its value" (which
                // callers rely on, [`Checker::in_param_part`]) as writing
                // through any univ_ptr may; nothing checks that.  The
                // address is the parameter's slot value when it is passed
                // by address, the slot's address when by value
                // (`dpc_ir`'s `var_addr`; Table 5-1, p. 5-5).
                if self.is_bit_field(&xs[0]) {
                    self.error(
                        span,
                        "a field of a packed record that is not a whole byte, word or longword \
                         has no address (ref 3.10.3, 3.10.7)",
                    );
                    return self.error_expr(span);
                }
                bi.univ_ptr
            }
            Builtin::Ord => {
                if !self.types.is_ordinal(xs[0].ty) {
                    self.error(span, "`ord` needs an ordinal argument");
                    return self.error_expr(span);
                }
                // p. 4-137: "returns an integer value".  The width is not
                // stated; integer32 arguments keep 32 bits (Uncertain).
                if let Some(o) = xs[0].value.as_ref().and_then(|v| v.ordinal()) {
                    return self.int_const(o, span);
                }
                self.int_result(xs[0].ty, bi.integer16)
            }
            Builtin::Chr => {
                if !self.types.is_integer(xs[0].ty) {
                    self.error(span, "`chr` needs an integer argument");
                    return self.error_expr(span);
                }
                // p. 4-39: "number & 16#FF".
                if let Some(ConstValue::Int(v)) = &xs[0].value {
                    let c = (*v & 0xFF) as u8;
                    return self.konst(ConstValue::Char(c), bi.char, span);
                }
                bi.char
            }
            // "Eof", p. 4-73: "The eof function returns a Boolean value."
            Builtin::Eof => {
                let text = matches!(self.types.kind(self.types.canon(xs[0].ty)), TypeKind::Text);
                if !(text || self.file_elem(xs[0].ty).is_some()) || !xs[0].is_designator() {
                    self.error(span, "`eof` takes a file variable (ref p. 4-73)");
                    return self.error_expr(span);
                }
                bi.boolean
            }
            // "Eoln", p. 4-75: "A variable having the text data type."
            Builtin::Eoln => {
                let text = matches!(self.types.kind(self.types.canon(xs[0].ty)), TypeKind::Text);
                if !text || !xs[0].is_designator() {
                    self.error(span, "`eoln` takes a `text` variable (ref p. 4-75)");
                    return self.error_expr(span);
                }
                bi.boolean
            }
            Builtin::Odd => {
                if !self.types.is_integer(xs[0].ty) {
                    self.error(span, "`odd` needs an integer argument");
                    return self.error_expr(span);
                }
                if let Some(ConstValue::Int(v)) = &xs[0].value {
                    return self.konst(ConstValue::Bool(v & 1 == 1), bi.boolean, span);
                }
                bi.boolean
            }
            // "Trunc", p. 4-195; "Round", p. 4-170: "returns an integer";
            // an integer32 here (the DOMAIN C compiler's `sfix32`/`dfix32`
            // into D0, reported by domain-c; bead domain-pascal-338r).
            Builtin::Trunc | Builtin::Round => {
                if !self.is_numeric(xs[0].ty) {
                    self.error(span, format!("`{name}` needs a real argument"));
                    return self.error_expr(span);
                }
                if let Some(v) = xs[0].value.as_ref().and_then(|v| v.number()) {
                    let r = if b == Builtin::Trunc { v.trunc() } else { v.round() };
                    if r.abs() < 2147483648.0 {
                        return self.int_const(r as i64, span);
                    }
                }
                bi.integer32
            }
            // The real functions: "a real value" (the pages above), a
            // double for a double argument, else a single (Uncertain: the
            // reference does not say which real type; bead
            // domain-pascal-338r).
            Builtin::Sqrt
            | Builtin::Sin
            | Builtin::Cos
            | Builtin::Exp
            | Builtin::Ln
            | Builtin::Arctan => {
                if !self.is_numeric(xs[0].ty) {
                    self.error(span, format!("`{name}` needs a real or integer argument"));
                    return self.error_expr(span);
                }
                if matches!(
                    self.types.kind(self.types.canon(xs[0].ty)),
                    TypeKind::Real { size: 8 }
                ) {
                    bi.double
                } else {
                    bi.real
                }
            }
            // "Abs", p. 4-12; "Sqr", p. 4-184: of a real, a real of its
            // type (bead domain-pascal-338r).
            Builtin::Abs | Builtin::Sqr if self.is_real(xs[0].ty) => {
                if let Some(v) = xs[0].value.as_ref().and_then(|v| v.number()) {
                    let r = if b == Builtin::Abs { v.abs() } else { v * v };
                    return self.real_const(r, xs[0].ty, span);
                }
                xs[0].ty
            }
            // "Abs", p. 4-12: "an integer value if number is an integer".
            Builtin::Abs => {
                if !self.types.is_integer(xs[0].ty) {
                    self.error(
                        span,
                        "`abs` needs an integer argument (reals are not supported)",
                    );
                    return self.error_expr(span);
                }
                if let Some(ConstValue::Int(v)) = &xs[0].value {
                    return self.int_const_checked(v.checked_abs(), span);
                }
                self.abs_result(xs[0].ty)
            }
            // "Sqr", p. 4-184: "returns an integer if n is an integer";
            // "calculates n * n" (dpc-ir `UnOp::Sqr`).  A constant
            // argument folds (ref 2.2.2.2, p. 2-12, names sqr), out of
            // range an error (ref 3.2.3).
            Builtin::Sqr => {
                if !self.types.is_integer(xs[0].ty) {
                    self.error(
                        span,
                        "`sqr` needs an integer argument (reals are not supported)",
                    );
                    return self.error_expr(span);
                }
                if let Some(ConstValue::Int(v)) = &xs[0].value {
                    return self.int_const_checked(v.checked_mul(*v), span);
                }
                self.int_result(xs[0].ty, bi.integer16)
            }
            Builtin::Lshft | Builtin::Rshft | Builtin::Arshft | Builtin::Xor => {
                if !xs.iter().all(|x| self.types.is_integer(x.ty)) {
                    self.error(span, format!("`{name}` needs integer arguments"));
                    return self.error_expr(span);
                }
                // Constant arguments (ref 2.2.2.2, p. 2-12: a const value
                // may contain "Any predefined Domain Pascal function (for
                // example, chr, sqr, lshft, sizeof, but only if the
                // argument to the function is a constant)") fold within
                // the constants' 32-bit representation (ref 3.2.3, p. 3-5),
                // as `&`, `!` and `~` of constants do.  Apollo's X11
                // x.ins.pas relies on it: `ExposureMask = LSHFT(1,15)`,
                // `OwnerGrabButtonMask = LSHFT(1,24)` (X11's 1<<15, 1<<24).
                if let (Some(ConstValue::Int(a)), Some(ConstValue::Int(n))) =
                    (&xs[0].value, &xs[1].value)
                {
                    let wide = self.int_result(xs[0].ty, xs[1].ty) == bi.integer64;
                    if let Some(v) = self.fold_bits(b, *a, *n, wide) {
                        return self.int_const(v, span);
                    }
                }
                // xor: the wider operand (Uncertain).  Shifts:
                // [`Checker::shift_result`].
                match b {
                    Builtin::Xor => self.int_result(xs[0].ty, xs[1].ty),
                    _ => self.shift_result(&xs[0]),
                }
            }
            // Appendix E, p. E-5: "oldsr := set_sr(newsr); {set_sr is a
            // function.}", expanded as "move.w SR,d0 / move.w newsr,SR /
            // move.w d0,oldsr": a word.  TODO(ref-question): the entry
            // gives no types for newsr and oldsr; a 2-byte integer
            // argument and an integer16 result are the conservative
            // reading of the `move.w`s (reference-clarifications Q16).
            Builtin::SetSr => {
                let word = match xs[0].value.as_ref().and_then(|v| v.ordinal()) {
                    Some(k) => (-32768..=65535).contains(&k),
                    None => self.types.size(xs[0].ty) == 2,
                };
                if !self.types.is_integer(xs[0].ty) || !word {
                    self.error(
                        span,
                        "`set_sr` needs a 16-bit integer argument (ref Appendix E, p. E-5)",
                    );
                    return self.error_expr(span);
                }
                bi.integer16
            }
            // "Succ", p. 4-191 / "Pred", p. 4-147: x "must be an integer,
            // Boolean, char, or enumerated expression"; the result has
            // "the same data type as x"; "Domain Pascal does not report an
            // error" out of range (also Appendix D, p. D-5: "Succ, pred,
            // and chr do not detect overflow").
            Builtin::Succ | Builtin::Pred => {
                if !self.types.is_ordinal(xs[0].ty) {
                    self.error(span, format!("`{name}` needs an ordinal argument"));
                    return self.error_expr(span);
                }
                let up = b == Builtin::Succ;
                if self.types.is_boolean(xs[0].ty) {
                    // "True--even if x already equals true" (p. 4-191);
                    // "False--even if x already equals false" (p. 4-147).
                    if xs[0].value.is_some() {
                        return self.konst(ConstValue::Bool(up), xs[0].ty, span);
                    }
                } else if let Some(k) = xs[0].value.as_ref().and_then(|v| v.ordinal()) {
                    let k = if up { k + 1 } else { k - 1 };
                    let v = match xs[0].value.as_ref().unwrap() {
                        ConstValue::Int(_) => ConstValue::Int(k),
                        ConstValue::Char(_) => ConstValue::Char(k as u8),
                        ConstValue::Enum { ty, .. } => ConstValue::Enum { ty: *ty, ord: k },
                        _ => unreachable!(),
                    };
                    return self.konst(v, xs[0].ty, span);
                }
                xs[0].ty
            }
            // "Max", p. 4-111 / "Min", p. 4-113: the arguments "must be the
            // same type or must be convertible to the same type"; unsigned
            // scalars and pointers compare unsigned, signed integers
            // signed.  Reals are out of scope (CLAUDE.md 1).
            Builtin::Max | Builtin::Min => {
                let (a, c) = (&xs[0], &xs[1]);
                let ty = if self.types.is_integer(a.ty) && self.types.is_integer(c.ty) {
                    self.int_result(a.ty, c.ty)
                } else if self.types.is_ordinal(a.ty) && self.ordinal_compatible(a.ty, c.ty) {
                    self.types.ordinal_base(a.ty).unwrap()
                } else if self.types.is_pointer(a.ty)
                    && self.types.is_pointer(c.ty)
                    && self.pointers_compatible(a.ty, c.ty)
                {
                    a.ty
                } else {
                    self.error(
                        span,
                        format!("`{name}` needs two ordinal or pointer arguments of one type"),
                    );
                    return self.error_expr(span);
                };
                if let (Some(x), Some(y)) = (
                    a.value.as_ref().and_then(|v| v.ordinal()),
                    c.value.as_ref().and_then(|v| v.ordinal()),
                ) {
                    let pick = if (b == Builtin::Max) == (x >= y) {
                        a.value.clone().unwrap()
                    } else {
                        c.value.clone().unwrap()
                    };
                    if self.types.is_integer(ty) {
                        let k = pick.ordinal().unwrap();
                        return self.int_const(k, span);
                    }
                    return self.konst(pick, ty, span);
                }
                ty
            }
            // "In_range", p. 4-104: x has "a scalar (i.e., integer, Boolean,
            // char, enumerated, or subrange) data type"; "returns true if
            // the value of x is within its defined range".
            Builtin::InRange => {
                let Some((lo, hi)) = self.types.ordinal_range(xs[0].ty) else {
                    self.error(span, "`in_range` needs a scalar argument (ref p. 4-104)");
                    return self.error_expr(span);
                };
                if let Some(k) = xs[0].value.as_ref().and_then(|v| v.ordinal()) {
                    return self.konst(ConstValue::Bool(lo <= k && k <= hi), bi.boolean, span);
                }
                bi.boolean
            }
            Builtin::Disable
            | Builtin::Enable
            | Builtin::Discard
            | Builtin::New
            | Builtin::Dispose
            | Builtin::Write
            | Builtin::Writeln
            | Builtin::Open
            | Builtin::Rewrite
            | Builtin::Close
            | Builtin::Reset
            | Builtin::Put
            | Builtin::Get
            | Builtin::Read
            | Builtin::Readln
            | Builtin::Append
            | Builtin::Ptoc
            | Builtin::Ctop
            | Builtin::Sizeof
            | Builtin::Firstof
            | Builtin::Lastof => unreachable!(),
            // "Substr", p. 4-189: src_string "A variable-length string,
            // character array, or character-string constant"; "The substr
            // function returns a variable-length string", here one as long
            // as src_string can be (bead domain-pascal-gttw).
            Builtin::Substr => {
                let n = match (&xs[0].value, self.types.kind(self.types.canon(xs[0].ty))) {
                    (Some(ConstValue::Str(t)), _) => Some(t.len() as u32),
                    (Some(ConstValue::Char(_)), _) => Some(1),
                    (_, TypeKind::Varying { max, .. }) => Some(*max),
                    _ => self.types.char_array_len(xs[0].ty),
                };
                let Some(n) = n.filter(|n| *n >= 1) else {
                    self.error(
                        xs[0].span,
                        "`substr` takes a variable-length string, character array or string \
                         constant (ref p. 4-189)",
                    );
                    return self.error_expr(span);
                };
                if !xs[1..].iter().all(|x| self.types.is_integer(x.ty)) {
                    self.error(span, "the start and length of `substr` are integers (ref p. 4-189)");
                    return self.error_expr(span);
                }
                let elem = bi.char;
                self.new_type(TypeKind::Varying { max: n, elem })
            }
        };
        Expr {
            kind: ExprKind::Builtin {
                builtin: b,
                args: xs,
            },
            ty,
            value: None,
            span,
        }
    }

    /// `lshft`, `rshft`, `arshft` or `xor` of integer constants `a` and
    /// `n`, folded in 32 bits (ref 3.2.3, p. 3-5: "When you declare an
    /// integer constant, Domain Pascal internally represents the value as a
    /// 32-bit integer").  `None`, left to run time, where the reference
    /// gives no constant value:
    ///
    /// - a shift count outside 0..=31: "Results are unpredictable if sh is
    ///   negative" ("Lshft", p. 4-109); counts of 32 or more are not
    ///   described;
    /// - `rshft` of a negative constant: p. 4-171 gives both the 32-bit
    ///   result ("if num is negative and is a 32-bit integer, the result
    ///   of an rshft is always positive") and, for a 16-bit num stored in
    ///   16 bits, the narrowed one (`rshft(-9, 3)` is -2); which one a
    ///   negative *constant* gets is not stated.
    ///
    /// `wide`: an integer64 operand (dpc's extension): the same in 64 bits.
    fn fold_bits(&self, b: Builtin, a: i64, n: i64, wide: bool) -> Option<i64> {
        if wide {
            return match b {
                Builtin::Xor => Some(a ^ n),
                _ if !(0..=63).contains(&n) => None,
                Builtin::Lshft => Some(((a as u64) << n) as i64),
                Builtin::Rshft if a >= 0 => Some(((a as u64) >> n) as i64),
                Builtin::Arshft => Some(a >> n),
                _ => None,
            };
        }
        let a32 = a as i32;
        match b {
            // "Xor", p. 4-221: the bitwise exclusive or.
            Builtin::Xor => Some((a32 ^ (n as i32)) as i64),
            _ if !(0..=31).contains(&n) => None,
            // "Lshft", p. 4-109: zeros shifted in on the right; bits
            // shifted out on the left are lost.
            Builtin::Lshft => Some(((a32 as u32) << n) as i32 as i64),
            // "Rshft", p. 4-171: zeros shifted in from the left.
            Builtin::Rshft if a >= 0 => Some(((a32 as u32) >> n) as i64),
            // "Arshft", p. 4-29: the sign bit preserved.
            Builtin::Arshft => Some((a32 >> n) as i64),
            _ => None,
        }
    }

    /// `sizeof(x)`, `firstof(x)`, `lastof(x)`: `x` is a type name or a
    /// variable (and for `sizeof` also a constant or a string); the value
    /// is always a compile-time constant.
    fn type_inquiry(&mut self, b: Builtin, name: &str, args: &[ast::Expr], span: Span) -> Expr {
        if args.is_empty() {
            self.error(span, format!("`{name}` takes 1 argument"));
            return self.error_expr(span);
        }
        if args.len() > 1 {
            if b == Builtin::Sizeof {
                // "Sizeof", p. 4-181: "sizeof(x, tag1, ... tagN)" gives the
                // size of a variant record for the given tags.  How the
                // size of one variant is rounded is not stated.
                self.unsupported(
                    span,
                    "`sizeof` of a variant record with tags (ref p. 4-182)",
                );
            } else {
                self.error(span, format!("`{name}` takes 1 argument"));
            }
            return self.error_expr(span);
        }
        // A type name, or an expression.
        let (ty, value) = match &args[0].kind {
            ast::ExprKind::Name(id) if matches!(self.lookup(&id.name), Some(Sym::Type(_))) => {
                let Some(Sym::Type(t)) = self.lookup(&id.name).cloned() else {
                    unreachable!()
                };
                (t, None)
            }
            _ => {
                let x = self.expr(&args[0]);
                if self.types.is_error(x.ty) {
                    return self.error_expr(span);
                }
                // "Firstof", p. 4-87 / "Lastof", p. 4-106: "x Is either a
                // variable or the name of a data type"; "Sizeof", p. 4-181:
                // "a type ..., a variable, a constant, or a string".
                let sizeof_const = b == Builtin::Sizeof && x.value.is_some();
                if !(x.is_designator() || sizeof_const) {
                    self.error(span, format!("`{name}` needs a type name or a variable"));
                    return self.error_expr(span);
                }
                // A packed field that fills a byte has the one-byte view
                // of its type ([`Self::byte_field_type`]); `sizeof` of it
                // stays the size of the declared type, as for any other
                // packed field (a bit field's is its type's too).
                let declared = match &x.kind {
                    ExprKind::Field { bits: Some(_), .. } => self
                        .byte_fields
                        .iter()
                        .find_map(|(&t, &v)| (v == x.ty).then_some(t)),
                    _ => None,
                };
                (declared.unwrap_or(x.ty), x.value)
            }
        };
        if self.types.is_error(ty) {
            return self.error_expr(span);
        }
        if b == Builtin::Sizeof {
            // "Sizeof returns an integer equal to the number of bytes that
            // the program uses to store x" (p. 4-181); of a string
            // constant, its length ("SIZEOF('wildebeest')" is 10, p. 4-182).
            let n = match (&value, self.types.kind(ty)) {
                (Some(ConstValue::Str(s)), _) => s.len() as u32,
                _ => self.types.size(ty),
            };
            if (32768..65536).contains(&n) {
                self.sizeof_words.insert(span);
            }
            return self.int_const(n as i64, span);
        }
        let first = b == Builtin::Firstof;
        // The tables of "Firstof" (p. 4-87) and "Lastof" (p. 4-106).
        let (v, vty) = match self.types.kind(ty).clone() {
            TypeKind::Integer16 | TypeKind::Integer32 if first => {
                // TODO(ref-question): p. 4-87 (checked in the PDF, p. 220)
                // gives -32767 for integer/integer16 and -2147483647 for
                // integer32, one more than the types' least values
                // (reference-clarifications Q17).  Refused until settled.
                self.unsupported(
                    span,
                    "`firstof` of integer, integer16 or integer32 (ref p. 4-87 gives -32767 and \
                     -2147483647; open question)",
                );
                return self.error_expr(span);
            }
            TypeKind::Integer16 => (ConstValue::Int(32767), ty),
            TypeKind::Integer32 => (ConstValue::Int(2147483647), ty),
            // dpc's integer64: its range, -2**63 .. 2**63 - 1.
            TypeKind::Integer64 => (ConstValue::Int(if first { i64::MIN } else { i64::MAX }), ty),
            TypeKind::Char => (ConstValue::Char(if first { 0 } else { 255 }), ty),
            TypeKind::Boolean => (ConstValue::Bool(!first), ty),
            TypeKind::Enum { consts } => (
                ConstValue::Enum {
                    ty,
                    ord: if first { 0 } else { consts.len() as i64 - 1 },
                },
                ty,
            ),
            // Not in the tables; "returns the first [final] possible value
            // of x" (pp. 4-87, 4-106): the bound of the subrange.
            TypeKind::Subrange { base, lo, hi } => {
                let k = if first { lo } else { hi };
                let v = match self.types.kind(base) {
                    TypeKind::Char => ConstValue::Char(k as u8),
                    TypeKind::Boolean => ConstValue::Bool(k != 0),
                    TypeKind::Enum { .. } => ConstValue::Enum { ty: base, ord: k },
                    _ => ConstValue::Int(k),
                };
                (v, ty)
            }
            // "The lower [upper] bound of the subrange that defines the
            // array's size": a value of the index type.
            TypeKind::Array { index, .. } => {
                let Some((lo, hi)) = self.types.ordinal_range(index) else {
                    return self.error_expr(span);
                };
                let k = if first { lo } else { hi };
                let base = self.types.ordinal_base(index).unwrap();
                let v = match self.types.kind(base) {
                    TypeKind::Char => ConstValue::Char(k as u8),
                    TypeKind::Boolean => ConstValue::Bool(k != 0),
                    TypeKind::Enum { .. } => ConstValue::Enum { ty: base, ord: k },
                    _ => ConstValue::Int(k),
                };
                (v, index)
            }
            // "varying array: 1" (p. 4-87); "The maximum length of the
            // array" (p. 4-106).
            TypeKind::Varying { max, .. } => {
                return self.int_const(if first { 1 } else { max as i64 }, span);
            }
            _ => {
                self.error(
                    span,
                    format!(
                        "`{name}` of {} (ref pp. 4-87, 4-106: not a record, file, set, \
                         floating-point or pointer type)",
                        self.types.display(ty)
                    ),
                );
                return self.error_expr(span);
            }
        };
        if let ConstValue::Int(k) = v {
            if matches!(
                self.types.kind(vty),
                TypeKind::Integer16 | TypeKind::Integer32 | TypeKind::Integer64
            ) {
                return self.int_const(k, span);
            }
        }
        self.konst(v, vty, span)
    }

    // -----------------------------------------------------------------
    // Compatibility (ISO 7185 6.4.5/6.4.6, which the reference assumes;
    // Domain extensions cited where used)
    // -----------------------------------------------------------------

    fn same_type(&self, a: TypeId, b: TypeId) -> bool {
        self.types.canon(a) == self.types.canon(b)
            || self.types.is_error(a)
            || self.types.is_error(b)
    }

    /// Ordinal types with the same host type.  integer16 and integer32 (and
    /// their subranges) are one host: Domain Pascal mixes them freely in
    /// expressions (ref 4.3.1 p. 4-5).
    fn ordinal_compatible(&self, a: TypeId, b: TypeId) -> bool {
        if self.types.is_error(a) || self.types.is_error(b) {
            return true;
        }
        match (self.types.ordinal_base(a), self.types.ordinal_base(b)) {
            (Some(x), Some(y)) => x == y || (self.types.is_integer(x) && self.types.is_integer(y)),
            _ => false,
        }
    }

    fn sets_compatible(&self, a: TypeId, b: TypeId) -> bool {
        match (self.types.kind(a), self.types.kind(b)) {
            (TypeKind::Set { elem: x }, TypeKind::Set { elem: y }) => {
                self.ordinal_compatible(*x, *y)
            }
            _ => false,
        }
    }

    /// A pointer argument for a `var`, `out` or `in out` parameter of
    /// another pointer type, one of the two being `univ_ptr`: ref 3.13.2,
    /// p. 3-50, a `univ_ptr` may be used as a "Formal or actual parameter
    /// for any pointer type" (Apollo's ios.ins.pas `ios_$locate`'s `OUT b:
    /// univ_ptr` is passed typed pointers, e.g. domain_examples
    /// enscramble.pas).
    fn univ_ptr_param(&self, arg: TypeId, param: TypeId) -> bool {
        let univ = |t: TypeId| matches!(self.types.kind(self.types.canon(t)), TypeKind::UnivPtr);
        self.types.is_pointer(arg) && self.types.is_pointer(param) && (univ(arg) || univ(param))
    }

    /// An integer subrange and an integer type (`integer`, `integer16`,
    /// `integer32`), or two integer subranges: the mix the reference allows
    /// for `var`, `out` and `in out` arguments.  Ref Appendix D, ISO
    /// 6.6.3.5/6.6.3.6, p. D-3: "Domain Pascal treats integer and subrange
    /// of integer as identical"; clarification Q38 (accepted quietly).
    /// Sizes are not compared here: see [`Checker::integer_subrange_param`].
    fn integer_subrange_mix(&self, arg: TypeId, param: TypeId) -> bool {
        let sub = |t: TypeId| matches!(self.types.kind(t), TypeKind::Subrange { .. });
        self.types.is_integer(arg) && self.types.is_integer(param) && (sub(arg) || sub(param))
    }

    /// [`Checker::integer_subrange_mix`] with the argument's storage size
    /// equal to the parameter's.  The argument is passed by its address, so
    /// a 2-byte variable for a 4-byte parameter (or the reverse) would make
    /// the callee read or write the wrong bytes; that mix stays refused (the
    /// lead's limit in clarification Q38, not settled by the ruling).
    fn integer_subrange_param(&self, arg: TypeId, param: TypeId) -> bool {
        self.integer_subrange_mix(arg, param) && self.types.size(arg) == self.types.size(param)
    }

    /// `nil` and `univ_ptr` are compatible with every pointer (ref 3.13.2
    /// p. 3-50).  Two `^T` types are compatible when they point to the same
    /// type (TODO(ref-question): p. 4-144 says only "compatible pointer";
    /// name equivalence of the pointer types themselves would be stricter).
    fn pointers_compatible(&self, a: TypeId, b: TypeId) -> bool {
        use TypeKind as K;
        match (self.types.kind(a), self.types.kind(b)) {
            (K::Nil, _) | (_, K::Nil) | (K::UnivPtr, _) | (_, K::UnivPtr) => true,
            (K::Pointer { target: x }, K::Pointer { target: y }) => {
                self.types.canon(*x) == self.types.canon(*y) || self.same_type(a, b)
            }
            (K::RoutinePointer(x), K::RoutinePointer(y)) => a == b || x == y,
            _ => false,
        }
    }

    /// A record or an array (not a string literal).
    fn is_structured(&self, t: TypeId) -> bool {
        matches!(
            self.types.kind(self.types.canon(t)),
            TypeKind::Record(_) | TypeKind::Array { .. }
        )
    }

    /// Strings and char arrays of equal length (ref "Array Operations",
    /// p. 4-26).
    /// A string (or character) constant shorter than `n`, padded with
    /// blanks to `n` characters ([`Self::binary`]'s comparisons); `None`
    /// for anything else.
    fn padded_string(&mut self, e: &Expr, n: u32) -> Option<Expr> {
        let mut bytes = match &e.value {
            Some(ConstValue::Str(s)) => s.clone(),
            Some(ConstValue::Char(c)) => vec![*c],
            _ => return None,
        };
        if bytes.len() as u32 >= n {
            return None;
        }
        bytes.resize(n as usize, b' ');
        let ty = self.string_type(n);
        Some(self.konst(ConstValue::Str(bytes), ty, e.span))
    }

    /// Whether `a` and `b` compare as variable-length strings ("Comparing
    /// Variable-Length Strings", p. 4-207): two of them, whatever their
    /// maximum sizes, or one and a string or character constant (Reported
    /// by domain-c and ../source: the DOMAIN C compiler's and /lib/ftnlib's
    /// `substr(...) = 'text'`; bead domain-pascal-u51r).  A character array
    /// is not among them: the reference does not say and no site is known.
    fn varying_comparable(&self, a: &Expr, b: &Expr) -> bool {
        let varying =
            |x: &Expr| matches!(self.types.kind(self.types.canon(x.ty)), TypeKind::Varying { .. });
        let constant =
            |x: &Expr| matches!(x.value, Some(ConstValue::Str(_)) | Some(ConstValue::Char(_)));
        (varying(a) && (varying(b) || constant(b))) || (constant(a) && varying(b))
    }

    fn strings_compatible(&self, a: TypeId, b: TypeId) -> bool {
        let len = |t: TypeId| match self.types.kind(t) {
            TypeKind::StringLit { len } => Some(*len),
            _ => self.types.char_array_len(t),
        };
        matches!((len(a), len(b)), (Some(x), Some(y)) if x == y)
    }

    /// Check that `x` may be assigned to an object of type `dst`; report
    /// error 79 (p. 9-32) if not.  Returns whether it may.
    fn check_assignable(&mut self, dst: TypeId, x: &Expr, span: Span) -> bool {
        let src = x.ty;
        if let (ExprKind::RoutineAddr(r), TypeKind::RoutinePointer(sig)) =
            (&x.kind, self.types.kind(dst))
        {
            // ref p. 4-146: the extra check of a routine's address against
            // a routine pointer type.  A parameterless `^procedure` is a
            // generic code pointer: any routine's address may go there
            // (owner's ruling 2026-11-27, reference-clarifications "A
            // parameterless ^procedure as a generic code pointer"; Apollo's
            // /sys/ins/trait.ins.pas `trait_$operation_proc_t =
            // ^procedure;` holding routines of 3..6 parameters).  Any
            // pointer type that declares parameters, and a function
            // pointer type, keeps the exact match.
            let generic = sig.params.is_empty() && sig.result.is_none();
            if !generic
                && !self.routine_matches(*r, sig, self.routine_param_types.contains(&dst))
            {
                self.error(
                    span,
                    format!(
                        "`{}` does not match the routine pointer type {} (ref p. 4-146)",
                        self.routines[r.0 as usize].name,
                        self.types.display(dst)
                    ),
                );
                return false;
            }
            return true;
        }
        let file = |t: TypeId| {
            matches!(self.types.kind(self.types.canon(t)), TypeKind::Text | TypeKind::File { .. })
        };
        if file(dst) || file(src) {
            self.unsupported(span, "assigning or passing a file by value");
            return false;
        }
        if self.types.is_error(dst) || self.types.is_error(src) || self.same_type(dst, src) {
            return true;
        }
        // A real from a real of the other precision or an integer
        // (ref 4.3, "Assignment": an integer is converted; single and
        // double mix, the DOMAIN C compiler's `real := double` through
        // `jsr fpp_$`, reported).
        if self.is_real(dst) && self.is_numeric(src) {
            return true;
        }
        // A string or character constant to a varying string of room
        // enough ("Variable-Length String Operations", p. 4-204: "You may
        // assign a character constant, string constant, or character array
        // to a variable-length string").
        if let TypeKind::Varying { max, .. } = self.types.kind(dst) {
            let len = match (&x.value, self.types.kind(src)) {
                (Some(ConstValue::Str(t)), _) => Some(t.len() as u32),
                (Some(ConstValue::Char(_)), _) => Some(1),
                _ => None,
            };
            if let Some(len) = len {
                if len <= *max {
                    return true;
                }
            }
            // "varying := varying" (p. 4-205): of any maximum, the source's
            // current length and trailing null copied (bead
            // domain-pascal-gttw).
            if matches!(self.types.kind(self.types.canon(src)), TypeKind::Varying { .. }) {
                return true;
            }
        }
        let ok = if self.types.is_ordinal(dst) && self.types.is_ordinal(src) {
            if !self.ordinal_compatible(dst, src) {
                false
            } else {
                // A constant must lie in the destination's range, except
                // for an integer subrange: ref Appendix D, ISO 6.4.6,
                // p. D-3, "You may make an assignment from an integer
                // expression that includes a value outside one of the
                // variables' declared subranges"; clarification Q38: the
                // destination keeps the constant's low bytes (as Q41's
                // narrowing).
                let int_subrange = self.types.is_integer(dst)
                    && matches!(self.types.kind(dst), TypeKind::Subrange { .. });
                if let (false, Some(k), Some((lo, hi))) = (
                    int_subrange,
                    x.value.as_ref().and_then(|v| v.ordinal()),
                    self.types.ordinal_range(dst),
                ) {
                    // `sizeof` "returns an integer value" (p. 4-181), an
                    // `integer` being 16 bits (3.2.1): a size of 32768..65535
                    // into an `integer` is its word (Reported by ../source:
                    // db's log_$init passes sizeof(reply) = 33280 to an `in
                    // resp_len: integer`, the image pushing the word
                    // 16#8200 by reference).  Best effort.
                    if self.sizeof_words.contains(&x.span)
                        && matches!(self.types.kind(self.types.canon(dst)), TypeKind::Integer16)
                    {
                        if let Err(d) = dpc_syntax::diag::best_effort(Diagnostic::error(
                            span,
                            "a `sizeof` of 32768..65535 bytes as an `integer` (its word, ref \
                             p. 4-181 \"returns an integer value\"; db's log_$init) is not \
                             supported yet",
                        )) {
                            self.errors.push(d);
                        }
                        return true;
                    }
                    if k < lo || k > hi {
                        self.error(
                            span,
                            format!(
                                "constant {k} is out of range for {}",
                                self.types.display(dst)
                            ),
                        );
                        return false;
                    }
                }
                true
            }
        } else if matches!(self.types.kind(dst), TypeKind::Set { .. }) {
            self.sets_compatible(dst, src)
        } else if self.types.is_pointer(dst) && self.types.is_pointer(src) {
            !matches!(self.types.kind(dst), TypeKind::Nil) && self.pointers_compatible(dst, src)
        } else if let Some(n) = self.types.char_array_len(dst) {
            match self.types.kind(src) {
                // ref p. 4-26: a string no longer than the array.
                TypeKind::StringLit { len } => *len <= n,
                // A one-character constant is a char (ref 2.1.5) but assigns
                // like a string of one: /com/lst 0x9094 `moveb #46,(A0)+`, then
                // the blanks; /com/edacl 0x9A7A `#37`, /com/cmf 0xA7A4 `#45`.
                _ if matches!(x.value, Some(ConstValue::Char(_))) => n >= 1,
                // ... and a char array of the same size.
                _ => self.types.char_array_len(src) == Some(n),
            }
        } else {
            false
        };
        if !ok {
            self.error(
                span,
                format!(
                    "Assignment statement expression is not compatible with the assignment variable ({} := {})",
                    self.types.display(dst),
                    self.types.display(src)
                ),
            );
        }
        ok
    }
}

/// "1 byte", "2 bytes".
fn bytes(n: u32) -> String {
    if n == 1 {
        "1 byte".into()
    } else {
        format!("{n} bytes")
    }
}

/// A routine's parameters as (mode, univ, type, convention).
fn r_sig(r: &Routine) -> Vec<(ParamMode, bool, TypeId, conv::ParamConv)> {
    r.params
        .iter()
        .map(|p| (p.mode, p.univ, p.ty, p.conv))
        .collect()
}

fn merge_options(a: &mut RoutineOptions, b: &RoutineOptions) {
    a.forward |= b.forward;
    a.extern_ |= b.extern_;
    a.internal |= b.internal;
    a.variable |= b.variable;
    a.abnormal |= b.abnormal;
    a.val_param |= b.val_param;
    a.nosave |= b.nosave;
    a.noreturn |= b.noreturn;
    a.d0_return |= b.d0_return;
    a.a0_return |= b.a0_return;
    a.c_param |= b.c_param;
}

fn label_name(l: &ast::Label) -> String {
    match l {
        ast::Label::Int(n, _) => n.to_string(),
        ast::Label::Ident(i) => i.name.clone(),
    }
}

/// The bits a packed record's fields occupy (ref 3.10.7): the end of its
/// last field, over the variant part's arms ([`Checker::sized`]).
fn packed_record_bits(rec: &crate::types::RecordType) -> u32 {
    fn end(fields: &[crate::types::Field], v: Option<&crate::types::VariantPart>) -> u32 {
        let mut e = fields
            .iter()
            .filter_map(|f| f.bits.map(|b| b.bit + b.width))
            .max()
            .unwrap_or(0);
        if let Some(v) = v {
            if let Some(b) = v.tag.as_ref().and_then(|t| t.bits) {
                e = e.max(b.bit + b.width);
            }
            for a in &v.arms {
                e = e.max(end(&a.fields, a.variant.as_deref()));
            }
        }
        e
    }
    end(&rec.fields, rec.variant.as_deref())
}
