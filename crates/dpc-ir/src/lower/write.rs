//! `write` and `writeln` to the standard output ("Write, Writeln", pp.
//! 4-215..4-220), best effort (not byte-identical; bead
//! domain-pascal-338r, domain-c's gap 4; no kernel site): calls of the
//! Pascal run time's PAS_$WRITE, one per item, and PAS_$WRITELN, as the
//! DOMAIN C compiler (Pascal Rev 8.89) compiles them (reported by
//! domain-c: c_macro_utl's messages, objio's check_init).  The run time's
//! headings are ../source's lib/ftnlib/pasio.pas (SR10.2 ftnlib):
//!
//! ```text
//! procedure pas_$write(fmt: fmt_t; var f: univ char; in v: univ value_t;
//!     width: integer; digits: integer; in names: univ names_t);
//!     options(val_param);
//! procedure pas_$writeln(var f: univ char);
//! ```
//!
//! `fmt` is a packed word (../source evidence/lib/ftnlib/pasio.codegen.md):
//! the high byte the default width, bits 7..6 the width's form (0 none, 1
//! a width, 2 a width and digits), 5..4 the size (1 byte, 2 word, 3
//! long), 3..0 the kind (0 integer, 1 integer32, 2 char, 3 character
//! array, 4 boolean, 5 enumeration, 6 real, 7 double, 8 unsigned, 9
//! unsigned32, 10 varying string; 11 integer64, dpc's own, which only
//! its aarch64 run time reads: Apollo's has no 64-bit integers).  The default widths are the DOMAIN C
//! compiler's words where seen (domain-c's rev889-patterns 170: integers
//! 10, booleans and enumerations 15, doubles 24, chars 1, character
//! arrays 0), the reference's 13 for a single (p. 4-218; Uncertain).
//! For a character array `width` is the array's length and `digits` the
//! field width.  The file is `PAS_$OUTPUT`, the run time's standard
//! output (`PAS_$INPUT` for `read`), through its cell in a program.

use super::*;

const KIND_INTEGER: u16 = 0;
const KIND_INTEGER32: u16 = 1;
const KIND_CHAR: u16 = 2;
const KIND_CHARS: u16 = 3;
const KIND_BOOLEAN: u16 = 4;
const KIND_ENUM: u16 = 5;
const KIND_REAL: u16 = 6;
const KIND_DOUBLE: u16 = 7;
const KIND_UNSIGNED: u16 = 8;
const KIND_UNSIGNED32: u16 = 9;
/// dpc's: a 64-bit integer (`integer64`, an 8-byte pointer).
const KIND_INTEGER64: u16 = 11;
const KIND_VARYING: u16 = 10;

/// A field width or digits: `None` for [`dpc_sema::NO_FIELD`].
fn field(e: &SExpr) -> Option<&SExpr> {
    match &e.value {
        Some(ConstValue::Int(dpc_sema::NO_FIELD)) => None,
        _ => Some(e),
    }
}

/// A word value argument (`width`, `digits`).
fn word(p: &Program, e: Option<&SExpr>) -> Res<Arg> {
    let ty = Scalar::signed(Width::Word);
    let value = match e {
        Some(e) => match &e.value {
            Some(v) => const_of(v, ty, e.span)?,
            None => convert(value_of(p, e)?, ty),
        },
        None => Expr::Const { value: 0, ty },
    };
    Ok(Arg::Value { value, slot: 2 })
}

/// An enumeration's name table: a word count, then the names as counted
/// strings in upper case (pasio.codegen.md; domain-c's rev889-patterns
/// 65: the IL node kinds' names).
fn names_table(consts: &[String]) -> Vec<u8> {
    let mut b = super::word_bytes(consts.len() as u16).to_vec();
    for c in consts {
        b.push(c.len() as u8);
        b.extend(c.to_ascii_uppercase().bytes());
    }
    if b.len() % 2 == 1 {
        b.push(0);
    }
    b
}

/// The item `v`'s address: a variable's, a string or character constant's
/// cell, or a frame temporary holding its value.  A character constant's
/// cell: Reported by ../source, SR10.2 /com/edsd add_mail_info 0x8666
/// `pea (0x8308,PC)` for `write('"')`, no temporary.
fn item(p: &Program, v: &SExpr) -> Res<Arg> {
    if let Some(ConstValue::Str(_) | ConstValue::Char(_)) = &v.value {
        return Ok(Arg::Address {
            addr: Addr::Const(pool_const(p, v.value.as_ref().unwrap(), v.ty, v.span)?),
            slot: 4,
            writable: false,
            held: crate::HeldArg::default(),
        });
    }
    if let Some(q) = real::prec_of(p, v.ty) {
        if let Some(a) = real::arg(p, v, q)? {
            return Ok(a);
        }
    }
    if v.value.is_none() && v.is_designator() && bit_field(p, v)?.is_none() {
        return Ok(Arg::Address {
            addr: addr_of(p, v)?,
            slot: 4,
            writable: false,
            held: crate::HeldArg::default(),
        });
    }
    Ok(Arg::Temp {
        value: value_of(p, v)?,
        offset: 0,
        slot: 4,
        low: 0,
    })
}

/// An integer item written as a longword, not as the two bytes its type
/// has: one stored in a byte (`[byte] 0..255`, a packed record's field),
/// widened into a temporary (Reported by domain-c: cc.a88k 0x21A2F4
/// `clr.l D0; move.b (78,A2),D0; move.l D0,(-16,A6); pea (-16,A6)`,
/// format 16#0A79; bead domain-pascal-cbm2); and in Rev 8.89 a
/// non-negative literal, a longword in the code (`pea (d,PC)`, 16#0A79,
/// for `write(0:5)`: cc.m68k 0x97268, cc.a88k 0x20B438, 9 of 9, all the
/// literal 0; other values Uncertain; bead domain-pascal-v0qn).
fn long_item(p: &Program, v: &SExpr) -> Res<Option<Arg>> {
    let ty = p.types.canon(v.ty);
    if !p.types.is_integer(ty) || p.types.size(ty) != 2 {
        return Ok(None);
    }
    if let Some(c) = &v.value {
        let n = c.ordinal().unwrap_or(-1);
        if !rev_8_89(p) || !(0..=0x7fff_ffff).contains(&n) {
            return Ok(None);
        }
        let n = n as u32;
        let bytes = if super::big_endian() {
            n.to_be_bytes()
        } else {
            n.to_le_bytes()
        };
        return Ok(Some(Arg::Address {
            addr: Addr::Const(PoolConst {
                bytes: bytes.to_vec(),
                key: ty.0,
                symbol: None,
                text: None,
            }),
            slot: 4,
            writable: false,
            held: crate::HeldArg::default(),
        }));
    }
    if !v.is_designator() || bit_field(p, v)?.is_some() {
        return Ok(None);
    }
    let value = value_of(p, v)?;
    if value.ty().width != Width::Byte {
        return Ok(None);
    }
    let long = Scalar::integer(Width::Long, value.ty().sign);
    Ok(Some(Arg::Temp {
        value: convert(value, long),
        offset: 0,
        slot: 4,
        low: 0,
    }))
}

/// Whether the integer item `v` of type `ty` is written as unsigned: one
/// of an unsigned type, of any subrange from 0 up (SR10.2 /com/db eval
/// 0x1079C 16#0A28 for a `0..15`), and an operation whose value is
/// unsigned (0x2555C 16#0A79 for the sum of two `linteger`s; Reported by
/// ../source, bead domain-pascal-bfwt7).
fn unsigned_item(p: &Program, v: &SExpr, ty: TypeId) -> Res<bool> {
    if sign_of(&p.types, ty) == Sign::Unsigned
        || matches!(p.types.kind(ty), TypeKind::Subrange { lo: 0.., .. })
    {
        return Ok(true);
    }
    let operation = v.value.is_none()
        && !v.is_designator()
        && !matches!(v.kind, ExprKind::Call(_));
    Ok(operation && value_of(p, v)?.ty().sign == Sign::Unsigned)
}

/// One item's format ([`format`]): the format word, the `width` and
/// `digits` arguments, the enumeration's names, and how many of the
/// arguments after the item the call passes ([`call`]).
struct Format {
    fmt: u16,
    width: Arg,
    digits: Arg,
    names: Option<Vec<u8>>,
    /// The arguments after the item that the run time reads for this
    /// item: 0 (none), 1 (`width`), 2 (`width`, `digits`) or 3 (and
    /// `names`).
    used: usize,
}

/// The format of the item `v` of type `ty`, with its field width `w` and
/// digits `d` (`None` for a `read` item and an absent field); `long`: the
/// sign of an integer item passed as a longword ([`long_item`]).
fn format(
    p: &Program,
    v: &SExpr,
    w: Option<&SExpr>,
    d: Option<&SExpr>,
    long: Option<Sign>,
) -> Res<Format> {
    let ty = p.types.canon(v.ty);
    let size = if long.is_some() { 4 } else { p.types.size(ty) };
    let size_code = match size {
        1 => 1u16,
        2 => 2,
        _ => 3,
    };
    let mut names = None;
    let (default, kind, mut width_arg, mut digits_arg) = if let Some(n) = p.types.char_array_len(ty)
    {
        // A character array: `width` its length, `digits` the field.
        let n = Expr::Const {
            value: n as i64,
            ty: Scalar::signed(Width::Word),
        };
        (0u16, KIND_CHARS, Arg::Value { value: n, slot: 2 }, word(p, w)?)
    } else if let TypeKind::StringLit { len } = p.types.kind(ty) {
        let n = Expr::Const {
            value: *len as i64,
            ty: Scalar::signed(Width::Word),
        };
        (0, KIND_CHARS, Arg::Value { value: n, slot: 2 }, word(p, w)?)
    } else {
        let (default, kind) = match p.types.kind(ty) {
            TypeKind::Varying { .. } => (0, KIND_VARYING),
            TypeKind::Real { size: 4 } => (13, KIND_REAL),
            TypeKind::Real { .. } => (24, KIND_DOUBLE),
            TypeKind::Boolean => (15, KIND_BOOLEAN),
            TypeKind::Char => (1, KIND_CHAR),
            TypeKind::Enum { consts } => {
                names = Some(names_table(consts));
                (15, KIND_ENUM)
            }
            _ if p.types.is_char(ty) => (1, KIND_CHAR),
            _ if matches!(p.types.kind(ty), TypeKind::Subrange { .. })
                && p
                    .types
                    .ordinal_base(ty)
                    .is_some_and(|b| matches!(p.types.kind(b), TypeKind::Enum { .. })) =>
            {
                let b = p.types.ordinal_base(ty).unwrap();
                if let TypeKind::Enum { consts } = p.types.kind(b) {
                    names = Some(names_table(consts));
                }
                (15, KIND_ENUM)
            }
            // A pointer: as an integer32 (reported: 0x0A31); one of 8
            // bytes as an integer64.
            _ if p.types.is_pointer(ty) && size == 8 => (10, KIND_INTEGER64),
            _ if p.types.is_pointer(ty) => (10, KIND_INTEGER32),
            _ if p.types.is_integer(ty) => {
                let unsigned = match long {
                    Some(sign) => sign == Sign::Unsigned,
                    None => unsigned_item(p, v, ty)?,
                };
                let kind = match (size, unsigned) {
                    (8, _) => KIND_INTEGER64,
                    (4, false) => KIND_INTEGER32,
                    (4, true) => KIND_UNSIGNED32,
                    (_, false) => KIND_INTEGER,
                    (_, true) => KIND_UNSIGNED,
                };
                (10, kind)
            }
            _ => return Err(unsupported(v.span, "reading or writing a value of this type is")),
        };
        (default, kind, word(p, w)?, word(p, d)?)
    };
    let form = match (w, d) {
        (None, _) => 0u16,
        (Some(_), None) => 1,
        (Some(_), Some(_)) => 2,
    };
    // A character array's field is its `digits`: form 1 when given.
    if kind == KIND_CHARS {
        digits_arg = word(p, w)?;
    }
    if matches!(kind, KIND_CHARS | KIND_VARYING) && w.is_none() {
        digits_arg = word(p, None)?;
    }
    if kind == KIND_VARYING {
        width_arg = word(p, w)?;
    }
    // The pushes stop at the last argument the run time reads for the
    // item (reported: SR10.2 /com/help, a string `move.w #len; pea;
    // move.l (-4,A5),-(SP); move.w #3,-(SP)`, 12 bytes, a char `subq.l
    // #2,SP; pea; move.l; move.w #$0102`; domain-c's scan of Rev 8.89,
    // bead domain-pascal-j714: an integer without a width `pea; move.l;
    // move.w #$0A31` at cc.m68k 0xBD47A; owner 2026-11-26 lifted this
    // form).
    let used = if names.is_some() {
        3
    } else if form == 2 || (kind == KIND_CHARS && w.is_some()) {
        2
    } else if form == 1 || kind == KIND_CHARS {
        1
    } else {
        0
    };
    // The size field of a char or a character array: 0 in SR10.2 /com
    // (Reported by ../source: help `move.w #3` for a string, `$0102` for a
    // char; edsd `$43` and `$0142` with a width); 1 and 3 in the DOMAIN C
    // compiler's (Pascal Rev 8.89, reported by domain-c: `$33`, `$0112`,
    // `$73`, `$0152`), under `--rev889-format-words` (owner's
    // orchestrator, 2026-11-26).
    // By the unit's compiler revision (Reported by ../source,
    // evidence/com/fmtwords-callcompare-survey.txt, all 30 /com binaries
    // calling pas_$write): v2050 and v2192 always 0 (help, edsd, siotf,
    // tgmr); v2055 1 for a byte, 0 for a word, 2 for more (ios_test:
    // 0x0112 char, 0x0A00 integer16, 0x0A21 integer32, 0x0023 a string
    // constant, 0x0F05 an enumeration, 0x0F14 a boolean); v2057 and 8.x
    // 1, 2 and 3 by size, a string constant by its length (2 chars 0x23,
    // 3 or more 0x33; ad, v2057, against tgmr's 0x03).  Without a
    // revision the earlier reading stays.
    let size_code = match p.compiler_revision.as_deref() {
        Some("v2050") | Some("v2192") => 0,
        Some("v2055") => match size {
            1 => 1,
            2 => 0,
            _ => 2,
        },
        Some(_) => size_code,
        None if matches!(kind, KIND_CHAR | KIND_CHARS) && !p.rev889_format_words => 0,
        None => size_code,
    };
    Ok(Format {
        fmt: (default << 8) | (form << 6) | (size_code << 4) | kind,
        width: width_arg,
        digits: digits_arg,
        names,
        used,
    })
}

/// The run time's standard text file `name` (`PAS_$OUTPUT`, `PAS_$INPUT`):
/// in a program through its cell below the data base, as another unit's
/// variable (/com/help `move.l (-4,A5),-(SP)` for the output, `(-8,A5)`
/// for the input; codegen-patterns 4, "Main programs"), else its address.
fn file(p: &Program, name: &str) -> Arg {
    Arg::Address {
        addr: extern_addr(p, name),
        slot: 4,
        writable: true,
        held: crate::HeldArg::default(),
    }
}

/// A call of the run time's PAS_$WRITE or PAS_$READ for one item:
/// `fmt`, the file, the item, then the arguments [`Format::used`] counts,
/// a pad word first when they are not a multiple of 4 bytes.
fn call(p: &Program, routine: &str, f: Format, ty: TypeId, file_arg: Arg, item_arg: Arg) -> Call {
    let _ = p;
    let fmt = Arg::Value {
        value: Expr::Const {
            value: f.fmt as i64,
            ty: Scalar::unsigned(Width::Word),
        },
        slot: 2,
    };
    let names = match f.names {
        Some(bytes) => Arg::Address {
            addr: Addr::Const(PoolConst {
                bytes,
                key: ty.0,
                symbol: None,
                text: None,
            }),
            slot: 4,
            writable: false,
            held: crate::HeldArg::default(),
        },
        None => Arg::Value {
            value: Expr::Const {
                value: 0,
                ty: Scalar::unsigned(Width::Long),
            },
            slot: 4,
        },
    };
    let mut args = vec![fmt, file_arg, item_arg];
    args.extend([f.width, f.digits, names].into_iter().take(f.used));
    let bytes: u32 = args.iter().map(|a| a.slot()).sum();
    Call {
        callee: runtime_callee(p, routine),
        args,
        pad: (4 - bytes % 4) % 4,
        link: None,
        abi: None,
        nosave: false,
    }
}

/// A `text` file variable `f` as the run time's file argument: its
/// address (Reported by ../source: SR10.2 /com/siotf say_hello 0x877A
/// `pea (0xC02,A5)` for errout; /com/bind's `var f: text` parameter and
/// `listing_file^` pushed as the address they hold, `move.l f,-(SP)`).
fn file_var(p: &Program, f: &SExpr) -> Res<Arg> {
    Ok(Arg::Address {
        addr: addr_of(p, f)?,
        slot: 4,
        writable: true,
        held: crate::HeldArg::default(),
    })
}

/// `write(...)` or `writeln(...)`: `args` the file, when one is named,
/// and the items as (value, width, digits) triples ([`Builtin::Write`],
/// [`dpc_sema::write_args`]).
pub(super) fn write(p: &Program, st: &SStmt, newline: bool, args: &[SExpr]) -> Res<Vec<Stmt>> {
    best_effort(
        st.span,
        "`write`/`writeln` (calls of the run time's PAS_$WRITE and PAS_$WRITELN; no kernel \
         site) is",
    )?;
    let (file_expr, args) = dpc_sema::write_args(args);
    let the_file = |p: &Program| -> Res<Arg> {
        match file_expr {
            Some(f) => file_var(p, f),
            None => Ok(file(p, "PAS_$OUTPUT")),
        }
    };
    let mut out = Vec::new();
    for t in args.chunks(3) {
        let (v, w, d) = (&t[0], field(&t[1]), field(&t[2]));
        let long = long_item(p, v)?;
        let sign = long.as_ref().map(|a| match a {
            Arg::Temp { value, .. } => value.ty().sign,
            _ => Sign::Unsigned,
        });
        let f = format(p, v, w, d, sign)?;
        let ty = p.types.canon(v.ty);
        let arg = match long {
            Some(a) => a,
            None => item(p, v)?,
        };
        let c = call(p, "PAS_$WRITE", f, ty, the_file(p)?, arg);
        out.push(Stmt {
            kind: StmtKind::Call(c),
            span: st.span,
        });
    }
    if newline {
        out.push(Stmt {
            kind: StmtKind::Call(Call {
                callee: runtime_callee(p, "PAS_$WRITELN"),
                args: vec![the_file(p)?],
                pad: 0,
                link: None,
                abi: None,
                nosave: false,
            }),
            span: st.span,
        });
    }
    Ok(out)
}

/// `read(...)` or `readln(...)` from the standard input or a `text`
/// variable ([`dpc_sema::read_args`]; /etc/netmain help 0x18E92..0x18EB0
/// `move.w #80,-(SP); pea line; pea f; move.w #3,-(SP); jsr pas_$read; ...
/// pea f; jsr pas_$readln`) ("Read, Readln", p. 4-155; owner 2026-11-26, best effort as `write` is, bead
/// domain-pascal-54tf): a call of the run time's PAS_$READ per item, its
/// heading (../source lib/ftnlib/pasio.pas) `pas_$read(fmt; var f; var v;
/// max, digits: integer; in names)`, `max` a character array's or a
/// varying string's size; then PAS_$READLN for `readln`.  Reported:
/// SR10.2 /com/help `subq.l #2,SP; pea ch; move.l (-8,A5),-(SP); move.w
/// #$0102,-(SP); jsr PAS_$READ`, then PAS_$READLN with the file.
pub(super) fn read(p: &Program, st: &SStmt, newline: bool, args: &[SExpr]) -> Res<Vec<Stmt>> {
    best_effort(
        st.span,
        "`read`/`readln` (calls of the run time's PAS_$READ and PAS_$READLN; no kernel site) is",
    )?;
    let (file_expr, args) = dpc_sema::read_args(&p.types, args);
    let the_file = || -> Res<Arg> {
        match file_expr {
            Some(f) => file_var(p, f),
            None => Ok(file(p, "PAS_$INPUT")),
        }
    };
    let mut out = Vec::new();
    for v in args {
        if bit_field(p, v)?.is_some() {
            return Err(unsupported(v.span, "reading into a bit field of a packed record is"));
        }
        if p.types.is_integer(v.ty) && value_of(p, v)?.ty().width == Width::Byte {
            return Err(unsupported(
                v.span,
                "reading into an integer stored in a byte (the run time stores two) is",
            ));
        }
        let mut f = format(p, v, None, None, None)?;
        let ty = p.types.canon(v.ty);
        if let TypeKind::Varying { .. } = p.types.kind(ty) {
            // Its size as `max` (the run time reads at most that many).
            let n = p.types.size(ty).saturating_sub(2);
            f.width = Arg::Value {
                value: Expr::Const {
                    value: n as i64,
                    ty: Scalar::signed(Width::Word),
                },
                slot: 2,
            };
            f.used = f.used.max(1);
        }
        let item_arg = Arg::Address {
            addr: addr_of(p, v)?,
            slot: 4,
            writable: true,
            held: crate::HeldArg::default(),
        };
        let c = call(p, "PAS_$READ", f, ty, the_file()?, item_arg);
        out.push(Stmt {
            kind: StmtKind::Call(c),
            span: st.span,
        });
    }
    if newline {
        out.push(Stmt {
            kind: StmtKind::Call(Call {
                callee: runtime_callee(p, "PAS_$READLN"),
                args: vec![the_file()?],
                pad: 0,
                link: None,
                abi: None,
                nosave: false,
            }),
            span: st.span,
        });
    }
    Ok(out)
}

/// `open(f, pathname, history, status)`, `rewrite(f)` and `close(f)` on a
/// `text` file ("Open" p. 4-130, "Rewrite" p. 4-168, "Close" p. 4-41;
/// best effort, owner 2026-12-11, bead domain-pascal-6t2v): calls of
/// the run time's (headings: ../source lib/ftnlib/pasio.pas)
///
/// ```text
/// procedure pas_$open(nargs: integer; var f: univ char; size: integer32;
///     in name: univ chars_t; namelen: integer; in history: univ chars_t;
///     histlen: integer; out st: status_$t; bufsize: integer);
///     options(val_param);
/// procedure pas_$rewrite(var f: univ char; size: integer32);
///     options(val_param);
/// procedure pas_$close(var f: univ char);
/// ```
///
/// `nargs` the arguments passed after it (7: no buffer size), `size` -1
/// for a text file, the buffer size's word reserved and not written.
/// Reported by ../source (2026-12-11): SR10.2 /com/siotf
/// initialize 0xA0DC `subq.l #2,SP; pea (-8,A6); move.w #7,-(SP); pea
/// (d,PC); move.w #7,-(SP); pea (d,PC); pea (-1).w; pea (0xC02,A5);
/// move.w #7,-(SP); jsr pas_$open`, then 0xA108 `pea (-1).w; pea
/// (0xC02,A5); jsr pas_$rewrite`; /com/bind +0x0D3D2 `pea xref_file; jsr
/// pas_$close`.
pub(super) fn file_op(p: &Program, st: &SStmt, b: Builtin, args: &[SExpr]) -> Res<Vec<Stmt>> {
    best_effort(
        st.span,
        "`open`/`rewrite`/`close` (calls of the run time's PAS_$OPEN, PAS_$REWRITE and \
         PAS_$CLOSE; no kernel site) are",
    )?;
    let word = |v: i64| Arg::Value {
        value: Expr::Const {
            value: v,
            ty: Scalar::signed(Width::Word),
        },
        slot: 2,
    };
    // A text file's size is -1, a `file of T`'s the bytes of `T` (SR10.2
    // /etc/audit/audit_daemon 0x8C0A, 0x8C20 `pea (0x24).w`).
    let size = match p.types.kind(p.types.canon(args[0].ty)) {
        super::TypeKind::File { elem } => i64::from(p.types.size(*elem)),
        _ => -1,
    };
    let size = Arg::Value {
        value: Expr::Const {
            value: size,
            ty: Scalar::signed(Width::Long),
        },
        slot: 4,
    };
    let f = file_var(p, &args[0])?;
    let (routine, call_args) = match b {
        Builtin::Open => {
            // The number of arguments: 6 without an error status
            // (audit_daemon 0x8C12), 7 with it (0x9644).
            let mut a = vec![word(args.len() as i64 + 3), f, size];
            for x in &args[1..3] {
                let v = x.value.as_ref().expect("sema: a string constant");
                let len = match v {
                    ConstValue::Str(t) => t.len() as i64,
                    _ => 1,
                };
                a.push(Arg::Address {
                    addr: Addr::Const(pool_const(p, v, x.ty, x.span)?),
                    slot: 4,
                    writable: false,
                    held: crate::HeldArg::default(),
                });
                a.push(word(len));
            }
            if let Some(st) = args.get(3) {
                a.push(Arg::Address {
                    addr: addr_of(p, st)?,
                    slot: 4,
                    writable: true,
                    held: crate::HeldArg::default(),
                });
            }
            ("PAS_$OPEN", a)
        }
        Builtin::Rewrite => ("PAS_$REWRITE", vec![f, size]),
        Builtin::Close => ("PAS_$CLOSE", vec![f]),
        // audit_daemon 0x9658, 0x968A, 0x8C42; a text file's reset:
        // /etc/netmain help 0x18E82 `pea (-1).w; pea f`.
        Builtin::Reset => ("PAS_$RESET", vec![f, size]),
        Builtin::Get => ("PAS_$GET", vec![f]),
        Builtin::Put => ("PAS_$PUT", vec![f]),
        _ => unreachable!("not a file operation"),
    };
    let bytes: u32 = call_args.iter().map(|a| a.slot()).sum();
    Ok(vec![Stmt {
        kind: StmtKind::Call(Call {
            callee: runtime_callee(p, routine),
            args: call_args,
            pad: (4 - bytes % 4) % 4,
            link: None,
            abi: None,
            nosave: false,
        }),
        span: st.span,
    }])
}

/// `eof(f)` of a `file of T` ("Eof", p. 4-73): `pas_$eof(f)`, a boolean in
/// D0.b (SR10.2 /etc/audit/audit_daemon 0x9668 `pea (-296,A6); jsr
/// pas_$eof; addq.w #4,SP; tst.b D0`; bead domain-pascal-ra1ie), and
/// `eoln(f)` ("Eoln", p. 4-75): `pas_$eoln(f)`, its heading alike (../source
/// lib/ftnlib/pasio.pas).  No `f`: the standard input (no site; bead
/// domain-pascal-6ta6j).
pub(super) fn eof(p: &Program, e: &SExpr, routine: &str, f: Option<&SExpr>) -> Res<Expr> {
    best_effort(e.span, "`eof`/`eoln` (calls of the run time's PAS_$EOF and PAS_$EOLN; no kernel site) is")?;
    Ok(Expr::Call {
        call: Call {
            callee: runtime_callee(p, routine),
            args: vec![match f {
                Some(f) => file_var(p, f)?,
                None => file(p, "PAS_$INPUT"),
            }],
            pad: 0,
            link: None,
            abi: None,
            nosave: false,
        },
        ty: scalar_of(p, e)?,
        reg: ResultClass::Data,
    })
}
