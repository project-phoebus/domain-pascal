//! Lowering of the checked program (`dpc_sema::Program`) to the IR.
//!
//! Only the constructs whose code the image has shown are lowered; the
//! rest are reported as "not supported yet" at their source position
//! (never wrong code).  Each accepted construct names the image evidence
//! for the selector pattern that executes it (crate `dpc-m68k`, `isel`).

use dpc_sema::conv::{Passing, ResultReg};
use dpc_sema::dates;
use dpc_sema::{
    Builtin, Call as SCall, Callee as SCallee, Expr as SExpr, ExprKind, InitDatum, Program,
    Routine, RoutineId, StaticAddr, StaticBase, Stmt as SStmt, StmtKind as SStmtKind, Storage,
    VarId,
};
use dpc_syntax::ast::{BinOp, ForDir, ParamMode, UnOp};
use dpc_syntax::{Diagnostic, Span};

use dpc_sema::types::{BitPos, TypeId, TypeKind, TypeTable};

use dpc_sema::consts::ConstValue;

use crate::{
    Access, Addr, Aggregate, Arg, ArgAbi, BinOp as IrBinOp, BitField, Call, CallAbi, Callee, CaseArm,
    Cond, DataArea, DataBaseOptions, DataInit, Expr, ForLoop, Function, InitAddr, InitValue,
    LinkArg, Module, Nesting, ParamCopy, PoolConst, Rel, ResultClass, ResultSpec, Scalar, SetOp,
    Sign, StaticLink, Stmt, StmtKind, UnOp as IrUnOp, ValueParam, Width,
};

type Res<T> = Result<T, Diagnostic>;

pub mod fpregs;
mod keep;
mod nested;
mod pic;
mod real;
mod write;

fn unsupported(span: Span, what: impl std::fmt::Display) -> Diagnostic {
    Diagnostic::error(span, format!("{what} not supported yet"))
}

/// The refusal `unsupported(span, what)` of a shape the lowering has a
/// correct path for, refused only because the image's exact form is not
/// settled: an error under `dpc --strict`, else a best-effort warning and
/// `Ok` ([`dpc_syntax::diag::best_effort`]; bead domain-pascal-5kgg).
fn best_effort(span: Span, what: impl std::fmt::Display) -> Res<()> {
    dpc_syntax::diag::best_effort(unsupported(span, what))
}

/// The best-effort narrowing of an integer value `v` of the expression `e`
/// to the narrower `ty` where [`assign_convert`] has no catalogued form:
/// the low bytes of the value computed at its own width (the selector's
/// narrowing [`Expr::Convert`], not in place: a register's low part, or
/// the whole object read at its size), after the warning `what`; `None`
/// when `e` is not an integer narrowed (bead domain-pascal-5kgg).
fn narrow_best_effort(
    p: &Program,
    e: &SExpr,
    v: Expr,
    ty: Scalar,
    span: Span,
    what: impl std::fmt::Display,
) -> Option<Res<Expr>> {
    if !p.types.is_integer(e.ty) || v.ty().pointer || v.ty().bytes() <= ty.bytes() {
        return None;
    }
    Some(best_effort(span, what).map(|()| Expr::Convert {
        value: Box::new(v),
        ty,
        in_place: false,
    }))
}

/// Lower `program` to IR with the default data-base policy
/// ([`DataBaseOptions`]).
pub fn lower(program: &Program) -> Result<Module, Vec<Diagnostic>> {
    lower_with(program, &DataBaseOptions::default())
}

/// Lower `program` to IR.  Every construct that cannot be lowered yet is
/// reported; the module is returned only when there is none.  `db` says
/// which routines load the data base (codegen-patterns 4).
pub fn lower_with(program: &Program, db: &DataBaseOptions) -> Result<Module, Vec<Diagnostic>> {
    crate::set_pointer_type(ptr_scalar(program));
    crate::set_wide_reals(program.double_values);
    BIG_ENDIAN.with(|c| c.set(program.big_endian));
    let mut errors = Vec::new();
    EXTERN_CELLS.with(|c| c.borrow_mut().clear());
    PIC_REGION.with(|r| *r.borrow_mut() = program.pic.then(|| pic::region(program)));
    let (mut data, overlays) = match data_area(program) {
        Ok(d) => d,
        Err(d) => {
            errors.extend(d);
            (Vec::new(), Vec::new())
        }
    };
    UNIT_DATA.with(|d| *d.borrow_mut() = data.iter().map(|a| a.section.clone()).collect());
    let mut functions = Vec::new();
    // Kept across the families: the program body, lowered last, takes the
    // labels its routines' non-local `goto`s reach.
    NLG_TARGETS.with(|t| t.borrow_mut().clear());
    BODY_GOTOS.with(|t| t.borrow_mut().clear());
    for &id in &program.top_routines {
        let r = program.routine(id);
        if r.external || r.body.is_none() {
            continue;
        }
        lower_family(program, id, &mut functions, &mut errors);
    }
    let extern_cells = EXTERN_CELLS.with(|c| c.take());
    let abnormal: std::collections::HashSet<String> = program
        .routines
        .iter()
        .filter(|r| r.options.abnormal)
        .map(|r| r.symbol.clone())
        .collect();
    let regions = PIC_REGION.with(|r| r.take());
    // Position-independent: the cells of `abnormal` routines, by data
    // section and offset, so a call through one is seen as a call of the
    // routine (below; `pfm_$cleanup`, Reported by ../source: SR10.2
    // /lib/kslib mbx_open's mbx_openu_package 0xDB9A).
    let abnormal_cells: std::collections::HashSet<(String, i32)> = regions
        .iter()
        .flat_map(|r| r.sections.iter())
        .flat_map(|(sec, g)| {
            g.cells
                .iter()
                .filter(|(sym, _)| abnormal.contains(*sym))
                .map(move |(_, &o)| (sec.clone(), o))
        })
        .collect();
    // Every cell by its data section and symbol.
    let cells: std::collections::HashMap<(String, String), i32> = regions
        .iter()
        .flat_map(|r| r.sections.iter())
        .flat_map(|(sec, g)| g.cells.iter().map(move |(sym, &o)| ((sec.clone(), sym.clone()), o)))
        .collect();
    let pic_regions: Vec<(String, Vec<crate::RegionItem>)> = regions
        .map(|r| r.sections.into_iter().map(|(s, r)| (s, r.items)).collect())
        .unwrap_or_default();
    if !extern_cells.is_empty() && !data.iter().any(|a| a.section == program.data_section) {
        data.push(DataArea {
            section: program.data_section.clone(),
            size: 0,
            globals: Vec::new(),
            init: Vec::new(),
        });
    }
    for (section, items) in &pic_regions {
        if !items.is_empty() && !data.iter().any(|a| a.section == *section) {
            data.push(DataArea {
                section: section.clone(),
                size: 0,
                globals: Vec::new(),
                init: Vec::new(),
            });
        }
    }
    set_body_statics(program, &mut functions);
    for f in &mut functions {
        // Nothing is in a register at a label a nested routine jumps to
        // (`pas_$nlg2` restores none; bead domain-pascal-cxtrp): what may be
        // read from it on before it is set again is kept in memory, a
        // function's result in its frame slot as across a call of an
        // `abnormal` routine (below), and a program's variables.  One set
        // first is held as usual (/usr/apollo/bin/emt's program: D2 from
        // 0xBE56 `clr.b D2` to 0xC236 `tst.b D2`, its label before them).
        if f.nonlocal_labels.is_empty() {
            continue;
        }
        let labels = f.nonlocal_labels.clone();
        let at = |s: &Stmt| matches!(s.kind, StmtKind::Label(l) if labels.contains(&l));
        if let (Some(slot), Some(res)) = (f.result_slot, f.result) {
            if matches!(res.class, ResultClass::Data | ResultClass::Address) {
                let pick = |a: &Addr| match a {
                    Addr::Frame(o) => Some(*o),
                    _ => None,
                };
                let whole = (slot, res.ty.width.bytes());
                let mut body = f.body.clone();
                results_to_slot(&mut body, slot);
                if !read_after_return(&body, &pick, &[whole], &at, Some(whole)).is_empty() {
                    f.body = body;
                    f.result_in_frame = true;
                }
            }
        }
        if !f.body_statics.is_empty() {
            let pick = |a: &Addr| match a {
                Addr::Static(o) => Some(*o),
                _ => None,
            };
            let own = |b: &crate::BodyStatic| match b.home {
                crate::Home::Static(o) => Some((o, b.ty.bytes())),
                _ => None,
            };
            let objs: Vec<(i32, u32)> = f.body_statics.iter().filter_map(own).collect();
            let read = read_after_return(&f.body, &pick, &objs, &at, None);
            f.body_statics.retain(|b| own(b).is_none_or(|o| !read.contains(&o)));
        }
    }
    for f in &mut functions {
        let calls = crate::constprop::calls_any(&f.body, &abnormal)
            || calls_through_cells(&f.body, &f.data_section, &abnormal_cells);
        f.calls_abnormal |= calls;
        if calls {
            // A data result assigned before and after the call: kept in
            // its frame slot, each assignment a store there (Reported by
            // ../source: SR10.2 /lib/swtlib rgyc_cache_$lookup_name 0x1D8CA
            // `st (-78,A6)`, read at 0x1D8F6 `move.b (-78,A6),D0`; the
            // kernel's XNS_ERROR_$SEND keeps a local so, above).
            if let (Some(slot), Some(res)) = (f.result_slot, f.result) {
                // A pointer result the same, read into A0 (Verified at
                // /lib/streams open_extended 0x3A22A `clr.l (-112,A6)`,
                // 0x3A482 `movea.l (-112,A6),A0`, and create_normal
                // 0x3BC9C; bead domain-pascal-255s9).
                if matches!(res.class, ResultClass::Data | ResultClass::Address) {
                    let mut body = f.body.clone();
                    results_to_slot(&mut body, slot);
                    let keep = live_across_abnormal(&body, &f.data_section, &abnormal, &abnormal_cells, &frame_slot, Some((slot, res.ty.width.bytes())));
                    let n = res.ty.width.bytes() as i32;
                    // Not where the check does not follow a label's jumps
                    // (`None`).
                    if keep.as_ref().is_some_and(|k| k.iter().any(|&(o, m)| o < slot + n && slot < o + m as i32)) {
                        f.body = body;
                        f.result_in_frame = true;
                    }
                }
            }
            let keep = live_across_abnormal(&f.body, &f.data_section, &abnormal, &abnormal_cells, &frame_slot, None);
            // A `with`'s address live there is an ordinary longword of the
            // frame, stored at the statement's start into the slot it has
            // and loaded for each run of uses (Verified: SR10.2
            // /lib/streams dfile1_$seek 0x1D6D0 `move.l (A0),(-116,A6)`,
            // 0x1D6F6 `movea.l (-116,A6),A0; pea (26,A0)`; bead
            // domain-pascal-5jq9h).
            // Not on aarch64, whose handlers restore the registers and whose
            // pointers of 8 bytes the 4-byte slot would not hold.
            for (t, slot) in std::mem::take(&mut f.with_slot_of) {
                if !program.fp_args && keep.as_ref().is_some_and(|k| k.iter().any(|&(o, _)| o == t)) {
                    crate::frame_offsets_mut(&mut f.body, &mut |o| {
                        if *o == t {
                            *o = slot;
                        }
                    });
                    f.with_temps.retain(|&x| x != t);
                }
            }
            // A program's own variables likewise.
            if !f.body_statics.is_empty() {
                let own = |a: &Addr| match a {
                    Addr::Static(o) => Some(*o),
                    _ => None,
                };
                let keep = live_across_abnormal(&f.body, &f.data_section, &abnormal, &abnormal_cells, &own, None);
                f.body_statics.retain(|b| {
                    let crate::Home::Static(o) = b.home else { return true };
                    let size = b.ty.bytes() as i32;
                    !keep.as_ref().is_none_or(|k| k.iter().any(|&(s, n)| s < o + size && o < s + n as i32))
                });
            }
            let calls_at: Vec<usize> = (0..f.body.len())
                .filter(|&k| {
                    let one = std::slice::from_ref(&f.body[k]);
                    crate::constprop::calls_any(one, &abnormal)
                        || calls_through_cells(one, &f.data_section, &abnormal_cells)
                })
                .collect();
            f.scalar_locals.retain(|l| {
                if overwritten_after(&f.body, &calls_at, &abnormal, &f.data_section, &abnormal_cells, l.offset, l.ty.width.bytes()) {
                    return true;
                }
                let size = l.ty.width.bytes() as i32;
                !keep.as_ref().is_none_or(|k| {
                    k.iter().any(|&(o, n)| o < l.offset + size && l.offset < o + n as i32)
                })
            });
        }
    }
    if errors.is_empty() {
        if let Err(d) = set_body_links(program, &mut functions) {
            errors.extend(d);
        }
    }
    if errors.is_empty() {
        if let Err(d) = set_static_links(&mut functions, &nested_passed(program)) {
            errors.extend(d);
        }
        // The calls of nested routines of another code section, through
        // their cells, now that their links are decided.
        for f in &mut functions {
            let (code, data) = (f.code_section.clone(), f.data_section.clone());
            set_call_sections(program, &code, &data, &mut f.body, Some(&cells));
        }
        // aarch64 keeps the chain of link slots.
        if errors.is_empty() && !program.fp_args {
            let main = program.main.map(|m| program.routine(m).symbol.as_str());
            outer_frames(&mut functions, main);
            for f in &mut functions {
                link_from_frame(f);
            }
        }
    }
    if errors.is_empty() {
        let main = program.main.map(|m| program.routine(m).symbol.as_str());
        let runtime: std::collections::HashSet<Span> =
            program.pic_runtime_calls.iter().map(|(span, _)| *span).collect();
        // Position-independent: each cell of a routine, with the data
        // section whose region holds it (`lower/pic.rs`).
        let celled: std::collections::HashSet<(String, String)> = pic_regions
            .iter()
            .flat_map(|(sec, items)| {
                items.iter().filter_map(move |it| match it {
                    crate::RegionItem::Cell(sym) => Some((sec.clone(), sym.clone())),
                    _ => None,
                })
            })
            .collect();
        add_empty_blocks(&functions, &mut data, db);
        let passed = passed_routines(program, &data);
        if let Err(d) = set_loads_data_base(&mut functions, &data, db, main, &runtime, &celled, &passed) {
            errors.extend(d);
        }
    }
    if errors.is_empty() {
        let outside_internal_calls = outside_internal_calls(program, &functions);
        // ref 5.5.8, p. 5-19 ([`Module::nosave_callees`]).
        let nosave_callees = program
            .routines
            .iter()
            .filter(|r| r.options.nosave && r.body.is_none())
            .map(|r| r.symbol.clone())
            .collect();
        for f in &mut functions {
            let locals = std::mem::take(&mut f.double_locals);
            // The handler of an `abnormal` routine finds the variables in
            // memory, and no floating point register as it was.
            if !f.calls_abnormal && f.nonlocal_labels.is_empty() && f.big_bytes == 0 {
                f.fp_held = fpregs::hold(&mut f.body, &locals);
            }
        }
        Ok(Module {
            name: program.name.clone(),
            functions,
            data,
            overlays,
            outside_internal_calls,
            nosave_callees,
            abnormal_callees: {
                let mut v: Vec<String> = abnormal.into_iter().collect();
                v.sort();
                v
            },
            abnormal_cells: {
                let mut v: Vec<(String, i32)> = abnormal_cells.into_iter().collect();
                v.sort();
                v
            },
            extern_cells,
            extern_cells_section: program.data_section.clone(),
            pic_regions,
        })
    } else {
        Err(errors)
    }
}

/// Lower every routine family of `program` that lowers, ignoring the
/// others: the functions, and the diagnostics of the families that did
/// not lower.  For surveys of the IR only (`dpc --dump-locals`,
/// codegen-patterns 12.5): static links and the data-base choice are not
/// decided, so the functions are not fit for code generation.
pub fn lower_each(program: &Program) -> (Vec<Function>, Vec<Diagnostic>) {
    crate::set_pointer_type(ptr_scalar(program));
    crate::set_wide_reals(program.double_values);
    BIG_ENDIAN.with(|c| c.set(program.big_endian));
    let mut functions = Vec::new();
    let mut errors = Vec::new();
    NLG_TARGETS.with(|t| t.borrow_mut().clear());
    BODY_GOTOS.with(|t| t.borrow_mut().clear());
    for &id in &program.top_routines {
        let r = program.routine(id);
        if r.external || r.body.is_none() {
            continue;
        }
        lower_family(program, id, &mut functions, &mut errors);
    }
    (functions, errors)
}

/// The unit's static data areas (codegen-patterns 4): every variable with
/// [`Storage::Static`] storage, unit-level or a routine's `static` one,
/// lives in a data section of the unit at the offset `dpc-sema` gave it.
/// One area per data section, in order of first allocation
/// (`Program::data_sections`): the module heading's (ref 7.1.1, p. 7-2;
/// `.data` by default, ref 5.7.1 p. 5-24) and the ones routines name in
/// `[section(c,d)]` (ref 5.7.1: such a routine's static data goes to
/// `d`).  The image has one block per data section for such a module
/// (PROC2: 0xE7BE84 in .DATA, 0xE35030 in OS_INIT_DATA, 0xE86050 in
/// PROC2_CREATE_DAT; codegen-patterns 11).
///
/// The second list: the overlay sections, `var (name)` with a name no
/// routine and no module heading of the unit gives as its data section
/// (ref 3.14, p. 3-52: "just like a named common block in FORTRAN",
/// shared by name between units, ref 7.2.4 p. 7-7), allocated by
/// `dpc-sema` like a data section (3.14: "allocates variables ...
/// sequentially within the specified section"; a later `var (name)` part
/// of the same name continues it).  Their variables are addressed as
/// another unit's object ([`var_addr`]; codegen-patterns 11, "Overlay
/// sections").
///
/// An overlay section's `define`d variables are its area's `globals`
/// (ref 3.14: a `define` of an `extern` variable of a `var (name)` part
/// allocates it in the section); the target defines the section then
/// (an object file cannot define a symbol inside a common block).
///
/// Rejected: the initial values [`init_value`] cannot encode; in an
/// overlay section, a name that is no assembler symbol, or that the
/// unit also uses as a symbol (a routine's, an `extern` or `define`d
/// variable's), or two spellings of one name (also of one of the unit's
/// data sections).
fn data_area(p: &Program) -> Result<(Vec<DataArea>, Vec<DataArea>), Vec<Diagnostic>> {
    let mut errors = Vec::new();
    let mut used: Vec<&str> = Vec::new();
    let mut globals: Vec<(&str, String, u32)> = Vec::new();
    let mut inits: Vec<(&str, DataInit)> = Vec::new();
    // A `define`d variable at the start of an overlay section of its own
    // name is the section itself, whose symbol the target defines: no
    // clash and no label of its own.  Reported by domain-c: DOMAIN C
    // 6.9's `var (instruction_assembly) instruction_assembly: ...`,
    // `define`d with its data in asm.pas (its gap 32, bead
    // domain-pascal-28zy).
    let is_section = |symbol: &str, section: &str, offset: u32| {
        offset == 0
            && is_overlay(p, section)
            && symbol.eq_ignore_ascii_case(&crate::overlay_symbol(section))
    };
    // The symbols the unit defines or references, for the overlay names.
    let symbols: Vec<&str> = p
        .routines
        .iter()
        .map(|r| r.symbol.as_str())
        .chain(p.vars.iter().filter_map(|v| match &v.storage {
            Storage::Extern { symbol } => Some(symbol.as_str()),
            Storage::Static {
                symbol,
                global: true,
                section,
                offset,
            } if !is_section(symbol, section, *offset) => Some(symbol.as_str()),
            _ => None,
        }))
        .collect();
    for v in &p.vars {
        let Storage::Static {
            symbol,
            global,
            section,
            offset,
        } = &v.storage
        else {
            continue;
        };
        if is_overlay(p, section) {
            // A `define`d variable here (ref 3.14 p. 3-52: a `define` of
            // an `extern` variable of a `var (name)` part "will be stored
            // in section_name") is one of the area's `globals`: the
            // target defines the section with its symbol at its offset
            // (codegen-patterns 11, "Overlay sections"; bead
            // domain-pascal-m15q).
            if let Err(d) = check_overlay(p, section, &symbols, v.span) {
                errors.push(d);
            }
        } else if let Err(d) = check_section_name(section, v.span) {
            errors.push(d);
        }
        if let Some(stores) = &v.init {
            let first = inits.len();
            for st in stores {
                let value = match (&st.value, st.bits) {
                    (InitDatum::Const(c), Some(b)) => init_bits(b, c),
                    (InitDatum::Const(c), None) => init_value(&p.types, st.ty, c),
                    (InitDatum::Addr(a), None) => init_addr(p, st.ty, a),
                    (InitDatum::Addr(_), Some(_)) => {
                        Err("an address in a packed record's bit field is".into())
                    }
                };
                match value {
                    Ok(value) => inits.push((
                        section.as_str(),
                        DataInit {
                            offset: offset + st.offset,
                            value,
                        },
                    )),
                    Err(what) => errors.push(unsupported(v.span, what)),
                }
            }
            let mine: Vec<&DataInit> = inits[first..].iter().map(|(_, d)| d).collect();
            if address_partly_overwritten(&mine) {
                // A later initial value (a variant's field, ref 3.10.4
                // p. 3-22) over part of an address: its bytes would be
                // the address's link-time value.
                errors.push(unsupported(
                    v.span,
                    "an initial value over part of an address initial value is",
                ));
            }
        }
        if !used.contains(&section.as_str()) {
            used.push(section);
        }
        if *global {
            if !is_section(symbol, section, *offset) {
                globals.push((section, symbol.clone(), *offset));
            }
        }
    }
    if !errors.is_empty() {
        errors.dedup();
        return Err(errors);
    }
    let area = |n: &String, size: u32| {
        let mut g: Vec<(String, u32)> = globals
            .iter()
            .filter(|(s, _, _)| s == n)
            .map(|(_, sym, o)| (sym.clone(), *o))
            .collect();
        g.sort_by_key(|&(_, o)| o);
        DataArea {
            section: n.clone(),
            size,
            globals: g,
            init: inits
                .iter()
                .filter(|(s, _)| s == n)
                .map(|(_, i)| i.clone())
                .collect(),
        }
    };
    let (mut blocks, mut overlays) = (Vec::new(), Vec::new());
    for (n, size) in p
        .data_sections
        .iter()
        .filter(|(n, _)| used.contains(&n.as_str()))
    {
        if is_overlay(p, n) {
            overlays.push(area(n, *size));
        } else {
            blocks.push(area(n, *size));
        }
    }
    Ok((blocks, overlays))
}

/// Whether Pascal data section `name` is an overlay section of unit `p`
/// (ref 3.14, p. 3-52): none of its data sections, which are the module
/// heading's (ref 7.1.1) and those its routines name (`[section(c,d)]`,
/// ref 5.7.1).  A `var (name)` part naming one of those adds to the
/// unit's block there (dpc's reading; srcsurvey's hoisted statics rely
/// on it).
fn is_overlay(p: &Program, name: &str) -> bool {
    name != p.data_section && !p.routines.iter().any(|r| r.data_section == name)
}

/// The checks of an overlay section's name and size ([`data_area`]).
fn check_overlay(p: &Program, section: &str, symbols: &[&str], span: Span) -> Res<()> {
    let sym = crate::overlay_symbol(section);
    let mut chars = section.chars();
    if !chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, '_' | '$'))
        || !chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '$'))
    {
        return Err(unsupported(
            span,
            format!(
                "overlay section name `{section}` (only a letter, `_` or `$`, then letters, \
                 digits, `_` and `$`, are supported) is"
            ),
        ));
    }
    if let Some(other) = p
        .data_sections
        .iter()
        .find(|(n, _)| n != section && is_overlay(p, n) && crate::overlay_symbol(n) == sym)
    {
        return Err(unsupported(
            span,
            format!(
                "overlay sections `{section}` and `{}`, one symbol `{sym}`, are",
                other.0
            ),
        ));
    }
    // One of the unit's data sections spelt another way (`var
    // ('WIRED_DATA')` in `module m, , wired_data;`): the unit's block
    // there or an overlay section of its own is not known (question 44).
    if let Some(own) = std::iter::once(p.data_section.as_str())
        .chain(p.routines.iter().map(|r| r.data_section.as_str()))
        .find(|n| *n != section && crate::overlay_symbol(n) == sym)
    {
        return Err(unsupported(
            span,
            format!(
                "overlay section `{section}`, the unit's data section `{own}` spelt another \
                 way (docs/reference-clarifications.md, question 44), is"
            ),
        ));
    }
    if symbols.iter().any(|s| s.eq_ignore_ascii_case(&sym)) {
        return Err(unsupported(
            span,
            format!(
                "an overlay section named like a routine or variable symbol of the unit \
                 (`{sym}`) is"
            ),
        ));
    }
    // A section of more than 0x8000 bytes is allocated like any other;
    // how its variables are reached from a base register is the target's
    // (codegen-patterns 5.2, "Overlay sections of more than 0x8000 bytes";
    // [`addr_of`] refuses the one shape whose base the image leaves open).
    Ok(())
}

/// Whether a value of `inits` (one variable's, in order) overwrites
/// part, not all, of an earlier address (a pointer's size, [`init_addr`]).
fn address_partly_overwritten(inits: &[&DataInit]) -> bool {
    let n = link_bytes();
    let size = |d: &DataInit| d.value.size(n);
    inits.iter().enumerate().any(|(i, a)| {
        matches!(a.value, InitValue::Address(_))
            && inits[i + 1..].iter().any(|b| {
                let (lo, hi) = (b.offset, b.offset + size(b));
                let overlaps = lo < a.offset + n && hi > a.offset;
                overlaps && !(lo <= a.offset && hi >= a.offset + n)
            })
    })
}

/// The initial value `addr(...)` of an object of type `ty`, a pointer
/// (one store of `dpc_sema::InitStore`): a symbol or the unit's data area
/// plus an offset, emitted as a relocated long.  Image: compiled modules'
/// data areas hold their routines' entry addresses as plain longs (FLP_ D
/// 0xE7AEF4: FLP_$SHUTDOWN 0xE3E228 at +0x04, FLP_$DINIT, FLP_$REVALIDATE,
/// FLP_$DO_IO at +0x08..+0x10; WIN_ D 0xE2B89C: WIN_$SPIN_DOWN 0xE19BC0 at
/// +0x10).  Whether those came from Pascal initialisers is not known.
fn init_addr(p: &Program, ty: TypeId, a: &StaticAddr) -> Result<InitValue, String> {
    if p.types.size(ty) != p.pointer_size {
        return Err(format!(
            "an address as the initial value of a {} is",
            p.types.display(ty)
        ));
    }
    let offset = i32::try_from(a.offset).map_err(|_| "an address offset this large is")?;
    Ok(InitValue::Address(match a.base {
        StaticBase::Routine(r) => InitAddr::Symbol {
            name: p.routine(r).symbol.clone(),
            offset,
        },
        StaticBase::Var(v) => match &p.var(v).storage {
            Storage::Extern { symbol } => InitAddr::Symbol {
                name: symbol.clone(),
                offset,
            },
            // A variable of an overlay section: an offset into the
            // section's symbol ([`var_addr`]).
            Storage::Static {
                section, offset: o, ..
            } if is_overlay(p, section) => InitAddr::Symbol {
                name: crate::overlay_symbol(section),
                offset: *o as i32 + offset,
            },
            Storage::Static {
                section, offset: o, ..
            } => InitAddr::Static {
                section: section.clone(),
                offset: *o as i32 + offset,
            },
            Storage::Frame { .. }
            | Storage::Param { .. }
            | Storage::HiddenResult { .. }
            | Storage::OutOfFrame { .. } => {
                return Err("an address of a routine's variable as an initial value is".into())
            }
        },
    }))
}

/// The initial value `value` of an object of type `ty` (one store of
/// `dpc_sema::InitStore`), or what is not supported.
///
/// - Integers, subranges and enumerations (ref 3.2.2 p. 3-4; 3.7.1 p.
///   3-13: an enumeration is one word) take their type's size; a boolean
///   is 0xFF or 0 (ref 3.5.3 p. 3-11); a `char` one byte (3.6.2); `nil`
///   a zero pointer (ref 3.13.4 p. 3-51; the image's nil is 0, codegen-
///   patterns 7.1 `tst.l` against `nil`).
/// - A set is its bit string, member k in byte `size-1 - k/8`, bit `k mod
///   8` (ref 3.9.2 p. 3-15, 3.9.3 Figure 3-6 p. 3-16).
/// - A string (or one character) given to an array of `char` fills its
///   first elements only (ref 3.11.1.1 p. 3-38: "assign elements 1
///   through 21 of array s1"; the rest is not initialised, i.e. stays
///   zero here, not blank-padded as an assignment would be, ref p. 4-204).
///
/// Not supported yet: reals (no real constants, CLAUDE.md 1), a string
/// given to a `varying` string (its length word and the trailing null of
/// ref p. 4-205 are not catalogued for initialisers).
fn init_value(types: &TypeTable, ty: TypeId, value: &ConstValue) -> Result<InitValue, String> {
    let size = types.size(ty);
    let int = |v: i64| -> Result<InitValue, String> {
        if matches!(size, 1 | 2 | 4) || (size == 8 && (types.is_pointer(ty) || types.is_integer(ty))) {
            Ok(InitValue::Int { size, value: v })
        } else {
            Err(format!("an initial value of a {size}-byte scalar is"))
        }
    };
    match (types.kind(ty), value) {
        // A real's initial value: its IEEE bytes, big-endian, single or
        // double (the image's singles: domain-c's ra_utils `move.l
        // #0x3F800000` for 1.0, reported; bead domain-pascal-338r, gap 7).
        (TypeKind::Real { size: 4 }, v) if v.number().is_some() => Ok(InitValue::Bytes(
            if big_endian() {
                (v.number().unwrap() as f32).to_bits().to_be_bytes().to_vec()
            } else {
                (v.number().unwrap() as f32).to_bits().to_le_bytes().to_vec()
            },
        )),
        (TypeKind::Real { .. }, v) if v.number().is_some() => Ok(InitValue::Bytes(
            if big_endian() {
                v.number().unwrap().to_bits().to_be_bytes().to_vec()
            } else {
                v.number().unwrap().to_bits().to_le_bytes().to_vec()
            },
        )),
        (TypeKind::Real { .. }, _) => Err("this initial value of a real variable is".into()),
        (_, ConstValue::Real(_)) => Err(format!("a real initial value of a {} is", types.display(ty))),
        // A varying string: its value as an assignment gives it
        // ([`varying_image`]: the length word, the text, a trailing null
        // when the body has room), the rest of the body unset (the DOMAIN
        // C compiler's data, reported by domain-c: ass.pas's
        // `program_name := 'ass_$'` at cc.m68k 0x14AFA4 is `00 05 61 73 73
        // 5f 24 00` and nothing more; bead domain-pascal-338r, gap 43; no
        // kernel site).
        (TypeKind::Varying { max, .. }, ConstValue::Str(chars)) if chars.len() <= *max as usize => {
            Ok(InitValue::Bytes(varying_image(chars, *max)))
        }
        (TypeKind::Varying { .. }, _) => {
            Err("this initial value of a varying string is".into())
        }
        (TypeKind::Set { .. }, ConstValue::Set(members)) => {
            let mut bytes = vec![0u8; size as usize];
            for &k in members {
                let (b, bit) = types.set_bit_location(ty, k as u32);
                bytes[b as usize] |= 1 << bit;
            }
            // A register-sized set is an integer whose bit k is member k
            // ([`Expr::SetMember`]), so on a little-endian target its bytes
            // are reversed; a larger one keeps the language's byte image
            // (ref 3.9.3 Figure 3-6; docs/aarch64.md).
            if size <= 4 && !big_endian() {
                bytes.reverse();
            }
            Ok(InitValue::Bytes(bytes))
        }
        // A string shorter than its array of char: blank-padded to the
        // array's size, as an assignment is (p. 4-204) and as the DOMAIN C
        // compiler's data has it (reported by domain-c: cargs' opt_names,
        // prfpkg's phase names; bead domain-pascal-338r, gap 44); the
        // reference's "elements 1 through 21" (3.11.1.1, p. 3-39) does not
        // say what the rest holds, and the kernel shows no case.
        (TypeKind::Array { .. }, ConstValue::Str(chars)) if chars.len() <= size as usize => {
            let mut bytes = chars.clone();
            if types.char_array_len(ty).is_some() {
                bytes.resize(size as usize, b' ');
            }
            Ok(InitValue::Bytes(bytes))
        }
        (TypeKind::Array { .. }, ConstValue::Char(c)) => {
            let mut bytes = vec![*c];
            if types.char_array_len(ty).is_some() {
                bytes.resize(size as usize, b' ');
            }
            Ok(InitValue::Bytes(bytes))
        }
        (TypeKind::Array { .. } | TypeKind::Record(_) | TypeKind::Set { .. }, _) => {
            Err(format!("this initial value of a {} is", types.display(ty)))
        }
        (_, ConstValue::Bool(b)) => int(if *b { 0xFF } else { 0 }),
        (_, ConstValue::Nil) => int(0),
        (_, ConstValue::Int(_) | ConstValue::Char(_) | ConstValue::Enum { .. }) => {
            int(value.ordinal().unwrap_or(0))
        }
        (_, ConstValue::Str(_) | ConstValue::Set(_)) => {
            Err(format!("this initial value of a {} is", types.display(ty)))
        }
    }
}

/// The initial value of a packed record's bit field (one store of
/// `dpc_sema::InitStore` with `bits`, ref 3.10.7): the ordinal's low
/// `width` bits, two's complement for a negative one (sema, `init_bits`).
fn init_bits(b: BitPos, value: &ConstValue) -> Result<InitValue, String> {
    let Some(v) = value.ordinal() else {
        return Err("this initial value of a packed record's bit field is".into());
    };
    if b.width > 32 {
        return Err("an initial value of a packed bit field wider than 32 bits is".into());
    }
    Ok(InitValue::Bits {
        bit: b.bit,
        width: b.width,
        value: (v as u64) & ((1u64 << b.width) - 1),
    })
}

/// A section name the output can carry: letters, digits, `_`, `$` and
/// `.` (every section name of the SAU2 map is such: WIRED_PROC, .TEXT,
/// PROCEDURE$, PROC2_CREATE_PRO).  A quoted name may hold anything (ref
/// 3.14, p. 3-52: `"this is a section name"`); how such a name reached
/// the object is not known.
fn check_section_name(name: &str, span: Span) -> Res<()> {
    if !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '.'))
    {
        Ok(())
    } else {
        Err(unsupported(
            span,
            format!(
                "section name `{name}` (only letters, digits, `_`, `$` and `.` are \
                 supported) is"
            ),
        ))
    }
}

/// Lower top-level routine `id` and the routines nested in it (ref 2.4,
/// pp. 2-19..2-21), into `out`
/// in emission order: each nested routine before its enclosing routine,
/// in source order (codegen-patterns 6, "Order": `tools/nestsurvey.py
/// summary`, 83 of 83 nested routines lie before their parent; the 19
/// calls between nested routines of one parent all go to an earlier
/// one, as declaration order requires: PMAP_$FLUSH's 0xE1359C, then
/// 0xE1360C, which calls it).
///
/// Deeper nesting (ref 2.4 allows any depth): a routine reaches the
/// frame of a routine two or more levels out through a chain of static
/// links, each nested routine with nested routines that reach past it
/// storing its own static link in its frame's link slot `(-4,A6)` at
/// entry (DIR's level-1 0xE4F3BA `move.l A1,(-4,A6)` at 0xE4F3C2, read by
/// its children as `movea.l (A6),A0; movea.l (-4,A0),A2`, 0xE4EF8C; the
/// level-3 0xE4F034 `movea.l (A6),A0; movea.l (A0),A0; movea.l
/// (-4,A0),A2`; codegen-patterns 6, "Deeper nesting").  Best effort (not
/// byte-identical): where the image keeps a second link in the deeper
/// routine's own frame (0xE4DFFE `move.l (A6),(-0x1a4,A6); movea.l
/// (-0x1a4,A6),A0; move.l (A0),(-4,A6)`, a display) `dpc` walks the chain
/// at each reference ([`outer`]).  A nested routine declared `forward` is
/// emitted at its body, best effort: the kernel does not show whether at
/// its heading or at its body.
fn lower_family(p: &Program, id: RoutineId, out: &mut Vec<Function>, errors: &mut Vec<Diagnostic>) {
    NEEDS_LINK.with(|n| n.borrow_mut().clear());
    lower_tree(p, id, out, errors);
}

/// Lower routine `id` after the routines nested in it (recursively),
/// into `out`.  Returns the frame objects of the routines enclosing `id`
/// that `id` and the routines nested in it reach: (levels out from `id`,
/// frame offset, bytes), 1 for `id`'s parent.
fn lower_tree(
    p: &Program,
    id: RoutineId,
    out: &mut Vec<Function>,
    errors: &mut Vec<Diagnostic>,
) -> Vec<(u32, i32, u32)> {
    let r = p.routine(id);
    let mut uplevel: Vec<(i32, u32)> = Vec::new();
    let mut up: Vec<(u32, i32, u32)> = Vec::new();
    // A nested routine declared `forward` is emitted where its body is:
    // best effort (not byte-identical; bead domain-pascal-338r,
    // domain-c's gap 9; no kernel site).  Reported, not checked here: the
    // DOMAIN C compiler's il_utils_$search_tree_for_node emits
    // search_point (0x07E206) before search_walk (0x07E252), which is
    // declared `forward` and called by search_point.
    // `nested` is in that order, not sorted by position here: a span counts
    // within its own file, and routines may come from included files (bead
    // domain-pascal-4a4wo; AST_$INVALIDATE's two, 0xE062FA and 0xE064B0).
    for &n in &r.nested {
        let nr = p.routine(n);
        if nr.body.is_none() {
            errors.push(unsupported(nr.span, "a nested routine without a body is"));
            continue;
        }
        if nr.options.forward {
            if let Err(d) = best_effort(
                nr.span,
                "a nested routine declared `forward` (emitted at its body; at its heading or its \
                 body: not seen in the kernel) is",
            ) {
                errors.push(d);
                continue;
            }
        }
        for (l, o, b) in lower_tree(p, n, out, errors) {
            if l == 1 {
                uplevel.push((o, b));
            } else {
                up.push((l - 1, o, b));
            }
        }
    }
    // A nested routine whose link slot a deeper routine reads ([`outer`])
    // stores its static link there first.
    let store_link = r.parent.is_some() && uplevel.iter().any(|&(o, _)| o == link_slot());
    if store_link {
        best_effort(
            r.span,
            "a routine nested in a nested routine (the outer frames loaded at entry, \
             where DIR 0xE4DFFE keeps them in its own frame; \
             codegen-patterns 6, \"Deeper nesting\") is",
        )
        .unwrap_or_else(|d| errors.push(d));
    }
    // The address of the enclosing frame itself (the link stored) is no
    // object of it.
    uplevel.retain(|&(o, _)| o != 0);
    uplevel.sort_unstable();
    uplevel.dedup();
    OUTER_REFS.with(|o| o.borrow_mut().clear());
    nested::clear();
    match lower_routine(p, id, &uplevel) {
        Ok(mut f) => {
            if let Err(d) = nested::blocks(p, id, &mut f) {
                errors.push(d);
            }
            // The labels the nested routines' non-local `goto`s reach: the
            // data base kept in the frame's last slot for them, no
            // register holding a value across them (the parameters read
            // from their slots, every callee-saved register saved, as for
            // a call of an `abnormal` routine; the locals in the frame).
            let mut nlg: Vec<u32> = NLG_TARGETS.with(|t| {
                t.borrow()
                    .iter()
                    .filter(|(sym, _)| *sym == f.symbol)
                    .map(|&(_, k)| k)
                    .collect()
            });
            if !nlg.is_empty() {
                nlg.sort_unstable();
                nlg.dedup();
                f.frame_size = f.frame_size.div_ceil(2) * 2 + p.pointer_size;
                f.data_base_slot = Some(-(f.frame_size as i32));
                f.nonlocal_labels = nlg.clone();
                f.calls_abnormal = true;
                // The locals mentioned at or after the first such label
                // stay in the frame, the code there entered with the
                // registers pas_$nlg2 leaves; the others may be held in
                // registers (Reported by ../source: SR10.2 /lib/swtlib
                // re_$make_pattern 0x11CCE keeps in the frame only what its
                // nested routines reach, 81 frame references, its label 9
                // reading parameters only; bead domain-pascal-jegn).  A
                // label inside a statement: every local, as before.
                let from = crate::after_nonlocal_label(&f).unwrap_or(0);
                if from > 0 {
                    let pick = |a: &Addr| match a {
                        Addr::Frame(o) => Some(*o),
                        _ => None,
                    };
                    let mut after = Vec::new();
                    for st in &f.body[from..] {
                        stmt_objects(st, &mut Sink { pick: &pick, out: &mut after });
                    }
                    f.scalar_locals.retain(|l| {
                        let n = l.ty.width.bytes() as i32;
                        !after.iter().any(|&(o, m)| o < l.offset + n && l.offset < o + m as i32)
                    });
                } else {
                    f.scalar_locals.clear();
                }
                // The `with` temporaries read there the same, each in a frame
                // slot (Reported by ../source: /sys/dm/dm pad_write's label
                // 0x23540, inside its `with`, reads the record's address
                // from (-1440,A6), stored at 0x22AB0; bead
                // domain-pascal-7x7ap).
                // One whose `with` is entered after the label is held as
                // usual (dm's xpaste).
                let pick = |a: &Addr| match a {
                    Addr::Frame(o) => Some(*o),
                    _ => None,
                };
                let at = |s: &Stmt| matches!(s.kind, StmtKind::Label(l) if nlg.contains(&l));
                let temps: Vec<(i32, u32)> = f.with_temps.iter().map(|&t| (t, p.pointer_size)).collect();
                for (t, _) in read_after_return(&f.body, &pick, &temps, &at, None) {
                    f.frame_size += p.pointer_size;
                    let slot = -(f.frame_size as i32);
                    crate::frame_offsets_mut(&mut f.body, &mut |o| {
                        if *o == t {
                            *o = slot;
                        }
                    });
                    f.with_temps.retain(|&x| x != t);
                }
            }
            if store_link {
                f.body.insert(
                    0,
                    Stmt {
                        kind: StmtKind::Store {
                            addr: Addr::Frame(link_slot()),
                            value: Expr::AddrOf(Addr::Enclosing(0)),
                        },
                        span: f.span,
                    },
                );
            }
            if r.parent.is_some() {
                let mut own = Vec::new();
                for st in &f.body {
                    stmt_enclosing(st, &mut own);
                }
                // A call of a sibling of an enclosing routine `k` levels
                // out that takes its link ([`LinkArg::Outer`]): the link
                // slots of the routines between are read.
                let far = far_calls(p, id, &f);
                for &(_, k) in &far {
                    up.extend((1..k).map(|l| (l, link_slot(), link_bytes())));
                }
                let mut calls = Vec::new();
                for st in &f.body {
                    stmt_calls(st, &mut calls);
                }
                let sibling_needs = calls.iter().any(|c| {
                    matches!(&c.callee, Callee::Local(sym)
                        if NEEDS_LINK.with(|n| n.borrow().contains(sym))
                            && routine_parent(p, sym) == r.parent)
                });
                if !own.is_empty() || !far.is_empty() || sibling_needs {
                    NEEDS_LINK.with(|n| n.borrow_mut().insert(f.symbol.clone()));
                }
                up.extend(own.into_iter().map(|(o, b)| (1, o, b)));
                up.extend(OUTER_REFS.with(|o| o.borrow_mut().split_off(0)));
            }
            out.push(f);
        }
        Err(d) => errors.extend(d),
    }
    up
}

thread_local! {
    /// Whether a `for` bound is lowered whose own value the target compares
    /// ([`transfer`]).
    static EXACT_BOUND: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The data sections of which the unit has a block ([`nested`]).
    static UNIT_DATA: std::cell::RefCell<std::collections::HashSet<String>> =
        std::cell::RefCell::new(std::collections::HashSet::new());
    /// The chars the conditions of the enclosing `if`s compare, while
    /// their `then` parts are lowered: `ord` of one stays a word operation
    /// in an 8.7(10) program ([`binary`]).
    static COMPARED_CHARS: std::cell::RefCell<Vec<Addr>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The labels non-local `goto`s of the routines lowered so far jump
    /// to: (the enclosing routine's symbol, its label number).  Applied
    /// to that routine when it is lowered, after its nested ones
    /// ([`lower_tree`]; [`Function::nonlocal_labels`]).
    static NLG_TARGETS: std::cell::RefCell<Vec<(String, u32)>> =
        const { std::cell::RefCell::new(Vec::new()) };
    /// The program's routines lowered so far with a `goto` to a label of
    /// the program body ([`set_body_links`]).
    static BODY_GOTOS: std::cell::RefCell<Vec<String>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// The assembler label of label `k` of routine `symbol` that a non-local
/// `goto` jumps to ([`Function::nonlocal_labels`]): local to the module.
pub fn nonlocal_label_symbol(symbol: &str, k: u32) -> String {
    format!(".Lnlg.{symbol}.{k}")
}

/// Whether label `name` prefixes a statement inside a `for` statement of
/// `stmts` whose count is not in the frame (a non-local `goto` into one
/// is refused: its set-up is not done, [`routine_labels`]).
fn label_in_loop(stmts: &[SStmt], name: &str) -> bool {
    fn find(s: &SStmt, name: &str, inside: bool) -> Option<bool> {
        match &s.kind {
            SStmtKind::Labeled { label, stmt } => {
                if label == name {
                    Some(inside)
                } else {
                    find(stmt, name, inside)
                }
            }
            SStmtKind::Compound(b) => b.stmts.iter().find_map(|x| find(x, name, inside)),
            SStmtKind::If {
                then_branch,
                else_branch,
                ..
            } => find(then_branch, name, inside)
                .or_else(|| else_branch.as_ref().and_then(|e| find(e, name, inside))),
            SStmtKind::Case {
                arms, otherwise, ..
            } => arms
                .iter()
                .find_map(|a| find(&a.stmt, name, inside))
                .or_else(|| otherwise.iter().flatten().find_map(|x| find(x, name, inside))),
            // A `for` whose count sema put in the frame keeps everything
            // there (db's disk_$print_dvtbl; [`Cx::memory_for_loop`]).
            SStmtKind::For { body, count: Some(_), .. } => find(body, name, inside),
            SStmtKind::For { body, .. } => find(body, name, true),
            // These hold nothing of their own, and a label inside a
            // statement keeps every local in the frame
            // ([`crate::after_nonlocal_label`]): /usr/apollo/bin/systype
            // 0x89DA, in its main program's loop, loads A5 again and goes
            // on to the test at 0x89F8 (bead domain-pascal-99o5m).
            SStmtKind::While { body, .. } => find(body, name, inside),
            SStmtKind::Repeat { body, .. } => body.iter().find_map(|x| find(x, name, inside)),
            // Its address is kept in the frame ([`lower_tree`]).
            SStmtKind::With { body, .. } => find(body, name, inside),
            _ => None,
        }
    }
    stmts.iter().find_map(|s| find(s, name, false)).unwrap_or(false)
}

thread_local! {
    /// The nested routines lowered so far that need their static link
    /// (they reach an enclosing frame or call a routine that takes its
    /// link from them): [`set_static_links`]'s `needs`, known for a
    /// routine before any routine that can call it from further in is
    /// lowered (declaration order, ref 2.4).
    static NEEDS_LINK: std::cell::RefCell<std::collections::HashSet<String>> =
        std::cell::RefCell::new(std::collections::HashSet::new());
}

/// The parent of the unit's routine named `sym`, if it is nested.
fn routine_parent(p: &Program, sym: &str) -> Option<RoutineId> {
    p.routines
        .iter()
        .find(|r| r.symbol == sym && r.body.is_some() && !r.external)
        .and_then(|r| r.parent)
}

/// How many levels out from routine `id` its ancestor `a` is (1 for its
/// parent), if it is one.
fn levels_out(p: &Program, id: RoutineId, a: RoutineId) -> Option<u32> {
    let mut k = 1;
    let mut cur = p.routine(id).parent;
    while let Some(c) = cur {
        if c == a {
            return Some(k);
        }
        k += 1;
        cur = p.routine(c).parent;
    }
    None
}

/// The calls in `f` (routine `id`) of nested routines that need their
/// link and are nested in a routine 2 or more levels out: (symbol,
/// levels).
fn far_calls(p: &Program, id: RoutineId, f: &Function) -> Vec<(String, u32)> {
    let mut calls = Vec::new();
    for st in &f.body {
        stmt_calls(st, &mut calls);
    }
    let mut out = Vec::new();
    for c in calls {
        let Callee::Local(sym) = &c.callee else {
            continue;
        };
        if !NEEDS_LINK.with(|n| n.borrow().contains(sym)) {
            continue;
        }
        if let Some(k) = routine_parent(p, sym).and_then(|a| levels_out(p, id, a)) {
            if k >= 2 && !out.iter().any(|(s, _)| s == sym) {
                out.push((sym.clone(), k));
            }
        }
    }
    out
}

/// The slot of a nested routine's frame that holds its static link when
/// a deeper routine needs it (codegen-patterns 6, "Frame: a 4-byte
/// static-link slot": 0xE4F3BA `move.l A1,(-4,A6)`): the pointer-sized
/// slot right below the frame pointer (`dpc-sema` reserves it).
fn link_slot() -> i32 {
    -(link_bytes() as i32)
}

/// In a routine that calls an `abnormal` one (ref 5.5.6, p. 5-19) no
/// register keeps the static link: it is loaded for each run of uses from
/// where the frame has it, its slot when a nested routine of its own needs
/// that (Verified: DIR_$INSERT_ENTRY 0xE4FC4A, 0xE4FC68, 0xE4FD58 `movea.l
/// (-4,A6),A2`), else the caller's frame at `(A6)` (Reported by domain-c:
/// cc.a88k REAL_TO_REAL 0x4A772, 0x4A7A0 `movea.l (A6),A0`, after each
/// call; bead domain-pascal-5jq9h).  One that is only in A1 is left to the
/// selector.
fn link_from_frame(f: &mut Function) {
    let Some(n) = &f.nesting else { return };
    if !f.calls_abnormal {
        return;
    }
    let stored = matches!(f.body.first(), Some(Stmt { kind: StmtKind::Store {
        addr: Addr::Frame(o),
        value: Expr::AddrOf(Addr::Enclosing(0)),
    }, .. }) if *o == link_slot());
    let home = match n.link {
        _ if stored => link_slot(),
        StaticLink::CallerFrame => 0,
        StaticLink::Passed => return,
    };
    crate::enclosing_mut(&mut f.body[usize::from(stored)..], &mut |a| {
        if let Addr::Enclosing(offset) = *a {
            *a = Addr::Indirect {
                base: Box::new(Expr::Load { addr: Addr::Frame(home), ty: ptr_ty() }),
                offset,
            };
        }
    });
}

/// The size of a static link: a pointer's ([`Program::pointer_size`]).
fn link_bytes() -> u32 {
    ptr_ty().bytes()
}

/// Whether the target being lowered for is big-endian
/// ([`Program::big_endian`]), for the code that has no [`Program`] at hand.
fn big_endian() -> bool {
    BIG_ENDIAN.with(|c| c.get())
}

/// The integer whose bytes in memory, in the target's byte order, are
/// `bytes` (at most 8): how a store of that integer lays down a byte image
/// the language fixes (a string's characters, a varying string's cell, a
/// large set's units).
fn image_value(bytes: &[u8]) -> u64 {
    if big_endian() {
        bytes.iter().fold(0u64, |v, &b| (v << 8) | b as u64)
    } else {
        bytes.iter().rev().fold(0u64, |v, &b| (v << 8) | b as u64)
    }
}

/// A word in the target's byte order.
fn word_bytes(n: u16) -> [u8; 2] {
    if big_endian() {
        n.to_be_bytes()
    } else {
        n.to_le_bytes()
    }
}

/// A pointer value on the target being lowered for ([`ptr_scalar`]), for
/// the code that has no [`Program`] at hand.
fn ptr_ty() -> Scalar {
    crate::pointer_type()
}

thread_local! {
    /// The target's byte order ([`Program::big_endian`]), set when
    /// lowering starts.
    static BIG_ENDIAN: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    /// The frame objects of routines two or more levels out that the
    /// routine being lowered reaches ([`outer`]): (levels out, frame
    /// offset, bytes), the link slots of the routines between included.
    static OUTER_REFS: std::cell::RefCell<Vec<(u32, i32, u32)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// `a`, an address in the terms of the routine `levels` (2 or more)
/// out, as seen from a routine nested in it: through the chain of links,
/// the parent's link slot, then each one's (codegen-patterns 6, "Deeper
/// nesting": DIR 0xE4EF8C `movea.l (A6),A0; movea.l (-4,A0),A2`).
/// Records what it reaches in [`OUTER_REFS`].
fn outer(a: Addr, levels: u32, var_bytes: u32) -> Addr {
    let mut chain = Expr::Load {
        addr: Addr::Enclosing(link_slot()),
        ty: ptr_ty(),
    };
    for l in 2..levels {
        OUTER_REFS.with(|o| o.borrow_mut().push((l, link_slot(), link_bytes())));
        chain = Expr::Load {
            addr: Addr::Indirect {
                base: Box::new(chain),
                offset: link_slot(),
            },
            ty: ptr_ty(),
        };
    }
    let at = |o: i32| Addr::Indirect {
        base: Box::new(chain.clone()),
        offset: o,
    };
    match a {
        Addr::Frame(o) => {
            OUTER_REFS.with(|r| r.borrow_mut().push((levels, o, var_bytes)));
            at(o)
        }
        Addr::Indirect { base, offset } => match *base {
            Expr::Load {
                addr: Addr::Frame(s),
                ty,
            } => {
                OUTER_REFS.with(|r| r.borrow_mut().push((levels, s, 4)));
                Addr::Indirect {
                    base: Box::new(Expr::Load { addr: at(s), ty }),
                    offset,
                }
            }
            b => Addr::Indirect {
                base: Box::new(b),
                offset,
            },
        },
        other => other,
    }
}

/// Decide each nested routine's [`StaticLink`] and the [`LinkArg`] of
/// every call of one (codegen-patterns 6).
///
/// The rule, from every nested routine of the image (`tools/nestsurvey.py
/// summary`; a nested routine is one that is not map-named and reads A1
/// before writing it or moves from `(A6)`): the 11 that take the static
/// link in A1 are each called from a routine other than their enclosing
/// one (4 by themselves: 0xE397D0, 0xE39BC2, 0xE4F3BA, 0xE50D5E; 7 by a
/// sibling: PMAP_$FLUSH's 0xE1359C from 0xE1360C at 0xE13718), and the 75
/// that read `(A6)` each have exactly one caller, their enclosing routine
/// (PMAP_$FLUSH's 0xE1360C; PROC2_$SUSPEND's 0xE4120C).  So the link is
/// passed exactly when the routine needs it (reaches the enclosing frame
/// or passes the link on) and some call comes from elsewhere than the
/// enclosing routine's own body; then the enclosing routine passes its own frame
/// (0xE13928 `movea.l A6,A1`) and a sibling, or the routine itself, its
/// own link (0xE13718 `movea.l A4,A1`; 0xE397D0 recursive).
///
/// Nested routines are local symbols (ref 5.5.4 p. 5-17); `dpc-sema`
/// gives two of one name distinct symbols (`NAME.2`), so a collision left
/// here is an internal error.
/// Nest in the program body, for their static links only, the program's
/// routines with a `goto` to a label of the body and the program's routines
/// that call one of them (transitively): [`set_static_links`] then decides
/// their links as for routines nested in the body (codegen-patterns 6, "A
/// `goto` to the program body").
///
/// Reported (../source evidence/com/siotf, Apollo's own source
/// sys/source/emt/siotf.pas; the COFF symbols give every program routine
/// level 2 under the body's level 1): wait_ack's `goto LEAVE` pushes the
/// body's frame from its link slot (0x8C1C `move.l A1,(-4,A6)`; 0x8CA2
/// `pea (0xA816,PC); move.l (-4,A6),-(SP); jsr pas_$nlg2`).  The routines
/// on a call path to it, called by a sibling, take the link in A1
/// (say_hello 0x8770 `move.l A1,D2`, passed on at 0x87AE `movea.l D2,A0;
/// movea.l A0,A1; bsr.w wait_ack`); xmit_eot, called only by the body,
/// reads its own saved frame pointer (0x9770 `move.l (A6),D2`).  The other
/// routines are left as they were: none of siotf's reads A1 or `(A6)`.
///
/// Refused: such a routine exported, or taken as a routine value (its
/// caller would not pass the link).
fn set_body_links(p: &Program, fs: &mut [Function]) -> Result<(), Vec<Diagnostic>> {
    let gotos = BODY_GOTOS.with(|t| t.take());
    let Some(main) = p.main.filter(|_| !gotos.is_empty()) else {
        return Ok(());
    };
    let main_sym = p.routine(main).symbol.clone();
    // The program-level routine each routine is (or is nested in): a call
    // from a routine nested in it counts as its call, the link reaching
    // the nested caller through its link slot (siorf's processfile and
    // its nested create_file, reported by ../source).
    let top_of = |j: usize| -> usize {
        let mut k = j;
        while let Some(n) = &fs[k].nesting {
            match fs.iter().position(|g| g.symbol == n.parent) {
                Some(i) => k = i,
                None => break,
            }
        }
        k
    };
    let tops: Vec<usize> = (0..fs.len()).map(top_of).collect();
    let calls_of: Vec<Vec<String>> = fs
        .iter()
        .map(|f| {
            let mut calls = Vec::new();
            for st in &f.body {
                stmt_calls(st, &mut calls);
            }
            calls
                .iter()
                .filter_map(|c| match &c.callee {
                    Callee::Local(s) => Some(s.clone()),
                    _ => None,
                })
                .collect()
        })
        .collect();
    // A `goto` from a routine nested in a program routine: the program
    // routine joins, and the routines from the `goto`'s up to it store
    // their links (below).
    let goto_nested: Vec<usize> = gotos
        .iter()
        .filter_map(|g| fs.iter().position(|f| f.symbol == *g))
        .filter(|&i| fs[i].nesting.is_some())
        .collect();
    let mut members: Vec<String> = gotos
        .iter()
        .map(|g| match fs.iter().position(|f| f.symbol == *g) {
            Some(i) => fs[tops[i]].symbol.clone(),
            None => g.clone(),
        })
        .collect();
    loop {
        let mut changed = false;
        for (j, f) in fs.iter().enumerate() {
            if f.nesting.is_some() || f.symbol == main_sym || members.contains(&f.symbol) {
                continue;
            }
            if (0..fs.len())
                .filter(|&i| tops[i] == j)
                .any(|i| calls_of[i].iter().any(|s| members.contains(s)))
            {
                members.push(f.symbol.clone());
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    // The routines between such a nested caller and its program-level
    // routine store their links in their link slots first, as
    // [`lower_tree`] arranges for a call of a sibling of an enclosing
    // routine ([`LinkArg::Outer`]).
    let mut store: Vec<usize> = Vec::new();
    for i in 0..fs.len() {
        if fs[i].nesting.is_none()
            || !(calls_of[i].iter().any(|s| members.contains(s)) || goto_nested.contains(&i))
        {
            continue;
        }
        let mut k = i;
        while let Some(n) = &fs[k].nesting {
            let Some(up) = fs.iter().position(|g| g.symbol == n.parent) else {
                break;
            };
            if !store.contains(&up) {
                store.push(up);
            }
            k = up;
        }
    }
    let mut errors = Vec::new();
    let taken = std::cell::RefCell::new(Vec::<String>::new());
    let pick = |a: &Addr| {
        if let Addr::Symbol { name, .. } = a {
            if members.contains(name) {
                taken.borrow_mut().push(name.clone());
            }
        }
        None
    };
    let mut sink_out = Vec::new();
    for f in fs.iter() {
        for st in &f.body {
            stmt_objects(
                st,
                &mut Sink {
                    pick: &pick,
                    out: &mut sink_out,
                },
            );
        }
    }
    let taken = taken.into_inner();
    for f in fs.iter_mut() {
        if !members.contains(&f.symbol) {
            continue;
        }
        if f.global || taken.contains(&f.symbol) {
            errors.push(unsupported(
                f.span,
                "a routine that reaches a `goto` to a label of the program body and is exported \
                 or taken as a routine value (its caller passes no static link) is",
            ));
            continue;
        }
        f.nesting = Some(Nesting {
            parent: main_sym.clone(),
            // Decided by `set_static_links`.
            link: StaticLink::CallerFrame,
        });
    }
    for j in store {
        let f = &mut fs[j];
        let stored = matches!(f.body.first(), Some(Stmt { kind: StmtKind::Store {
            addr: Addr::Frame(o),
            value: Expr::AddrOf(Addr::Enclosing(0)),
        }, .. }) if *o == link_slot());
        if !stored {
            let span = f.span;
            f.body.insert(
                0,
                Stmt {
                    kind: StmtKind::Store {
                        addr: Addr::Frame(link_slot()),
                        value: Expr::AddrOf(Addr::Enclosing(0)),
                    },
                    span,
                },
            );
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// The frame of a routine two or more levels out, loaded once at the entry
/// of a nested routine that reaches it, into a local of its own (codegen-
/// patterns 6, "Deeper nesting"): from the link slot of the routine between
/// when that one takes its link in A1 (DIR 0xE4EF8C `movea.l (A6),A0;
/// movea.l (-4,A0),A2`), else through the frame pointer that one saved
/// (Reported by ../source: /lib/gprlib blt 0x685F0 `movea.l (A6),A0;
/// movea.l (A0),A2`, soft in bw_plane_blt; gap 181, bead
/// domain-pascal-ni2n), which then needs no link slot of its own.  The
/// chain [`outer`] wrote at each reference is the place replaced.
///
/// A routine of the program body (`main`) keeps its link slot and its nested
/// routines read it there, however it is linked (Reported by ../source:
/// /usr/apollo/bin/emt, term_timeout nested in process_terminator).
fn outer_frames(fs: &mut [Function], main: Option<&str>) {
    let nesting: std::collections::HashMap<String, (String, StaticLink)> = fs
        .iter()
        .filter_map(|f| {
            f.nesting.as_ref().map(|n| {
                let link = match main == Some(n.parent.as_str()) {
                    true => StaticLink::Passed,
                    false => n.link,
                };
                (f.symbol.clone(), (n.parent.clone(), link))
            })
        })
        .collect();
    let load = |addr: Addr| Expr::Load { addr, ty: ptr_ty() };
    let hop = |base: Expr, offset: i32| {
        load(Addr::Indirect {
            base: Box::new(base),
            offset,
        })
    };
    // The routines whose link slot a call of a routine further out reads
    // ([`LinkArg::Outer`]).
    let mut read: std::collections::HashSet<String> = Default::default();
    for f in fs.iter() {
        let mut calls = Vec::new();
        for st in &f.body {
            stmt_calls(st, &mut calls);
        }
        for c in calls {
            if let Some(LinkArg::Outer(k)) = c.link {
                let mut at = f.symbol.clone();
                for _ in 1..k {
                    let Some((parent, _)) = nesting.get(&at) else { break };
                    at = parent.clone();
                    read.insert(at.clone());
                }
            }
        }
    }
    for f in fs.iter_mut() {
        // The routines around this one that are nested themselves, the
        // nearest first: the frame of the one around entry `j` is `j + 2`
        // levels out.
        let mut around = Vec::new();
        let mut at = f.symbol.clone();
        while let Some((parent, _)) = nesting.get(&at) {
            if let Some((_, link)) = nesting.get(parent) {
                around.push(*link);
            }
            at = parent.clone();
        }
        let mut chains: Vec<Expr> = Vec::new();
        for j in 0..around.len() {
            chains.push(match j {
                0 => load(Addr::Enclosing(link_slot())),
                _ => hop(chains[j - 1].clone(), link_slot()),
            });
        }
        let stores_link = matches!(f.body.first(), Some(Stmt { kind: StmtKind::Store {
            addr: Addr::Frame(o),
            value: Expr::AddrOf(Addr::Enclosing(0)),
        }, .. }) if *o == link_slot());
        let by_frame = nesting.get(&f.symbol).is_some_and(|(_, link)| *link == StaticLink::CallerFrame);
        let keeps_link = stores_link && !(by_frame && !read.contains(&f.symbol));
        // The address takes the first of the link slots the frame starts
        // with, one for each routine around this one, that its own link
        // leaves (DIR 0xE4EB50 `move.l (-4,A0),(-4,A6); movea.l (-4,A6),A2`,
        // 0xE4E00E `move.l (A0),(-4,A6)`, and the frames of 0xE4EECA,
        // 0xE4EA9C, 0xE4EF7C, 0xE4F2DA; reported by ../source; bead
        // domain-pascal-xj3aq).
        let mut free = (1 + i32::from(keeps_link)..=around.len() as i32 + 1).map(|k| k * link_slot());
        // The deepest first: a chain holds the shorter ones.
        let mut held: Vec<Option<i32>> = vec![None; around.len()];
        for j in (0..around.len()).rev() {
            let slot = free.clone().next().expect("a link slot for each routine around this one");
            let mut used = false;
            crate::exprs_mut(&mut f.body, &mut |e| {
                if *e == chains[j] {
                    *e = load(Addr::Frame(slot));
                    used = true;
                }
            });
            if used {
                held[j] = Some(slot);
                free.next();
                // A routine nested in this one was counted as reading its
                // own link there; it goes through the saved frame pointer,
                // the link not being kept.
                f.uplevel_refs.retain(|&(o, _)| o != slot);
                if f.nonlocal_labels.is_empty() {
                    f.scalar_locals.push(ValueParam { offset: slot, ty: ptr_ty() });
                }
            }
        }
        let mut entry = Vec::new();
        let mut frame: Option<Expr> = None;
        for (j, link) in around.iter().enumerate() {
            let offset = match link {
                StaticLink::Passed => link_slot(),
                StaticLink::CallerFrame => 0,
            };
            let value = match frame.take() {
                None => load(Addr::Enclosing(offset)),
                Some(base) => hop(base, offset),
            };
            frame = Some(match held[j] {
                None => value,
                Some(slot) => {
                    entry.push(Stmt {
                        kind: StmtKind::Store {
                            addr: Addr::Frame(slot),
                            value,
                        },
                        span: f.span,
                    });
                    load(Addr::Frame(slot))
                }
            });
        }
        let start = usize::from(stores_link);
        f.body.splice(start..start, entry);
        if stores_link && !keeps_link {
            f.body.remove(0);
        }
    }
}

/// `passed`: the nested routines passed as arguments ([`nested`]), whose
/// callers are not known.
fn set_static_links(
    fs: &mut [Function],
    passed_on: &std::collections::HashSet<String>,
) -> Result<(), Vec<Diagnostic>> {
    let mut errors = Vec::new();
    for (j, f) in fs.iter().enumerate() {
        if fs[..j].iter().any(|g| g.symbol == f.symbol) {
            errors.push(unsupported(
                f.span,
                format!(
                    "two routines named `{}` in one unit (nested routines are local symbols) are",
                    f.symbol
                ),
            ));
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    let index = |sym: &str| fs.iter().position(|g| g.symbol == sym);
    let parent_of = |j: usize| fs[j].nesting.as_ref().map(|n| n.parent.as_str());
    // How many levels out from routine i the routine named `a` is (1 for
    // its parent), if it encloses i.
    let levels_up = |i: usize, a: &str| -> Option<u32> {
        let mut k = 1;
        let mut cur = parent_of(i);
        while let Some(c) = cur {
            if c == a {
                return Some(k);
            }
            k += 1;
            cur = index(c).and_then(parent_of);
        }
        None
    };
    // other_caller[j]: some call of nested routine j comes from a routine
    // other than its enclosing one; callees[i]: the unit's routines that
    // routine i calls.
    let mut other_caller: Vec<bool> = fs.iter().map(|f| passed_on.contains(&f.symbol)).collect();
    let mut callees: Vec<Vec<usize>> = vec![Vec::new(); fs.len()];
    for (i, f) in fs.iter().enumerate() {
        let mut calls = Vec::new();
        for st in &f.body {
            stmt_calls(st, &mut calls);
        }
        for c in calls {
            let Callee::Local(sym) = &c.callee else {
                continue;
            };
            if let Some(j) = index(sym) {
                callees[i].push(j);
                if parent_of(j).is_some_and(|p| p != f.symbol) {
                    other_caller[j] = true;
                }
            }
        }
    }
    // A nested routine needs its link when it reaches the enclosing frame
    // or calls a sibling (or itself) that takes the link from it; only
    // then is the link passed, even when a sibling calls it.  The image
    // never loads A1 before a `bsr` to a routine that does not read it
    // (`tools/nestsurvey.py`): ROUTE_$SERVICE's nested 0xE69E40 (between
    // its nested 0xE69CCC and 0xE69EC2, `link #-4`, no frame or link
    // access) is called by the sibling 0xE69EC2 at 0xE69F3C with no A1
    // load; likewise DIR's 0xE4EF42 inside 0xE4F3BA's family, called by
    // 0xE4EF7C and 0xE4F2DA.
    let mut needs: Vec<bool> = fs
        .iter()
        .map(|f| {
            let mut up = Vec::new();
            for st in &f.body {
                stmt_enclosing(st, &mut up);
            }
            f.nesting.is_some() && !up.is_empty()
        })
        .collect();
    let mut passed = vec![false; fs.len()];
    loop {
        for j in 0..fs.len() {
            passed[j] = needs[j] && other_caller[j];
        }
        let mut changed = false;
        for i in 0..fs.len() {
            if needs[i] || parent_of(i).is_none() {
                continue;
            }
            // A sibling that takes its link from this routine's, or a
            // sibling of an enclosing routine reached through it
            // ([`LinkArg::Outer`]).
            if callees[i].iter().any(|&j| {
                passed[j]
                    && (parent_of(j) == parent_of(i)
                        || parent_of(j).is_some_and(|a| levels_up(i, a).is_some_and(|k| k >= 2)))
            }) {
                needs[i] = true;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    // levels[i][sym]: for each call of routine i of a nested routine
    // whose link is passed, how many levels out its parent is.
    let far: Vec<Vec<(String, u32)>> = (0..fs.len())
        .map(|i| {
            let mut v = Vec::new();
            for &j in &callees[i] {
                if !passed[j] {
                    continue;
                }
                if let Some(k) = parent_of(j).and_then(|a| levels_up(i, a)).filter(|&k| k >= 2) {
                    v.push((fs[j].symbol.clone(), k));
                }
            }
            v
        })
        .collect();
    // The routines between such a caller and the callee's parent store
    // their links in their link slots, as [`lower_tree`] arranged; a
    // mismatch is an internal error, refused rather than miscompiled.
    let stores_link = |sym: &str| {
        index(sym).is_some_and(|g| {
            matches!(fs[g].body.first(), Some(Stmt { kind: StmtKind::Store {
                addr: Addr::Frame(o),
                value: Expr::AddrOf(Addr::Enclosing(0)),
            }, .. }) if *o == link_slot())
        })
    };
    for (i, calls) in far.iter().enumerate() {
        for (_, k) in calls {
            let mut cur = parent_of(i);
            for _ in 1..*k {
                if !cur.is_some_and(stores_link) {
                    errors.push(unsupported(
                        fs[i].span,
                        "a call of a sibling of an enclosing routine whose link slots are not                          stored (internal) is",
                    ));
                    break;
                }
                cur = cur.and_then(index).and_then(parent_of);
            }
        }
    }
    // (symbol, parent, link passed) of the nested routines.
    let nested: Vec<(String, String, bool)> = fs
        .iter()
        .enumerate()
        .filter_map(|(j, f)| {
            f.nesting
                .as_ref()
                .map(|n| (f.symbol.clone(), n.parent.clone(), passed[j]))
        })
        .collect();
    for (j, f) in fs.iter_mut().enumerate() {
        let far = &far[j];
        if let Some(n) = &mut f.nesting {
            n.link = if passed[j] {
                StaticLink::Passed
            } else {
                StaticLink::CallerFrame
            };
        }
        let me = f.symbol.clone();
        let my_parent = f.nesting.as_ref().map(|n| n.parent.clone());
        let span = f.span;
        let mut bad = false;
        for st in &mut f.body {
            stmt_calls_mut(st, &mut |c: &mut Call| {
                let Callee::Local(sym) = &c.callee else {
                    return;
                };
                let Some((_, parent, true)) = nested.iter().find(|(s, _, _)| s == sym) else {
                    return;
                };
                c.link = if *parent == me {
                    Some(LinkArg::OwnFrame)
                } else if my_parent.as_ref() == Some(parent) {
                    Some(LinkArg::OwnLink)
                } else if let Some((_, k)) = far.iter().find(|(s, _)| s == sym) {
                    Some(LinkArg::Outer(*k))
                } else {
                    bad = true;
                    None
                };
            });
        }
        if bad {
            errors.push(unsupported(
                span,
                "a call of a nested routine from outside its enclosing routine and its siblings is",
            ));
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// The objects of the enclosing frame that `s` reaches
/// ([`Addr::Enclosing`]), as (offset, size): a scalar access its width, a
/// block copy its length, an address taken or an indexed array 1 byte at
/// the object's start.
fn stmt_enclosing(s: &Stmt, out: &mut Vec<(i32, u32)>) {
    let pick = |a: &Addr| match a {
        Addr::Enclosing(o) => Some(*o),
        _ => None,
    };
    stmt_objects(s, &mut Sink { pick: &pick, out });
}

/// The data-block objects that `s` reaches ([`Addr::Static`]), as
/// [`stmt_enclosing`] gives the enclosing frame's.
fn stmt_statics(s: &Stmt, out: &mut Vec<(i32, u32)>) {
    let pick = |a: &Addr| match a {
        Addr::Static(o) => Some(*o),
        _ => None,
    };
    stmt_objects(s, &mut Sink { pick: &pick, out });
}

/// Where [`stmt_objects`] collects: the objects whose addresses `pick`
/// accepts (giving their offset), into `out`.
struct Sink<'a> {
    pick: &'a dyn Fn(&Addr) -> Option<i32>,
    out: &'a mut Vec<(i32, u32)>,
}

/// The objects `s` reaches, as (offset, size): a scalar access its width,
/// a block copy its length, an address taken or an indexed array 1 byte
/// at the object's start.
fn stmt_objects(s: &Stmt, out: &mut Sink) {
    fn addr(a: &Addr, size: u32, out: &mut Sink) {
        if let Some(o) = (out.pick)(a) {
            out.out.push((o, size));
        }
        match a {
            Addr::Enclosing(_)
            | Addr::Frame(_)
            | Addr::Static(_)
            | Addr::OtherStatic { .. }
            | Addr::Symbol { .. }
            | Addr::Const(_) => {}
            Addr::Volatile { addr: a, .. } => addr(a, size, out),
            Addr::Indirect { base, .. } => expr(base, out),
            Addr::Index { base, index, .. } => {
                addr(base, 1, out);
                expr(index, out);
            }
        }
    }
    fn expr(e: &Expr, out: &mut Sink) {
        match e {
            Expr::Const { .. } => {}
            Expr::Load { addr: a, ty } => addr(a, ty.bytes(), out),
            Expr::Bits { addr: a, field, .. } => addr(a, field.unit.bytes(), out),
            Expr::AddrOf(a) => addr(a, 1, out),
            Expr::SetMember { elem, set, .. } => {
                expr(elem, out);
                expr(set, out);
            }
            Expr::SetMemberAt {
                elem,
                set: a,
                bytes,
                ..
            } => {
                expr(elem, out);
                addr(a, *bytes, out);
            }
            Expr::BitElem {
                array: a,
                bytes,
                index,
                ..
            } => {
                expr(index, out);
                addr(a, *bytes, out);
            }
            Expr::Binary { lhs, rhs, .. } | Expr::SetOp { lhs, rhs, .. } => {
                expr(lhs, out);
                expr(rhs, out);
            }
            Expr::Unary { operand: x, .. }
            | Expr::Convert { value: x, .. }
            | Expr::SetSr(x)
            | Expr::SetOf { elem: x, .. } => expr(x, out),
            Expr::Call { call: c, .. } => call(c, out),
            Expr::Test(c) => cond(c, out),
        }
    }
    fn call(c: &Call, out: &mut Sink) {
        for a in &c.args {
            match a {
                Arg::Value { value, .. } | Arg::Temp { value, .. } => expr(value, out),
                Arg::Address { addr: a, .. } => addr(a, 1, out),
                Arg::Call { call: c, .. } => call(c, out),
            }
        }
        if let Some(x) = c.pointer() {
            expr(x, out);
        }
    }
    fn cond(c: &Cond, out: &mut Sink) {
        match c {
            Cond::Compare { lhs, rhs, .. } => {
                expr(lhs, out);
                expr(rhs, out);
            }
            Cond::Test(e) | Cond::Odd(e) => expr(e, out),
            Cond::Not(x) => cond(x, out),
            Cond::AndThen(a, b) | Cond::OrElse(a, b) | Cond::And(a, b) | Cond::Or(a, b) => {
                cond(a, out);
                cond(b, out);
            }
            Cond::Block { lhs, rhs, size, .. } => {
                addr(lhs, *size, out);
                addr(rhs, *size, out);
            }
            Cond::SetEmpty { set, size } => addr(set, *size, out),
        }
    }
    match &s.kind {
        StmtKind::SetResult(e) | StmtKind::Discard(e) => expr(e, out),
        StmtKind::Store { addr: a, value } => {
            addr(a, value.ty().bytes(), out);
            expr(value, out);
        }
        StmtKind::StoreBits {
            addr: a,
            field,
            value,
            ..
        } => {
            addr(a, field.unit.bytes(), out);
            expr(value, out);
        }
        StmtKind::StoreBitElem {
            array: a,
            bytes,
            index,
            ..
        }
        | StmtKind::StoreSetMember {
            set: a,
            bytes,
            elem: index,
            ..
        } => {
            addr(a, *bytes, out);
            expr(index, out);
        }
        StmtKind::StoreSetConst { set: a, bits } => addr(a, bits.len() as u32, out),
        StmtKind::StoreSetRange {
            set: a,
            bytes,
            lo,
            hi,
            ..
        } => {
            addr(a, *bytes, out);
            expr(hi, out);
            expr(lo, out);
        }
        StmtKind::Copy {
            dst, src, bytes, ..
        } => {
            addr(dst, *bytes, out);
            addr(src, *bytes, out);
        }
        StmtKind::VaryingCopy {
            dst,
            src,
            dst_bytes,
            src_bytes,
        } => {
            addr(dst, *dst_bytes, out);
            addr(src, *src_bytes, out);
        }
        StmtKind::Call(c) => call(c, out),
        StmtKind::Fill { start, value, .. } => {
            addr(start, 1, out);
            expr(value, out);
        }
        StmtKind::If {
            cond: c,
            then_,
            else_,
        } => {
            cond(c, out);
            for st in then_.iter().chain(else_) {
                stmt_objects(st, out);
            }
        }
        StmtKind::Repeat { body, until } => {
            for st in body {
                stmt_objects(st, out);
            }
            if let Some(u) = until {
                cond(u, out);
            }
        }
        StmtKind::While { cond: c, body } => {
            cond(c, out);
            for st in body {
                stmt_objects(st, out);
            }
        }
        StmtKind::For(l) => {
            if let Some(h) = &l.home {
                addr(h, l.index.ty.bytes(), out);
            }
            expr(&l.from, out);
            expr(&l.to, out);
            for st in &l.body {
                stmt_objects(st, out);
            }
        }
        StmtKind::Case {
            selector,
            arms,
            otherwise,
        } => {
            expr(selector, out);
            for st in arms
                .iter()
                .flat_map(|a| &a.body)
                .chain(otherwise.iter().flatten())
            {
                stmt_objects(st, out);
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

/// Whether the object of `size` bytes at frame offset `o` overlaps one of
/// `objs` ([`Function::uplevel_refs`]).
fn overlaps(objs: &[(i32, u32)], o: i32, size: u32) -> bool {
    objs.iter()
        .any(|&(p, n)| p < o + size as i32 && o < p + n as i32)
}

/// Apply `f` to every call of `s`, statement calls and function calls in
/// expressions (the mutable twin of [`stmt_calls`]).
pub fn stmt_calls_mut(s: &mut Stmt, f: &mut dyn FnMut(&mut Call)) {
    fn addr(a: &mut Addr, f: &mut dyn FnMut(&mut Call)) {
        match a {
            Addr::Frame(_)
            | Addr::Enclosing(_)
            | Addr::Static(_)
            | Addr::OtherStatic { .. }
            | Addr::Symbol { .. }
            | Addr::Const(_) => {}
            Addr::Volatile { addr: a, .. } => addr(a, f),
            Addr::Indirect { base, .. } => expr(base, f),
            Addr::Index { base, index, .. } => {
                addr(base, f);
                expr(index, f);
            }
        }
    }
    fn expr(e: &mut Expr, f: &mut dyn FnMut(&mut Call)) {
        match e {
            Expr::Const { .. } => {}
            Expr::Load { addr: a, .. } | Expr::Bits { addr: a, .. } | Expr::AddrOf(a) => addr(a, f),
            Expr::SetMember { elem, set, .. } => {
                expr(elem, f);
                expr(set, f);
            }
            Expr::SetMemberAt { elem, set: a, .. }
            | Expr::BitElem {
                index: elem,
                array: a,
                ..
            } => {
                expr(elem, f);
                addr(a, f);
            }
            Expr::Binary { lhs, rhs, .. } | Expr::SetOp { lhs, rhs, .. } => {
                expr(lhs, f);
                expr(rhs, f);
            }
            Expr::Unary { operand: x, .. }
            | Expr::Convert { value: x, .. }
            | Expr::SetSr(x)
            | Expr::SetOf { elem: x, .. } => expr(x, f),
            Expr::Call { call: c, .. } => call(c, f),
            Expr::Test(c) => cond(c, f),
        }
    }
    fn call(c: &mut Call, f: &mut dyn FnMut(&mut Call)) {
        for a in &mut c.args {
            match a {
                Arg::Value { value, .. } | Arg::Temp { value, .. } => expr(value, f),
                Arg::Address { addr: a, .. } => addr(a, f),
                Arg::Call { call: c, .. } => call(c, f),
            }
        }
        if let Some(x) = c.pointer_mut() {
            expr(x, f);
        }
        f(c);
    }
    fn cond(c: &mut Cond, f: &mut dyn FnMut(&mut Call)) {
        match c {
            Cond::Compare { lhs, rhs, .. } => {
                expr(lhs, f);
                expr(rhs, f);
            }
            Cond::Test(e) | Cond::Odd(e) => expr(e, f),
            Cond::Not(x) => cond(x, f),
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
    match &mut s.kind {
        StmtKind::SetResult(e) | StmtKind::Discard(e) => expr(e, f),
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
            addr(a, f);
            expr(value, f);
        }
        StmtKind::StoreSetConst { set: a, .. } => addr(a, f),
        StmtKind::StoreSetRange { set: a, lo, hi, .. } => {
            addr(a, f);
            expr(hi, f);
            expr(lo, f);
        }
        StmtKind::Copy { dst, src, .. } | StmtKind::VaryingCopy { dst, src, .. } => {
            addr(dst, f);
            addr(src, f);
        }
        StmtKind::Call(c) => call(c, f),
        StmtKind::Fill { start, value, .. } => {
            addr(start, f);
            expr(value, f);
        }
        StmtKind::If {
            cond: c,
            then_,
            else_,
        } => {
            cond(c, f);
            for st in then_.iter_mut().chain(else_.iter_mut()) {
                stmt_calls_mut(st, f);
            }
        }
        StmtKind::Repeat { body, until } => {
            for st in body.iter_mut() {
                stmt_calls_mut(st, f);
            }
            if let Some(u) = until {
                cond(u, f);
            }
        }
        StmtKind::While { cond: c, body } => {
            cond(c, f);
            for st in body.iter_mut() {
                stmt_calls_mut(st, f);
            }
        }
        StmtKind::For(l) => {
            expr(&mut l.from, f);
            expr(&mut l.to, f);
            for st in l.body.iter_mut() {
                stmt_calls_mut(st, f);
            }
        }
        StmtKind::Case {
            selector,
            arms,
            otherwise,
        } => {
            expr(selector, f);
            for a in arms.iter_mut() {
                for st in a.body.iter_mut() {
                    stmt_calls_mut(st, f);
                }
            }
            if let Some(o) = otherwise {
                for st in o.iter_mut() {
                    stmt_calls_mut(st, f);
                }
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

/// The frame of `frame` bytes of locals (and result variable) with a
/// 4-byte slot for each of `n` array-element `with` temporaries
/// ([`Function::with_temps`], the [`Addr::Index`] case of
/// [`Cx::with_stmt`]) below them, longword aligned as a pointer local
/// is: the selector holds each temporary in an address register and
/// never addresses its slot, but the original compiler reserved one
/// (codegen-patterns 2, "Frame size", and 5.2, "`with`"; bead
/// domain-pascal-s9g0).  Fitted to ../source's Pascal, stand-ins
/// removed: of its routines that compile, the 12 with element
/// temporaries all come closer to the image's `link` and 9 meet it
/// (MMAP_$AVAIL 0xE0CC64, MMAP_$WIRE 0xE0CCBC, MMAP_$UNWIRE,
/// MMAP_$GET_WS_SIZ, MMAP_$FREE, MAC_$CLOSE, TPAD_$SET_PUNCH_IMPACT,
/// TPAD_$INQ_PUNCH_IMPACT, TERM_$SET_REAL_LINE_DISCIPLINE with two);
/// the frame of no other routine changes; NETLOG_$LOG_IT 0xE71B38 (18
/// bytes of locals, `link #-24`) and XPD_$FIND_INDEX 0xE5AF38 (a word,
/// `link #-8`) fit too.  A pointer's temporary (`with p^`) gets no
/// slot: the one such site, HINT_$ADD_NET 0xE49C76, has `link #0`
/// while it loads the pointer into A0 for two stores (Uncertain, one
/// site; bead domain-pascal-njy0).  Where the code stores the
/// temporary, its slot is below the declared locals (MAC_$SEND
/// 0xE0BB44 `move.l A0,(-0x80,A6)`, `link #-128`); whether above or
/// below the call temporaries is not visible: here above them
/// ([`assign_temps`]), Uncertain.
/// Whether a call in `body` passes an expression by address
/// ([`Arg::Temp`]).
/// [`Arg::Temp`]'s `low` of a type transfer of a variable of the routine's
/// frame, until [`settle_transfers`].
const TRANSFERRED: i32 = i32::MIN;

/// Remove the marks [`transfer`] puts around a narrowed value (a
/// same-type [`Expr::Convert`], no code).  Those around a widened `abs`
/// ([`convert`]) stay.
fn drop_transfer_marks(body: &mut [Stmt]) {
    crate::exprs_mut(body, &mut |e| {
        while let Expr::Convert {
            value,
            ty,
            in_place: false,
        } = e
        {
            if value.ty() != *ty || matches!(**value, Expr::Unary { op: IrUnOp::Abs, .. }) {
                break;
            }
            *e = (**value).clone();
        }
    });
}

/// A type transfer of a frame variable passed by address
/// ([`TRANSFERRED`]): the variable itself when its address is passed or
/// taken somewhere in the routine, which keeps it in memory, else a copy
/// of its value (of a variable that may be held in a register).
///
/// Verified: SMD_$UNMAP_DISPLAY_U 0xE6F9CE `move.l D2,(-8,A6); pea
/// (-8,A6)`, the local in D2.  Reported by ../source: /lib/gprlib
/// gpr_$select_display_buffer row 924 0x10DF2 `pea (-8,A6)`, the pointer's
/// own place (gap 145, bead domain-pascal-tnft).
fn settle_transfers(body: &mut [Stmt]) {
    let mut taken = std::collections::HashSet::new();
    let mut calls = Vec::new();
    for st in body.iter() {
        stmt_calls(st, &mut calls);
        crate::visit_stmts(std::slice::from_ref(st), &mut |st| {
            crate::stmt_exprs(st, &mut |e| {
                if let Expr::AddrOf(Addr::Frame(o)) = e {
                    taken.insert(*o);
                }
            });
        });
    }
    for c in calls {
        for a in &c.args {
            if let Arg::Address { addr: Addr::Frame(o), .. } = a {
                taken.insert(*o);
            }
        }
    }
    for st in body {
        stmt_calls_mut(st, &mut |c| {
            for a in c.args.iter_mut() {
                let Arg::Temp { value, slot, low, .. } = a else {
                    continue;
                };
                if *low != TRANSFERRED {
                    continue;
                }
                *low = 0;
                if let Expr::Load { addr: Addr::Frame(o), .. } = value {
                    if taken.contains(o) {
                        *a = Arg::Address {
                            addr: Addr::Frame(*o),
                            slot: *slot,
                            writable: false,
                            held: crate::HeldArg::default(),
                        };
                    }
                }
            }
        });
    }
}

/// The frame with the pass counters of `body`'s counted loops: a word
/// right below the locals for each loop, nested loops one below the
/// other, loops that follow each other in the same word, whether or not
/// the code keeps the count in a register (codegen-patterns 2, "A loop's
/// counter"; OSINFO_$GET_SEG_TABLE `link #-4` with a word of locals and
/// two loops; in memory VTOC_$FREE_INDIRECT's at -68, DIR_$ALLOC_SPLIT_PAGE
/// 0xE4ECCC and 0xE4ECD6 the outer loop's at -122, the inner's at -124;
/// bead domain-pascal-2aso).  Over a longword index the counter is a
/// longword on a multiple of 4: PBU_$UNWIRE_USER_PAGES (locals 10, `link
/// #-16`) and REM_FILE_$GET_SEG_MAP (`link #-392`) are exact with it, and
/// PBU2_$WIRE, PBU2_$WIRE_MAP and PBU_$WIRE_SPECIAL nearer (Reported by
/// ../source; bead domain-pascal-uo2zd).
fn counter_slots(frame: u32, body: &[Stmt], words: bool) -> u32 {
    let mut low = frame;
    for s in body {
        let here = match &s.kind {
            // Both bounds constants: a word counts the passes, as the plain
            // `dbf` that closes such a loop does (Reported by domain-c:
            // cc.a88k INIT_SCHED, PFM_CLEANUP_CHECK `link #-16`; Verified:
            // /lib/pmlib copy_page_nz 0x296D0 `link #-24`, its outer count
            // 0x296E2 `move.w #255,D0`, the inner, `i to 255`, a longword;
            // bead domain-pascal-veh9d).  `words`: not in the kernel's
            // build, where REM_FILE_$GET_SEG_MAP (0..31) is exact without.
            StmtKind::For(l) if l.index.ty.width == Width::Long && !(words && counted_by_word(l)) => {
                frame.div_ceil(4) * 4 + 4
            }
            StmtKind::For(_) | StmtKind::Fill { .. } => frame.div_ceil(2) * 2 + 2,
            _ => frame,
        };
        low = low.max(here);
        for b in s.kind.bodies() {
            low = low.max(counter_slots(here, b, words));
        }
    }
    low
}

/// Whether the bounds of `l` are constants at most 65536 passes apart.
fn counted_by_word(l: &crate::ForLoop) -> bool {
    match (&l.from, &l.to) {
        (Expr::Const { value: a, .. }, Expr::Const { value: b, .. }) => a.abs_diff(*b) <= 0xFFFF,
        _ => false,
    }
}

pub(crate) fn with_slots(frame: u32, n: usize) -> u32 {
    if n == 0 {
        frame
    } else {
        frame.div_ceil(4) * 4 + 4 * n as u32
    }
}

/// Give every expression passed by address ([`Arg::Temp`]) its frame
/// temporary, and return the frame size with them (`frame` without).
///
/// The temporaries lie below every other frame object ("locals, result,
/// then temporaries", codegen-patterns 2: TONE_$ENABLE 0xE1ACE8 `link
/// #-8`, its status local at -4 and the temporary at -8), a call's in push
/// order (SIO_$INIT 0xE32C28/0xE32C42 `-8` then `-12`), a longword at a
/// multiple of 4.  A call's places are free again after it, and a new
/// temporary takes the place of its size freed last (codegen-patterns
/// 1.5, bead domain-pascal-ljhs8): SIO_$INIT -8 -12, then -12, -12, then
/// -12 -8 ...; TERM_$INIT 0xE32EBA -52 -56, -56 -52, -52 -56;
/// TIME_$SET_ITIMER two results at -8 and -0x10, the later single ones at
/// -0x10.  Only when none of its size is free does it go below the rest
/// (/etc/netmain_note a word at -2, then longwords at -8).  The word
/// skipped to align a longword is free too, taken after every freed one
/// (SR10.2 /sys/dm input DELETE_CHR: -110, then with it held -112, above
/// an 8-byte place at -120; /usr/apollo/bin/crp).
///
/// The temporaries receiving hidden-address results (`results`, by
/// number, [`RESULT_TEMPS`]) are placed the same way, as their call's
/// first argument, and so is a call passed on by address ([`Arg::Call`])
/// with its own temporaries, at its place in the outer call's push order;
/// their pseudo offsets, in the calls and in the copies out of them, are
/// replaced once all are placed.
///
/// `fresh`: no place is freed, as in the Apollo builds up to March 1988
/// (Reported by ../source: SR10.2 /com/uctnode msg_rr, `link #-132` with
/// four temporaries -120..-132 for two calls; the same source in ctnode, a
/// later build, `link #-120`; /etc/netmain get_data data_read_ptr, -44 to
/// -80 without a place taken twice).
fn assign_temps(body: &mut [Stmt], frame: u32, results: &[u32], fresh: bool) -> u32 {
    /// A place (size, distance below A6) and the result temporary in it.
    type Held = ((u32, u32), Option<usize>);
    /// The frame size so far with temporaries, and the hidden-address
    /// result temporaries ([`RESULT_TEMPS`]): their sizes and where they
    /// are placed.
    struct St<'r> {
        max: u32,
        results: &'r [u32],
        placed: Vec<Option<i32>>,
        /// The free places, by size, the next to be taken last.
        free: Vec<(u32, u32)>,
        /// The places of the calls in hand, with the result temporary each
        /// is.
        held: Vec<Held>,
        /// The places of results still to be read.
        live: Vec<Held>,
        /// The result temporaries named after the call at hand.
        read: Vec<bool>,
        fresh: bool,
        /// The calls placed so far.
        calls: usize,
    }
    impl St<'_> {
        /// A place for `n` bytes, for result temporary `result` if it is
        /// one: its distance below A6.
        fn take(&mut self, n: u32, align: u32, result: Option<usize>) -> u32 {
            let size = n.div_ceil(2) * 2;
            let place = match self.free.iter().rposition(|f| f.0 == size) {
                Some(k) => self.free.remove(k),
                None => {
                    let above = self.max;
                    self.max = (above + n).div_ceil(align) * align;
                    // The word between `above` and the object, if there is
                    // one: none above 14 bytes that start at 10.
                    if align == 4 && above % 4 == 2 && self.max - above == n + 2 && !self.fresh {
                        self.free.insert(0, (2, above + 2));
                    }
                    // Never more than the bytes down from `above`.
                    (size.min(self.max - above), self.max)
                }
            };
            self.held.push((place, result));
            place.1
        }
        fn take_result(&mut self, k: usize) {
            let place = self.take(self.results[k], 4, Some(k));
            self.placed[k] = Some(-(place as i32));
        }
        fn release(&mut self, places: Vec<Held>) {
            if !self.fresh {
                self.free.extend(places.into_iter().map(|h| h.0));
            }
        }
    }
    /// Places `c`'s temporaries and those of the calls in it, all held
    /// until `c` is made, and a result until it has been read.
    fn call(c: &mut Call, st: &mut St) {
        let held = st.held.len();
        args(c, st);
        let places = st.held.split_off(held);
        let (live, done) = places
            .into_iter()
            .partition(|h| h.1.is_some_and(|k| st.read[k]));
        st.live.extend::<Vec<_>>(live);
        st.release(done);
    }
    fn args(c: &mut Call, st: &mut St) {
        st.calls += 1;
        for a in c.args.iter_mut().rev() {
            match a {
                Arg::Temp { value, offset, .. } => {
                    let n = value.ty().bytes();
                    let align = if n >= 4 { 4 } else { 2 };
                    *offset = -(st.take(n, align, None) as i32);
                }
                // The temporary of a hidden-address result (`call`), the
                // call's first argument: placed as the others, in push
                // order, at a multiple of 4 (TIME_$SET_ITIMER
                // 0xE58EA8, 0xE58EB8: two 6-byte results at -8 and
                // -0x10).  The pseudo offset stays until every call is
                // placed (below).
                Arg::Address {
                    addr: Addr::Frame(o),
                    ..
                } if result_temp_index(*o).is_some() => {
                    let k = result_temp_index(*o).unwrap();
                    if st.placed[k].is_none() {
                        st.take_result(k);
                    }
                }
                // A hidden-address result passed on by address: the
                // inner call's temporaries, its result's among them, are
                // the outer call's at this point of the push order, so
                // that two such arguments get two places (TIME_$SET_ITIMER
                // 0xE58EA8 -8, 0xE58EB8 -0x10).
                Arg::Call { call: ic, .. } => args(ic, st),
                _ => {}
            }
        }
        for a in c.args.iter_mut() {
            match a {
                Arg::Value { value, .. } | Arg::Temp { value, .. } => {
                    expr(value, st);
                }
                Arg::Address { addr: a, .. } => addr(a, st),
                Arg::Call { .. } => {}
            }
        }
        if let Some(x) = c.pointer_mut() {
            expr(x, st);
        }
    }
    fn addr(a: &mut Addr, st: &mut St) {
        match a {
            Addr::Volatile { addr: a, .. } => addr(a, st),
            Addr::Indirect { base, .. } => expr(base, st),
            Addr::Index { base, index, .. } => {
                addr(base, st);
                expr(index, st);
            }
            Addr::Frame(_)
            | Addr::Enclosing(_)
            | Addr::Static(_)
            | Addr::OtherStatic { .. }
            | Addr::Symbol { .. }
            | Addr::Const(_) => {}
        }
    }
    fn expr(e: &mut Expr, st: &mut St) {
        match e {
            Expr::Const { .. } => {}
            Expr::Load { addr: a, .. } | Expr::Bits { addr: a, .. } | Expr::AddrOf(a) => {
                addr(a, st)
            }
            Expr::SetMember {
                elem: x, set: y, ..
            }
            | Expr::Binary { lhs: x, rhs: y, .. }
            | Expr::SetOp { lhs: x, rhs: y, .. } => {
                expr(x, st);
                expr(y, st);
            }
            Expr::SetMemberAt { elem, set: a, .. }
            | Expr::BitElem {
                index: elem,
                array: a,
                ..
            } => {
                expr(elem, st);
                addr(a, st);
            }
            Expr::Unary { operand: x, .. }
            | Expr::Convert { value: x, .. }
            | Expr::SetSr(x)
            | Expr::SetOf { elem: x, .. } => expr(x, st),
            Expr::Call { call: c, .. } => {
                call(c, st);
            }
            Expr::Test(c) => cond(c, st),
        }
    }
    fn cond(c: &mut Cond, st: &mut St) {
        match c {
            Cond::Compare { lhs, rhs, .. } => {
                expr(lhs, st);
                expr(rhs, st);
            }
            Cond::Test(e) | Cond::Odd(e) => expr(e, st),
            Cond::Not(x) => cond(x, st),
            Cond::AndThen(a, b) | Cond::OrElse(a, b) | Cond::And(a, b) | Cond::Or(a, b) => {
                cond(a, st);
                cond(b, st);
            }
            Cond::Block { lhs, rhs, .. } => {
                addr(lhs, st);
                addr(rhs, st);
            }
            Cond::SetEmpty { set, .. } => addr(set, st),
        }
    }
    fn new(max: u32, results: &[u32], fresh: bool) -> St<'_> {
        St {
            max,
            results,
            placed: vec![None; results.len()],
            free: Vec::new(),
            held: Vec::new(),
            live: Vec::new(),
            read: vec![false; results.len()],
            fresh,
            calls: 0,
        }
    }
    // Where each result temporary is named: the first and the last
    // statement ([`heads`]).  One in use when a loop is entered is in use
    // to the loop's end.
    let mut named: Vec<Option<(usize, usize)>> = vec![None; results.len()];
    if !results.is_empty() {
        let mut loops = Vec::new();
        heads(body, &mut Heads::default(), &mut loops, &mut |s, i| {
            for k in results_named(s) {
                named[k] = Some((named[k].map_or(i, |n| n.0), i));
            }
        });
        // Inner loops before outer ones, but a backward `goto`'s range may
        // cross others: until nothing changes.
        while loops.iter().fold(false, |more, &(from, to)| {
            named.iter_mut().flatten().fold(more, |more, n| {
                let extend = n.0 < from && n.1 >= from && n.1 < to;
                if extend {
                    n.1 = to;
                }
                more || extend
            })
        }) {}
    }
    let mut st = new(frame, results, fresh);
    heads(body, &mut Heads::default(), &mut Vec::new(), &mut |s, i| {
        // `stmt_calls_mut` visits a call after those made for its
        // arguments, which [`call`] places with it: only the calls that
        // are in no other are placed here.  `within`: each call's count of
        // calls, its own included.
        let mut within = Vec::new();
        let mut by_call = Vec::new();
        stmt_calls_mut(s, &mut |c| {
            let mut count = new(0, results, fresh);
            call(&mut c.clone(), &mut count);
            within.push(count.calls);
            by_call.extend((0..results.len()).filter(|&k| count.placed[k].is_some()));
        });
        let here = if results.is_empty() { Vec::new() } else { results_named(s) };
        for &k in &here {
            // Named again after this statement, or twice in it.
            let again = here.iter().filter(|&&x| x == k).count() > 1;
            st.read[k] = again || named[k].is_some_and(|n| n.1 > i);
            // Formed by this statement for a later call (a set).
            if st.placed[k].is_none() && !by_call.contains(&k) {
                st.take_result(k);
                let h = st.held.pop().expect("the place just taken");
                st.live.push(h);
            }
        }
        let mut outermost = vec![false; within.len()];
        let mut k = within.len();
        while k > 0 {
            outermost[k - 1] = true;
            k -= within[k - 1];
        }
        let mut outermost = outermost.into_iter();
        stmt_calls_mut(s, &mut |c| {
            if outermost.next() == Some(true) {
                call(c, &mut st);
            }
        });
        let (live, done) = std::mem::take(&mut st.live)
            .into_iter()
            .partition(|h| h.1.is_some_and(|k| named[k].is_some_and(|n| n.1 > i)));
        st.live = live;
        st.release(done);
    });
    // The result temporaries' pseudo offsets replaced: in the calls and in
    // the copies out of them.
    fn place(o: &mut i32, placed: &[Option<i32>]) {
        if let Some(k) = result_temp_index(*o) {
            // The displacement of a field in it kept.
            let d = *o - result_temp(k);
            *o = placed[k].expect("a result temporary is placed with its call") + d;
        }
    }
    fn copies(body: &mut [Stmt], placed: &[Option<i32>]) {
        for s in body.iter_mut() {
            stmt_calls_mut(s, &mut |c| {
                for a in &mut c.args {
                    if let Arg::Address {
                        addr: Addr::Frame(o),
                        ..
                    } = a
                    {
                        place(o, placed);
                    }
                }
            });
        }
        for s in body {
            match &mut s.kind {
                StmtKind::Copy {
                    src: Addr::Frame(o),
                    ..
                } => place(o, placed),
                StmtKind::If { then_, else_, .. } => {
                    copies(then_, placed);
                    copies(else_, placed);
                }
                StmtKind::Repeat { body, .. } | StmtKind::While { body, .. } => {
                    copies(body, placed)
                }
                StmtKind::For(l) => copies(&mut l.body, placed),
                StmtKind::Case {
                    arms, otherwise, ..
                } => {
                    for a in arms {
                        copies(&mut a.body, placed);
                    }
                    if let Some(o) = otherwise {
                        copies(o, placed);
                    }
                }
                _ => {}
            }
        }
    }
    if !results.is_empty() {
        copies(body, &st.placed);
        // Every other reference to a result temporary: the fields of a
        // `with` over a call's record result (`Cx::with_stmt`).
        crate::frame_offsets_mut(body, &mut |o| {
            if result_temp_index(*o).is_some() {
                place(o, &st.placed);
            }
        });
    }
    st.max
}

/// The statements in `s`, by body.
fn bodies_mut(s: &mut Stmt) -> Vec<&mut Vec<Stmt>> {
    match &mut s.kind {
        StmtKind::If { then_, else_, .. } => vec![then_, else_],
        StmtKind::Repeat { body, .. } | StmtKind::While { body, .. } => vec![body],
        StmtKind::For(l) => vec![&mut l.body],
        StmtKind::Case {
            arms, otherwise, ..
        } => arms.iter_mut().map(|a| &mut a.body).chain(otherwise).collect(),
        _ => Vec::new(),
    }
}

/// How far [`heads`] has come: the statements so far, and the labels
/// among them.
#[derive(Default)]
struct Heads {
    n: usize,
    labels: Vec<(u32, usize)>,
}

/// Call `f` for each statement of `body`, nested ones included, by itself
/// (the statements in it taken out) and with its number, in the order of
/// [`stmt_calls_mut`].  `loops`: the numbers of the first and the last
/// statement of each loop, inner loops first.
fn heads(
    body: &mut [Stmt],
    at: &mut Heads,
    loops: &mut Vec<(usize, usize)>,
    f: &mut dyn FnMut(&mut Stmt, usize),
) {
    for s in body {
        let mut nested: Vec<_> = bodies_mut(s).into_iter().map(std::mem::take).collect();
        let until = matches!(s.kind, StmtKind::Repeat { .. });
        if !until {
            f(s, at.n);
            at.n += 1;
        }
        let first = at.n;
        for b in &mut nested {
            heads(b, at, loops, f);
        }
        if until {
            f(s, at.n);
            at.n += 1;
        }
        match &s.kind {
            StmtKind::Repeat { .. } | StmtKind::While { .. } | StmtKind::For(_)
                if at.n > first =>
            {
                loops.push((first, at.n - 1))
            }
            StmtKind::Label(l) => at.labels.push((*l, at.n - 1)),
            // A backward `goto` closes a loop.
            StmtKind::Goto(l) => {
                if let Some(x) = at.labels.iter().find(|x| x.0 == *l) {
                    loops.push((x.1, at.n - 1));
                }
            }
            _ => {}
        }
        for (b, n) in bodies_mut(s).into_iter().zip(nested) {
            *b = n;
        }
    }
}

/// The result temporaries ([`RESULT_TEMPS`]) `s` names, one as often as it
/// is named.
fn results_named(s: &mut Stmt) -> Vec<usize> {
    let mut named = Vec::new();
    crate::frame_offsets_mut(std::slice::from_mut(s), &mut |o| {
        named.extend(result_temp_index(*o));
    });
    named
}

/// Lower one routine.  `uplevel`: the objects of its frame that its nested
/// routines reach ([`Function::uplevel_refs`]).
fn lower_routine(
    p: &Program,
    id: RoutineId,
    uplevel: &[(i32, u32)],
) -> Result<Function, Vec<Diagnostic>> {
    // For the driver's internal-error backstop (`diag::set_context`).
    let outer = dpc_syntax::diag::set_context(Some(p.routine(id).span));
    let f = lower_routine_in_context(p, id, uplevel);
    dpc_syntax::diag::set_context(outer);
    f
}

fn lower_routine_in_context(
    p: &Program,
    id: RoutineId,
    uplevel: &[(i32, u32)],
) -> Result<Function, Vec<Diagnostic>> {
    let r = p.routine(id);
    let mut errors = Vec::new();
    for name in [&r.code_section, &r.data_section] {
        if let Err(d) = check_section_name(name, r.span) {
            errors.push(d);
        }
    }
    // The data section whose block the routine's data base points at: a
    // nested routine inherits its enclosing routine's base (codegen-
    // patterns 4), so its top-level routine's; or that of the routine
    // around it entered from another code section (below), which has its
    // own section's.
    let mut top = r;
    while let Some(pid) = top.parent {
        if (p.pic || p.fp_args) && p.routine(pid).code_section != top.code_section {
            break;
        }
        top = p.routine(pid);
    }
    if let Some(pid) = r.parent {
        // ref 5.7.1, p. 5-25: nested routines inherit their outer
        // routine's sections unless they name their own.  One in another
        // code section, position-independent: called through a cell as any
        // routine of another section, its stub giving it its own
        // section's data, and the enclosing frame reached through the
        // dynamic link when only its parent calls it ([`Addr::Enclosing`];
        // [`set_static_links`]), through A1 otherwise: SR10.2 /lib/gprlib gpr_clear 0x1949A,
        // `movea.l (-164,A5),A0; jsr (A0)` at 0x195E8; gpr_bw_clear
        // 0x691E4 `movea.l A0,A5; movea.l (A6),A2` (gprlib gap 111, bead
        // domain-pascal-44df); /lib/gprlib blt 0x62602 `movea.l
        // (-244,A5),A0; movea.l A2,A1; jsr (A0)`, 0x625EA in one section
        // `movea.l A2,A1; bsr.w` (gap 177, bead domain-pascal-26ll).  In a unit with absolute addresses: not
        // seen.  On aarch64 an ordinary call, with the static link.
        if !p.pic && !p.fp_args && p.routine(pid).code_section != r.code_section {
            errors.push(unsupported(
                r.span,
                "a nested routine in another code section than its enclosing routine is",
            ));
        }
    }
    let data_section = top.data_section.clone();
    // A static variable of another data section than the routine's is
    // [`Addr::OtherStatic`] ([`var_addr`]; codegen-patterns 4, 11: such
    // data is reached from its block's absolute address, PROC1_$INIT
    // 0xE2F95C in OS_INIT_PROC `movea.l #0xE254E8,A0`, PROC1_'s WIRED_DATA
    // block, then `(0xc40,A0)`).
    let _scope = DataSectionScope::enter(&data_section);
    let o = &r.options;
    for (on, name) in [
        // aarch64: the emitter saves every preserved register.
        (o.abnormal && !p.fp_args, "options(abnormal)"),
        (o.noreturn, "options(noreturn)"),
        (o.nosave, "options(nosave)"),
    ] {
        if on {
            errors.push(unsupported(r.span, format!("{name} is")));
        }
    }
    // A result through a hidden address (codegen-patterns 3, "Record
    // results over 4 bytes") comes back in no register: for the selector
    // the function is a procedure whose first argument slot holds the
    // result's address (listed in [`Function::address_params`]).
    let hidden = is_hidden_result(r);
    let result = match &r.result {
        None => None,
        Some(_) if hidden => None,
        Some(res) => match result_spec(p, r, res) {
            Ok(s) => Some(s),
            Err(d) => {
                errors.push(d);
                None
            }
        },
    };
    // A function whose result type was just reported is not lowered
    // further: its result assignment would only repeat that error.
    let (mut body, with_temps, elem_temps, with_slot_of, result_temps) =
        if r.result.is_some() && result.is_none() && !hidden {
            (Vec::new(), Vec::new(), 0, Vec::new(), Vec::new())
        } else {
            match lower_body(p, id, r, result, uplevel) {
                Ok(b) => b,
                Err(d) => {
                    errors.push(d);
                    (Vec::new(), Vec::new(), 0, Vec::new(), Vec::new())
                }
            }
        };
    if !hidden {
        constant_result_at_exit(&mut body, r.span);
    }
    // The floating point temporaries right below the frame's objects,
    // the calls' temporaries below them ([`real::place_temps`]).
    settle_transfers(&mut body);
    drop_transfer_marks(&mut body);
    // Not with a floating point coprocessor: a sequence's temporaries are
    // its registers there ([`fpregs`]), gone after it.
    if !p.native_reals {
        keep::keep_values(&mut body, uplevel);
    }
    // An index nothing reads lies in its loop's counter's word
    // (`dpc-sema`, `place_counts`), reserved though the loop be gone.
    let indices = r.frame_vars.iter().filter_map(|&v| match p.var(v).storage {
        Storage::Frame { offset } => Some(offset.min(0).unsigned_abs()),
        _ => None,
    });
    let counted = indices.fold(counter_slots(
        r.frame_size,
        &body,
        p.compiler_revision.is_some(),
    ), u32::max);
    let with_slot_of = with_slot_of
        .into_iter()
        .map(|(t, k)| (t, -(with_slots(counted, k + 1) as i32)))
        .collect();
    let frame = real::place_temps(&mut body, with_slots(counted, elem_temps));
    // Up to March 1988 no call reuses another's temporaries
    // ([`assign_temps`]).
    // Natively, a call that may come back a second time needs what was put
    // in the temporaries for the call it is an argument of (ref 5.5.6, p.
    // 5-19; tests/exec-user/abnormal_args.pas; bead domain-pascal-l8rpl).
    let fresh = dates::own_temporaries(p.compiler_date)
        || (p.fp_args && {
            let twice: std::collections::HashSet<String> = p
                .routines
                .iter()
                .filter(|r| r.options.abnormal || crate::TWICE.contains(&r.symbol.to_ascii_lowercase().as_str()))
                .map(|r| r.symbol.clone())
                .collect();
            !twice.is_empty() && crate::constprop::calls_in_arguments(&body, &twice)
        });
    let frame_size = assign_temps(&mut body, frame, &result_temps, fresh);
    set_call_sections(p, &r.code_section, &r.data_section, &mut body, None);
    if hidden && r.parent.is_some() {
        let mut up = Vec::new();
        let mut calls = Vec::new();
        for st in &body {
            stmt_enclosing(st, &mut up);
            stmt_calls(st, &mut calls);
        }
        let nested_call = calls.iter().any(|c| {
            matches!(&c.callee, Callee::Local(sym) if routine_parent(p, sym).is_some())
        });
        if !up.is_empty() || nested_call {
            if let Err(d) = best_effort(r.span, HIDDEN_NESTED) {
                errors.push(d);
            }
        }
    }
    let (param_copies, char_copies) = param_copies(p, r).unwrap_or_else(|d| {
        errors.push(d);
        (Vec::new(), Vec::new())
    });
    // The arrays of char among them: copied byte by byte by the body's
    // first statements ([`param_copies`]).
    body.splice(0..0, char_copies);
    if !errors.is_empty() {
        return Err(errors);
    }
    let large_statics_from = p
        .large_statics
        .iter()
        .find(|(s, _)| *s == data_section)
        .and_then(|&(_, o)| i32::try_from(o).ok());
    let static_arrays: Vec<(i32, u32)> = p
        .vars
        .iter()
        .filter_map(|v| match &v.storage {
            Storage::Static { section, offset, .. }
                if *section == data_section
                    && matches!(p.types.kind(v.ty), TypeKind::Array { .. }) =>
            {
                Some((*offset as i32, p.types.size(v.ty)))
            }
            _ => None,
        })
        .collect();
    let rev_8_7_127 = p.compiler_revision.as_deref() == Some("8.7.127");
    Ok(Function {
        symbol: r.symbol.clone(),
        global: r.global,
        code_section: r.code_section.clone(),
        data_section,
        counters_below: -((r.frame_size.div_ceil(2) * 2) as i32),
        frame_size,
        big_locals: r.big_locals.clone(),
        big_bytes: r.big_bytes,
        result,
        result_slot: r.result.as_ref().and_then(|res| res.var).and_then(|v| {
            match p.var(v).storage {
                dpc_sema::Storage::Frame { offset } => Some(offset),
                _ => None,
            }
        }),
        // Decided once every routine is lowered (`set_loads_data_base`).
        loads_data_base: false,
        calls_abnormal: false,
        double_locals: if p.native_reals { double_locals(p, r, uplevel) } else { Vec::new() },
        fp_held: 0,
            result_in_frame: false,
        has_data_base: false,
        data_absolute: false,
        value_params: value_params(p, r),
        // The hidden result address first: it is argument 1.
        address_params: r
            .result
            .as_ref()
            .and_then(|res| res.var)
            .and_then(|v| match p.var(v).storage {
                dpc_sema::Storage::HiddenResult { slot } => Some(slot),
                _ => None,
            })
            .into_iter()
            .chain(
                r.params
                    .iter()
                    .filter(|prm| prm.passing() == Passing::ByAddress)
                    .map(|prm| prm.value_offset),
            )
            .collect(),
        scalar_locals: scalar_locals(p, r, uplevel),
        nesting: r.parent.map(|pid| Nesting {
            parent: p.routine(pid).symbol.clone(),
            // Decided once every routine is lowered (`set_static_links`).
            link: StaticLink::CallerFrame,
        }),
        uplevel_refs: uplevel.to_vec(),
        // Listed once every routine is lowered (`set_body_statics`).
        body_statics: Vec::new(),
        univ_locals: univ_locals(p, r),
        plain_result: r.result.as_ref().is_some_and(|res| {
            register_scalar(p, res.ty).is_some() && !is_univ(p, res.ty)
        }),
        result_in_both: r.result.as_ref().is_some_and(|res| res.reg == ResultReg::AddressAndData),
        in_program: p.is_program || p.program_forms,
        compiler_date: p.compiler_date,
        section_cells: pic_section_cells(p),
        compiler_revision: p.compiler_revision.clone(),
        open_statics: open_statics(p, r),
        redundant_zero_test: p.redundant_zero_test,
        // Rev 8.7.127's modules too (/lib/pmlib 16 sites of 18, /lib/streams
        // 20 of 21, Reported by ../source; 33 routines nearer and 3 further
        // of ../source's units; bead domain-pascal-9cri9).
        call_compare_scc: p.is_program || p.program_forms || rev_8_7_127,
        case_labels_reversed: p.is_program || p.program_forms,
        pic: p.pic,
        wide_word_sums: (p.is_program || p.program_forms)
            && p.compiler_revision.as_deref() == Some("8.7.10"),
        large_statics_from,
        static_arrays,
        // A record under `c_param` that arrives in floating point
        // registers (an HFA, `ParamConv::record`): one per member, at the
        // member's place in the record's home.
        fp_params: r
            .params
            .iter()
            .flat_map(|prm| {
                let (count, size) = match prm.conv.record {
                    Some(dpc_sema::conv::RecordArg::FpRegs { count, size }) => (count, size),
                    _ => (1, p.types.size(prm.ty)),
                };
                prm.fp_reg.into_iter().flat_map(move |k| {
                    (0..count).map(move |j| (prm.value_offset + (j * size) as i32, k + j as u8, size))
                })
            })
            .collect(),
        real_result: real_result(p, r),
        hidden_result: r
            .result
            .as_ref()
            .filter(|res| p.native_record_results && res.reg == ResultReg::Hidden)
            .map(|res| Aggregate {
                size: p.types.size(res.ty),
                floats: p.types.float_aggregate(res.ty),
            }),
        heading: p.call_headings.then(|| {
            let params = r.params.iter().map(|q| (&q.conv, q.ty));
            heading(p, params, r.result.as_ref().map(|res| (res.reg, res.ty)), usize::MAX)
        }),
        param_copies,
        with_temps,
        with_slot_of,
        nonlocal_labels: Vec::new(),
        data_base_slot: None,
        body,
        span: r.span,
    })
}

/// A real function result's size when the target returns it in a
/// floating point register ([`Function::real_result`]): on a target with
/// floating point argument registers, a `real` or `double` result in the
/// data register.
fn real_result(p: &Program, r: &Routine) -> Option<u32> {
    let res = r.result.as_ref()?;
    if !p.fp_args || !matches!(res.reg, dpc_sema::conv::ResultReg::Data) {
        return None;
    }
    matches!(p.types.kind(p.types.canon(res.ty)), TypeKind::Real { .. })
        .then(|| p.types.size(res.ty))
}

/// Turn every call in `body` of a routine of this unit in another code
/// section than `caller_section` into [`Callee::Section`] (`jsr abs.l`):
/// `bsr` never crosses a map segment in the image, and all 191 calls
/// between the segments of one module are `jsr abs.l` (codegen-patterns
/// 1.6, 11; PROC1_$INIT 0xE2F9EC, AST_$ACTIVATE_ASTE_CANNED 0xE2F350).
/// Statement calls and calls in expressions alike (bead
/// domain-pascal-86o).
///
/// A position-independent unit's nested routines only once the static links
/// are decided, the unit's `cells` then given: [`set_static_links`] knows a
/// callee by name.
fn set_call_sections(
    p: &Program,
    caller_section: &str,
    caller_data: &str,
    body: &mut [Stmt],
    cells: Option<&std::collections::HashMap<(String, String), i32>>,
) {
    for s in body.iter_mut() {
        stmt_calls_mut(s, &mut |c| {
            if let Callee::Local(sym) = &c.callee {
                let other = p.routines.iter().any(|r| {
                    &r.symbol == sym
                        && !r.external
                        && r.body.is_some()
                        && r.code_section != caller_section
                        && (cells.is_some() || !(p.pic || p.fp_args) || r.parent.is_none())
                });
                if other {
                    // Position-independent: through the routine's cell
                    // (`lower/pic.rs`; its stub the `lea` form).
                    // The cell of the caller's own data section's region.
                    let cell = p.pic.then(|| match cells {
                        Some(cells) => cells.get(&(caller_data.to_string(), sym.clone())).copied(),
                        None => PIC_REGION.with(|r| {
                            r.borrow_mut().as_mut().map(|r| r.get_mut(caller_data).cell(sym))
                        }),
                    });
                    c.callee = match cell.flatten() {
                        Some(o) => Callee::Pointer(Box::new(Expr::Load {
                            addr: Addr::Static(o),
                            ty: ptr_scalar(p),
                        })),
                        None => Callee::Section(sym.clone()),
                    };
                }
            }
        });
    }
}

/// The ordinal of a boolean (0 or 0xFF, ref 3.5.3) as an unsigned byte, 0 or
/// 1: its top bit, `lsr.b #7`, which the caller widens into a cleared
/// register (SIO2681_$SET_LINE 0xE1D2F0..0xE1D2FC `smi D1; clr.w D5; lsr.b
/// #7,D1; move.b D1,D5`; Rev 8.89, cc.m68k 0xD52E4, cc.a88k 0xB46B6 `lsr.b
/// #7,D1; clr.l D2; move.b D1,D2` and 58 more; bead domain-pascal-6zsaq).
fn boolean_ordinal(x: Expr) -> Expr {
    let ub = Scalar::unsigned(Width::Byte);
    let v = match x {
        Expr::Load { addr, .. } => Expr::Load { addr, ty: ub },
        x => Expr::Convert {
            value: Box::new(x),
            ty: ub,
            in_place: false,
        },
    };
    Expr::Binary {
        op: IrBinOp::Shr,
        lhs: Box::new(v),
        rhs: Box::new(Expr::Const { value: 7, ty: ub }),
        ty: ub,
    }
}

/// The blocks of the data sections where the unit has no static data but a
/// routine that loads A5 in always mode (`--a5-always`,
/// `--a5-always-from`): an empty [`DataArea`], which the m68k emitter makes
/// 4 zero bytes with A5 after them (codegen-patterns 4, 18 segments of the
/// SAU2: PROC2 in OS_INIT_DATA 0xE35030, PROC2_$INIT 0xE303E0 `lea
/// 0xE35034,A5`; bead domain-pascal-yoaq).  Pascal Rev 8.89: wherever an
/// exported routine has a body (DOMAIN C 6.9: all 165 exported routines of
/// the units found to declare no data load A5, and its units' A5 values lie
/// 4 apart at the least, 15 times in cc.m68k and 44 in cc.a88k).
fn add_empty_blocks(fs: &[Function], data: &mut Vec<DataArea>, db: &DataBaseOptions) {
    let named = |names: &[String], f: &Function| {
        names.iter().any(|n| f.symbol.eq_ignore_ascii_case(n))
    };
    for (i, f) in fs.iter().enumerate() {
        let from = || {
            fs[..=i]
                .iter()
                .any(|g| g.code_section == f.code_section && named(&db.always_from, g))
        };
        let rev889 = f.global && f.compiler_revision.as_deref() == Some("8.89");
        if f.is_empty_procedure() || !(named(&db.always, f) || rev889 || (f.global && from())) {
            continue;
        }
        if !data.iter().any(|a| a.section == f.data_section) {
            data.push(DataArea {
                section: f.data_section.clone(),
                size: 0,
                globals: Vec::new(),
                init: Vec::new(),
            });
        }
    }
}

/// Decide [`Function::loads_data_base`] and [`Function::data_absolute`]
/// for every routine of the unit (codegen-patterns 4; on m68k `lea
/// <area>.l,A5` after saving A5).
///
/// Survey of the image (`tools/a5survey.py`; compiled code only), where a
/// routine "uses" the data when it has an `(..,A5..)` operand, directly or
/// through a module-local callee that does not load A5 itself (a call to
/// a routine that loads A5 itself is not a use):
///
/// - An exported routine that uses its unit's data loads A5 (628 `S`
///   routines, e.g. PROC1_$GET_LOADAV 0xE14BC0); through a callee:
///   LOG_$READ 0xE17806, whose worker 0xE17778 reads `(0x14,A5)`.
/// - Module-local routines inherit A5 (0xE17778); `internal` routines
///   (ref 5.5.4) are taken to be such workers.
/// - An exported routine that does not use the data: in "used mode" it
///   does not load A5 (196 `n`, PROC1_$TST_LOCK 0xE148CA), in "always
///   mode" it does (213 `s`, SMD_$BUSY_WAIT 0xE1D8A4).  The mode runs
///   over stretches of a segment and is not recorded in the source, so
///   it is an option ([`DataBaseOptions`]): used mode by default.
/// - A bare-`rts` routine never loads A5 (SMD_$PUTC 0xE1D89C).
/// - Pascal Rev 8.89: every exported routine of a unit with data, used or
///   not (Reported by domain-c: of cc.m68k's routines called from another
///   unit 644 load it and 8 do not; htm_$bucket 0x68ABE; 1741 of 1741 of
///   its translated units' exported routines with a body, and 165 of 165
///   in units without data, [`add_empty_blocks`]; bead
///   domain-pascal-m8q6a).
/// - `main`, the routine of a main program's action part: below.
///
/// Errors: a name that is not a routine of the unit; always mode in a
/// unit without static data (A5 would point at a 4-byte block with A5 at
/// its end, which is not covered); a routine in both the `always` and
/// the `absolute` list; an empty procedure in either; an `internal`
/// routine in the `absolute` list (not seen); an absolute routine that
/// does not address the data, or reaches it through a callee that
/// inherits A5 (which would see the caller's A5).
///
/// Position-independent (`--pic`): a statement the target compiles with a
/// run-time call (M$ARITH's), whose cell is below A5, uses the data base
/// too; `runtime` holds those statements' spans, from a first compile
/// (`Program::pic_runtime_calls`).  Reported by ../source: SR10.2
/// /lib/kslib cal_$weekday 0x13550 `movem.l D2-D3/A5,-(SP); movea.l
/// A0,A5`, its only A5 uses the two `mod`s' `movea.l (-200,A5),A0; jsr
/// (A0)` (M$OIS$WLW).
///
/// Position-independent, `celled`: the cells of routines, with the data
/// section whose region holds each.  A routine with a cell in the region
/// of another data section is called through it from a routine of that
/// section, its stub putting its own data section's base in A0: an
/// `internal` one is an entry like those above and sets A5 from A0, and
/// a routine of its own section calling it sets its own A5 to pass
/// (Reported by ../source: SR10.2 /lib/kslib close_handle 0x14412
/// `movea.l A0,A5`, internal in fork_code and called from mbx_$close in
/// .text through its cell; its fork_code callers mbx_$close_fork 0x1492C
/// and mbx_$release 0x14958 set their own and pass it, `movea.l A5,A0;
/// bsr`).  A cell in its own data section's region (a call from another
/// code section with the same data section) does not make it an entry:
/// SR10.2 /lib/awslib rm's init_rm 0x9C4C, in another code section than
/// its caller, keeps the inherited A5 (`movea.l (-296,A5),A0` at entry).
///
/// `passed` ([`passed_routines`]): a program's routine whose address is
/// taken may be called from another unit, so it is an entry too (an
/// `internal` one's cannot be taken, ref 3.13.3, p. 3-50; Reported by
/// domain-c: cc.m68k's do_lex_for_listings 0x5A380 `pea (A5); lea
/// 0x1498c4,A5`, passed by address, where the program's other routines
/// inherit A5; bead domain-pascal-3gz6u).
fn set_loads_data_base(
    fs: &mut [Function],
    data: &[DataArea],
    db: &DataBaseOptions,
    main: Option<&str>,
    runtime: &std::collections::HashSet<Span>,
    celled: &std::collections::HashSet<(String, String)>,
    passed: &std::collections::HashSet<String>,
) -> Result<(), Vec<Diagnostic>> {
    let fsr: &[Function] = fs;
    let mut errors = Vec::new();
    let find = |name: &str| fsr.iter().position(|f| f.symbol.eq_ignore_ascii_case(name));
    let mut always = vec![false; fsr.len()];
    let mut absolute = vec![false; fsr.len()];
    for (opt, names, set) in [
        ("--a5-always", &db.always, &mut always),
        ("--a5-absolute", &db.absolute, &mut absolute),
    ] {
        for name in names {
            match find(name) {
                Some(i) => set[i] = true,
                None => errors.push(Diagnostic::error_nopos(format!(
                    "{opt}: no routine `{name}` in this unit"
                ))),
            }
        }
    }
    // "Always mode" from each named routine on, in the unit's order within
    // its code section: one switch per map segment (codegen-patterns 4),
    // and a code section of a unit is one segment.
    let mut always_mode = vec![false; fsr.len()];
    let mut switched: Vec<&str> = Vec::new();
    for name in &db.always_from {
        let Some(k) = find(name) else {
            errors.push(Diagnostic::error_nopos(format!(
                "--a5-always-from: no routine `{name}` in this unit"
            )));
            continue;
        };
        let sec = fsr[k].code_section.as_str();
        if switched.contains(&sec) {
            errors.push(Diagnostic::error_nopos(format!(
                "--a5-always-from: two routines of code section `{sec}`; each code section \
                 switches at most once"
            )));
        }
        switched.push(sec);
        for i in k..fsr.len() {
            if fsr[i].code_section == sec {
                always_mode[i] = true;
            }
        }
    }
    for (i, f) in fsr.iter().enumerate() {
        if always[i] && absolute[i] {
            errors.push(Diagnostic::error_nopos(format!(
                "`{}` is in both --a5-always and --a5-absolute",
                f.symbol
            )));
        }
        if (always[i] || absolute[i]) && f.is_empty_procedure() {
            errors.push(Diagnostic::error(
                f.span,
                format!(
                    "{}: `{}` is an empty procedure, compiled to a bare `rts`, which never loads \
                     or addresses the data base (codegen-patterns 2)",
                    if always[i] {
                        "--a5-always"
                    } else {
                        "--a5-absolute"
                    },
                    f.symbol
                ),
            ));
        }
        if absolute[i] && !f.global {
            errors.push(Diagnostic::error(
                f.span,
                format!(
                    "--a5-absolute: `{}` is an internal routine (it inherits the data base; \
                     absolute addressing is seen only in exported routines, codegen-patterns 4)",
                    f.symbol
                ),
            ));
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    // Which routines use the data, directly or through internal callees
    // that inherit it; a fixpoint over the call graph.
    let direct: Vec<bool> = fs
        .iter()
        .map(|f| {
            let mut calls_runtime = false;
            if f.pic && !runtime.is_empty() {
                crate::visit_stmts(&f.body, &mut |s| calls_runtime |= runtime.contains(&s.span));
            }
            calls_runtime || f.body.iter().any(stmt_uses_static)
        })
        .collect();
    let callees: Vec<Vec<String>> = fs
        .iter()
        .map(|f| {
            let mut c = Vec::new();
            for st in &f.body {
                local_callees(st, &mut c);
            }
            c
        })
        .collect();
    let index = |sym: &str| fsr.iter().position(|g| g.symbol == sym);
    // An `internal` top-level routine that a routine of another data
    // section calls cannot inherit the caller's base, which points at
    // another block (or at none): it sets up its own like an exported
    // routine.  The image's unnamed routines that load A5 are called with
    // `jsr abs.l` from another code section of their module (21 of 26,
    // codegen-patterns 4: 0xE14B12 in WIRED_PROC, from PROC1_$INIT
    // 0xE2F9EC in OS_INIT_PROC, loads PROC1_'s WIRED_DATA block 0xE254E8;
    // 0xE0250C, from AST_$ACTIVATE_ASTE_CANNED, loads AST_'s 0xE1DC80).
    let mut entry: Vec<bool> = fsr
        .iter()
        .map(|f| {
            f.pic
                && celled.iter().any(|(sec, sym)| *sym == f.symbol && *sec != f.data_section)
                || passed.contains(&f.symbol)
        })
        .collect();
    for (i, cs) in callees.iter().enumerate() {
        for sym in cs {
            if let Some(j) = index(sym) {
                if fsr[j].nesting.is_none() && fsr[j].data_section != fsr[i].data_section {
                    entry[j] = true;
                }
            }
        }
    }
    // A callee inherits the data base unless it is exported, in the
    // `always` list or such an entry (it loads its own; a call to it is
    // not a use).
    let inherits = |j: usize| !fsr[j].global && !always[j] && !entry[j];
    let mut uses = direct.clone();
    loop {
        let mut changed = false;
        for i in 0..fsr.len() {
            if uses[i] {
                continue;
            }
            let through = callees[i]
                .iter()
                .any(|sym| index(sym).is_some_and(|j| inherits(j) && uses[j]));
            if through {
                uses[i] = true;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    for i in 0..fsr.len() {
        if !absolute[i] {
            continue;
        }
        let f = &fsr[i];
        let through = callees[i]
            .iter()
            .any(|sym| index(sym).is_some_and(|j| inherits(j) && uses[j]));
        if through {
            errors.push(Diagnostic::error(
                f.span,
                format!(
                    "--a5-absolute: `{}` calls an internal routine that uses the unit's data \
                     through the inherited data base, which it would not have loaded",
                    f.symbol
                ),
            ));
        } else if !direct[i] {
            errors.push(Diagnostic::error(
                f.span,
                format!(
                    "--a5-absolute: `{}` does not address the unit's static data",
                    f.symbol
                ),
            ));
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    // Whether routine `i`'s data section has a block of this unit.
    let has_data = |i: usize| data.iter().any(|a| a.section == fsr[i].data_section);
    let has: Vec<bool> = (0..fsr.len()).map(has_data).collect();
    for (i, f) in fs.iter_mut().enumerate() {
        f.data_absolute = absolute[i];
        f.loads_data_base = if f.is_empty_procedure() || absolute[i] {
            false
        } else if always[i] {
            true
        } else if !f.global && !entry[i] {
            false
        } else if main == Some(f.symbol.as_str()) {
            // A main program with data loads its base: all 76 /com programs
            // with a `link` entry and a .data section do (/com/acl 0x8EE0).
            has[i]
        } else {
            uses[i] || ((always_mode[i] || f.compiler_revision.as_deref() == Some("8.89")) && has[i])
        };
        // A routine that inherits the base and uses the data has callers
        // that use it too (`uses` is closed over the calls of inheriting
        // callees), so each of them has it: by induction, the loading
        // routine up the chain has loaded it.
        f.has_data_base =
            f.loads_data_base || (uses[i] && has[i] && !absolute[i] && !f.is_empty_procedure());
    }
    // Position-independent: an exported routine that calls one of its
    // unit's routines setting their A5 from A0 sets its own, to pass it
    // (`movea.l A5,A0; bsr`; Reported by ../source: SR10.2
    // /com/send_alarm's remote_$netstat 0x890C, a wrapper with no other
    // use of A5); one that never touches A5 sets nothing (prf_dia
    // set_proc_name, 14 such routines; evidence/com/pic-survey).
    loop {
        let mut changed = false;
        for i in 0..fs.len() {
            if !fs[i].pic || !(fs[i].global || entry[i]) || fs[i].loads_data_base || absolute[i] {
                continue;
            }
            // A forward `bsr` to an exported routine of the unit passes A5
            // whatever the callee does (`dpc-m68k` crossjump
            // `pass_a5_in_a0`, bead domain-pascal-2m4r), so the caller sets
            // its own too: gdm_$$plane_txt_aa_i2 0x33E18 `movem.l
            // A2/A5,-(SP); movea.l A0,A5` ... `movea.l A5,A0; bsr` to
            // gdm_$$plane_aa_text, which uses no data (Reported by
            // ../source, /lib/gprlib gap 28; bead domain-pascal-5703).
            let passes = callees[i].iter().any(|sym| {
                fs.iter().position(|g| g.symbol == *sym).is_some_and(|j| {
                    ((fs[j].global || entry[j] || always[j]) && fs[j].loads_data_base)
                        || (j > i && fs[j].global && fs[j].code_section == fs[i].code_section)
                })
            });
            if passes {
                fs[i].loads_data_base = true;
                fs[i].has_data_base = true;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    Ok(())
}

/// [`Module::outside_internal_calls`]: the calls of top-level `internal`
/// routines with no body in the unit (ref 5.2, p. 5-4: "Internal routines
/// can be called only within the same compilation unit in which they are
/// defined"), the first per symbol, with the innermost statement that
/// holds it.
fn outside_internal_calls(p: &Program, functions: &[Function]) -> Vec<(String, Span)> {
    let names: Vec<&str> = p
        .routines
        .iter()
        .filter(|r| r.parent.is_none() && r.options.internal && r.body.is_none())
        .map(|r| r.symbol.as_str())
        .collect();
    fn walk(body: &[Stmt], names: &[&str], out: &mut Vec<(String, Span)>) {
        for s in body {
            let mut all = Vec::new();
            stmt_calls(s, &mut all);
            let mut inner = Vec::new();
            for b in s.kind.bodies() {
                for st in b {
                    stmt_calls(st, &mut inner);
                }
            }
            for c in all {
                if inner.iter().any(|i| std::ptr::eq(*i, c)) {
                    continue;
                }
                if let Callee::External(sym) = &c.callee {
                    if names.contains(&sym.as_str()) && !out.iter().any(|(n, _)| n == sym) {
                        out.push((sym.clone(), s.span));
                    }
                }
            }
            for b in s.kind.bodies() {
                walk(b, names, out);
            }
        }
    }
    let mut out = Vec::new();
    if !names.is_empty() {
        for f in functions {
            walk(&f.body, &names, &mut out);
        }
    }
    out
}

/// The nested ones of [`passed_routines`].
fn nested_passed(p: &Program) -> std::collections::HashSet<String> {
    let mut all = passed_routines(p, &[]);
    all.retain(|s| routine_parent(p, s).is_some());
    all
}

/// The routines whose address the unit takes, in a statement or as an
/// initial value.
fn passed_routines(p: &Program, data: &[DataArea]) -> std::collections::HashSet<String> {
    let mut out = std::collections::HashSet::new();
    for r in &p.routines {
        if let Some(b) = &r.body {
            walk_body(&b.stmts, &mut |e, _| {
                if let ExprKind::RoutineAddr(r) = e.kind {
                    out.insert(p.routine(r).symbol.clone());
                }
            });
        }
    }
    for i in data.iter().flat_map(|d| &d.init) {
        if let crate::InitValue::Address(crate::InitAddr::Symbol { name, .. }) = &i.value {
            out.insert(name.clone());
        }
    }
    out
}

/// The symbols of this unit's routines that `s` calls ([`Callee::Local`]),
/// as statements or inside expressions.
fn local_callees(s: &Stmt, out: &mut Vec<String>) {
    let mut calls = Vec::new();
    stmt_calls(s, &mut calls);
    for c in calls {
        if let Callee::Local(sym) | Callee::Section(sym) = &c.callee {
            out.push(sym.clone());
        }
    }
}

/// The frame slot `a` names itself.
fn frame_slot(a: &Addr) -> Option<i32> {
    match a {
        Addr::Frame(o) => Some(*o),
        _ => None,
    }
}

/// The objects (offset, size) among those `pick` selects, frame slots
/// ([`frame_slot`]) or the unit's statics, that must stay in memory because a
/// call of an `abnormal` routine may return again, through a cleanup
/// handler, with the registers it had when called (ref 5.5.6, p. 5-19:
/// "careful about optimizing around any cleanup handler"): those
/// mentioned both before and after such a call, a loop around the call
/// counting as both, and those live at its return ([`read_after_return`]).  `None`: every one (a label before the end of such a call,
/// whose jumps this does not follow).  A local first set after the call
/// is read on the handler path all the same where that path jumps past the
/// set: /lib/kslib mbx_open's worker reads `no_rchan` and `rch` at its
/// label, both in the frame (0xDC64 `st (-766,A6)`, 0xDE84 `clr.w
/// (-760,A6)`; bead domain-pascal-255s9).
///
/// The kernel: across a call of FIM_$CLEANUP no register holds a value
/// but its D0 result, in all 23 compiled routines that call it
/// (codegen-patterns 9, "abnormal"), and a local first set after the
/// call is held in a register: XNS_ERROR_$SEND 0xE17A2E keeps the byte
/// set before the call in the frame (`clr.b (-58,A6)` 0xE17A4C, `st
/// (-58,A6)`) but the header pointer set after it in A2 (0xE17A92
/// `movea.l D0,A2`).  Reported by ../source: SR10.2 /lib/kslib
/// mbx_openu_package 0xDB9A reads `ch` (-758,A6) and `mbx` (-748,A6)
/// from the frame at every use, its handler path testing them (0xDC30
/// `tst.w (-758,A6)`, 0xDC38).
///
/// A program's own variables are the same (Reported by ../source: SR10.2
/// /sys/dm/dm's main body keeps both of its variables that cross
/// pfm_$cleanup in the data block, 0x203DC `clr.l (2264,A5)`, 0x209AC
/// `addq.w #1,(2348,A5)`; bead domain-pascal-lkmo4).
fn live_across_abnormal(
    body: &[Stmt],
    data: &str,
    names: &std::collections::HashSet<String>,
    cells: &std::collections::HashSet<(String, i32)>,
    pick: &dyn Fn(&Addr) -> Option<i32>,
    result: Option<(i32, u32)>,
) -> Option<Vec<(i32, u32)>> {
    // Per position: the frame objects mentioned there; the calls'
    // positions, each with the range of positions of its outermost
    // enclosing loop (or its own position).
    struct W<'a> {
        data: &'a str,
        names: &'a std::collections::HashSet<String>,
        cells: &'a std::collections::HashSet<(String, i32)>,
        pick: &'a dyn Fn(&Addr) -> Option<i32>,
        objs: Vec<Vec<(i32, u32)>>,
        calls: Vec<(usize, usize, usize)>,
        /// The first label's position.
        label: Option<usize>,
    }
    impl W<'_> {
        fn calls(&self, s: &Stmt) -> bool {
            let one = std::slice::from_ref(s);
            crate::constprop::calls_any(one, self.names) || calls_through_cells(one, self.data, self.cells)
        }
        /// The statement's own conditions and addresses, not those of the
        /// statements nested in it.
        fn shallow(s: &Stmt) -> Stmt {
            Stmt {
                kind: match &s.kind {
                    StmtKind::If { cond, .. } => StmtKind::If { cond: cond.clone(), then_: vec![], else_: vec![] },
                    StmtKind::While { cond, .. } => StmtKind::While { cond: cond.clone(), body: vec![] },
                    StmtKind::Repeat { until, .. } => StmtKind::Repeat { body: vec![], until: until.clone() },
                    StmtKind::For(l) => StmtKind::For(crate::ForLoop { body: vec![], ..l.clone() }),
                    StmtKind::Case { selector, .. } => StmtKind::Case {
                        selector: selector.clone(),
                        arms: vec![],
                        otherwise: None,
                    },
                    k => k.clone(),
                },
                span: s.span,
            }
        }
        fn mentions(&self, s: &Stmt, own: bool) -> Vec<(i32, u32)> {
            let pick = self.pick;
            let mut out = Vec::new();
            if own {
                stmt_objects(&Self::shallow(s), &mut Sink { pick, out: &mut out });
            } else {
                stmt_objects(s, &mut Sink { pick, out: &mut out });
            }
            out
        }
        fn seq(&mut self, body: &[Stmt], in_loop: bool) {
            for s in body {
                if matches!(s.kind, StmtKind::Label(_)) {
                    self.label = Some(self.label.map_or(self.objs.len(), |l| l.min(self.objs.len())));
                }
                let nested = !s.kind.bodies().is_empty();
                if !self.calls(s) {
                    let o = self.mentions(s, false);
                    self.objs.push(o);
                    continue;
                }
                let loops = matches!(s.kind, StmtKind::While { .. } | StmtKind::Repeat { .. } | StmtKind::For(_));
                let start = self.objs.len();
                let o = self.mentions(s, nested);
                self.objs.push(o);
                let first_call = self.calls.len();
                if nested {
                    // The call in the statement's own condition or selector
                    // (`if clean(rec) <> 0 then`).
                    if self.calls(&Self::shallow(s)) {
                        self.calls.push((start, start, start));
                    }
                    for b in s.kind.bodies() {
                        self.seq(b, in_loop || loops);
                    }
                    // A loop's condition is evaluated again after its body.
                    if loops {
                        let o = self.mentions(s, true);
                        self.objs.push(o);
                    }
                } else {
                    self.calls.push((start, start, start));
                }
                if loops && !in_loop {
                    let end = self.objs.len() - 1;
                    for c in &mut self.calls[first_call..] {
                        c.1 = start;
                        c.2 = end;
                    }
                }
            }
        }
    }
    let mut w = W { data, names, cells, pick, objs: Vec::new(), calls: Vec::new(), label: None };
    w.seq(body, false);
    // A jump to a label after every such call does not lead back before one
    // (/com/siotf's `j`, first set after the call and below it an `exit`
    // out of a `for`: in D3).
    if w.label.is_some_and(|l| w.calls.iter().any(|&(p, _, hi)| l <= p.max(hi))) {
        return None;
    }
    let mut objs: Vec<(i32, u32)> = w.objs.iter().flatten().copied().collect();
    objs.sort_unstable();
    objs.dedup();
    let mut keep = read_after_return(body, pick, &objs, &|s| w.calls(s), result);
    for &(p, lo, hi) in &w.calls {
        let before: Vec<(i32, u32)> = w.objs[..=hi].iter().enumerate()
            .filter(|&(k, _)| k <= p || (lo..=hi).contains(&k))
            .flat_map(|(_, o)| o.iter().copied())
            .collect();
        for (k, objs) in w.objs.iter().enumerate() {
            if k < p && !(lo..=hi).contains(&k) {
                continue;
            }
            for &(o, n) in objs {
                if before.iter().any(|&(b, m)| b < o + n as i32 && o < b + m as i32) {
                    keep.push((o, n));
                }
            }
        }
    }
    Some(keep)
}

/// Whether `body` may read the variable of `n` bytes at offset `o` of the
/// unit's data before it sets it ([`read_after_return`] from its start).
fn read_at_entry(body: &[Stmt], o: i32, n: u32) -> bool {
    let Some(span) = body.first().map(|s| s.span) else {
        return false;
    };
    let start = Stmt { kind: StmtKind::Label(u32::MAX), span };
    let body: Vec<Stmt> = std::iter::once(start).chain(body.iter().cloned()).collect();
    let pick = |a: &Addr| match a {
        Addr::Static(o) => Some(*o),
        _ => None,
    };
    let entry = |s: &Stmt| matches!(s.kind, StmtKind::Label(u32::MAX));
    !read_after_return(&body, &pick, &[(o, n)], &entry, None).is_empty()
}

/// Those of `objs` that may be read after a statement for which `call`
/// holds (one with a call of an `abnormal` routine, or a label a nested
/// routine jumps to) returns, with no store
/// of the whole object before the read on some path: along the structured
/// statements, `exit`, `next`, `return` and `goto`.  An address taken, a
/// block copy and a partial store count as reads; an `out` argument is set
/// by its call.  The routine's end reads its `result`: /lib/streams
/// dfile1_$inq_byte_pos (0x1E232) sets it only after the call and keeps it
/// in the frame, `clr.l (-80,A6)`, `move.l (-80,A6),D0` at the exit.
fn read_after_return(
    body: &[Stmt],
    pick: &dyn Fn(&Addr) -> Option<i32>,
    objs: &[(i32, u32)],
    call: &dyn Fn(&Stmt) -> bool,
    result: Option<(i32, u32)>,
) -> Vec<(i32, u32)> {
    #[derive(Default)]
    struct Node {
        reads: Vec<(i32, u32)>,
        /// The object stored whole, after the reads.
        def: Option<(i32, u32)>,
        /// The objects passed to `out` parameters, by their offsets.
        outs: Vec<i32>,
        succ: Vec<usize>,
        call: bool,
    }
    struct Graph<'a> {
        pick: &'a dyn Fn(&Addr) -> Option<i32>,
        call: &'a dyn Fn(&Stmt) -> bool,
        nodes: Vec<Node>,
        labels: std::collections::HashMap<u32, usize>,
    }
    /// Where `exit` and `next` go.
    #[derive(Clone, Copy)]
    struct Loop {
        exit: usize,
        next: usize,
    }
    impl Graph<'_> {
        fn node(&mut self, n: Node) -> usize {
            self.nodes.push(n);
            self.nodes.len() - 1
        }
        fn label(&mut self, l: u32) -> usize {
            if let Some(&n) = self.labels.get(&l) {
                return n;
            }
            let n = self.node(Node::default());
            self.labels.insert(l, n);
            n
        }
        fn reads(&self, kind: StmtKind, span: Span) -> Vec<(i32, u32)> {
            let mut out = Vec::new();
            stmt_objects(&Stmt { kind, span }, &mut Sink { pick: self.pick, out: &mut out });
            out
        }
        /// A node of `kind`'s own reads and calls.
        fn own(&mut self, kind: StmtKind, span: Span, succ: Vec<usize>) -> usize {
            let st = Stmt { kind, span };
            let call = (self.call)(&st);
            let outs = self.outs(&st);
            let mut reads = self.reads(st.kind, span);
            Self::drop_outs(&mut reads, &outs);
            self.node(Node { reads, def: None, outs, succ, call })
        }
        /// The objects the calls of `s` set through `out` parameters: none
        /// for a condition of several operands, which may not all run.
        fn outs(&self, s: &Stmt) -> Vec<i32> {
            let mut c = match &s.kind {
                StmtKind::If { cond, .. } => Some(cond),
                _ => None,
            };
            while let Some(Cond::Not(x)) = c {
                c = Some(x);
            }
            if matches!(c, Some(Cond::AndThen(..) | Cond::OrElse(..) | Cond::And(..) | Cond::Or(..))) {
                return Vec::new();
            }
            let mut calls = Vec::new();
            stmt_calls(s, &mut calls);
            (calls.iter().flat_map(|c| &c.args))
                .filter_map(|a| match a {
                    Arg::Address { addr, held, .. } if held.out => (self.pick)(addr),
                    _ => None,
                })
                .collect()
        }
        /// An address passed is one byte at its object ([`stmt_objects`]).
        fn drop_outs(reads: &mut Vec<(i32, u32)>, outs: &[i32]) {
            for &o in outs {
                if let Some(k) = reads.iter().position(|&r| r == (o, 1)) {
                    reads.remove(k);
                }
            }
        }
        /// The node `body` starts at, `follow` the one after it.
        fn seq(&mut self, body: &[Stmt], follow: usize, ret: usize, l: Option<Loop>) -> usize {
            let mut at = follow;
            for s in body.iter().rev() {
                at = self.stmt(s, at, ret, l);
            }
            at
        }
        fn stmt(&mut self, s: &Stmt, follow: usize, ret: usize, l: Option<Loop>) -> usize {
            let test = |c: &Cond| StmtKind::If { cond: c.clone(), then_: vec![], else_: vec![] };
            match &s.kind {
                StmtKind::If { cond, then_, else_ } => {
                    let t = self.seq(then_, follow, ret, l);
                    let e = self.seq(else_, follow, ret, l);
                    self.own(test(cond), s.span, vec![t, e])
                }
                StmtKind::While { cond, body } => {
                    let head = self.own(test(cond), s.span, vec![follow]);
                    let b = self.seq(body, head, ret, Some(Loop { exit: follow, next: head }));
                    self.nodes[head].succ.push(b);
                    head
                }
                StmtKind::Repeat { body, until } => {
                    let tail = match until {
                        Some(u) => self.own(test(u), s.span, vec![follow]),
                        None => self.node(Node::default()),
                    };
                    let b = self.seq(body, tail, ret, Some(Loop { exit: follow, next: tail }));
                    self.nodes[tail].succ.push(b);
                    b
                }
                StmtKind::For(f) => {
                    let index = match &f.home {
                        Some(h) => (self.pick)(h),
                        None => (self.pick)(&Addr::Frame(f.index.offset)),
                    }
                    .map(|o| (o, f.index.ty.bytes()));
                    // The step reads the index and the limit's value is
                    // the loop's own.
                    let step = self.node(Node {
                        reads: index.into_iter().collect(),
                        succ: vec![follow],
                        ..Node::default()
                    });
                    let b = self.seq(&f.body, step, ret, Some(Loop { exit: follow, next: step }));
                    self.nodes[step].succ.push(b);
                    let to = self.own(StmtKind::Discard(f.to.clone()), s.span, vec![b, follow]);
                    self.nodes[to].def = index;
                    self.own(StmtKind::Discard(f.from.clone()), s.span, vec![to])
                }
                StmtKind::Case { selector, arms, otherwise } => {
                    let mut succ: Vec<usize> =
                        arms.iter().map(|a| self.seq(&a.body, follow, ret, l)).collect();
                    succ.push(match otherwise {
                        Some(o) => self.seq(o, follow, ret, l),
                        None => follow,
                    });
                    self.own(StmtKind::Discard(selector.clone()), s.span, succ)
                }
                StmtKind::Exit => l.map_or(follow, |l| l.exit),
                StmtKind::Next => l.map_or(follow, |l| l.next),
                StmtKind::Return => ret,
                StmtKind::Goto(x) => self.label(*x),
                StmtKind::Label(x) => {
                    let n = self.label(*x);
                    self.nodes[n].succ.push(follow);
                    self.nodes[n].call = (self.call)(s);
                    n
                }
                StmtKind::Store { addr, value } => {
                    let def = (self.pick)(addr).map(|o| (o, value.ty().bytes()));
                    let n = self.own(s.kind.clone(), s.span, vec![follow]);
                    if def.is_some() {
                        let mut reads = self.reads(StmtKind::Discard(value.clone()), s.span);
                        Self::drop_outs(&mut reads, &self.nodes[n].outs);
                        self.nodes[n].reads = reads;
                        self.nodes[n].def = def;
                    }
                    n
                }
                k => self.own(k.clone(), s.span, vec![follow]),
            }
        }
    }
    let mut g = Graph { pick, call, nodes: Vec::new(), labels: Default::default() };
    let end = g.node(Node { reads: result.into_iter().collect(), ..Node::default() });
    g.seq(body, end, end, None);
    let live = |o: i32, n: u32| {
        let hits = |r: &(i32, u32)| r.0 < o + n as i32 && o < r.0 + r.1 as i32;
        let whole = |x: &Node| {
            x.outs.contains(&o) || x.def.is_some_and(|(p, m)| p <= o && o + n as i32 <= p + m as i32)
        };
        let mut seen = vec![false; g.nodes.len()];
        // After the call: its statement's own store, then what follows.
        let mut todo: Vec<usize> = (g.nodes.iter())
            .filter(|x| x.call && !whole(x))
            .flat_map(|x| x.succ.iter().copied())
            .collect();
        while let Some(k) = todo.pop() {
            if std::mem::replace(&mut seen[k], true) {
                continue;
            }
            let x = &g.nodes[k];
            if x.reads.iter().any(hits) || x.def.as_ref().is_some_and(hits) && !whole(x) {
                return true;
            }
            if !whole(x) {
                todo.extend(&x.succ);
            }
        }
        false
    };
    objs.iter().copied().filter(|&(o, n)| live(o, n)).collect()
}

/// Whether the scalar local at `o` (`n` bytes) is overwritten after each
/// call of an `abnormal` routine before it is read: every such call is a
/// statement of `body` itself (`calls_at`), outside any loop or other
/// statement, and the first later statement of `body` that mentions the
/// local stores into all of it a value that does not read it.  Its value
/// at the call is then dead, and it may be held in a register (Reported
/// by ../source: SR10.2 /lib/swtlib wild_$names, its scan index in D0
/// before pfm_$cleanup, 0x13A6E `clr.w D0`, and in the frame after it;
/// bead domain-pascal-jegn).
fn overwritten_after(
    body: &[Stmt],
    calls_at: &[usize],
    names: &std::collections::HashSet<String>,
    data: &str,
    cells: &std::collections::HashSet<(String, i32)>,
    o: i32,
    n: u32,
) -> bool {
    let pick = |a: &Addr| match a {
        Addr::Frame(o) => Some(*o),
        _ => None,
    };
    let hits = |objs: &[(i32, u32)]| objs.iter().any(|&(b, m)| b < o + n as i32 && o < b + m as i32);
    let mentions = |st: &Stmt| {
        let mut v = Vec::new();
        stmt_objects(st, &mut Sink { pick: &pick, out: &mut v });
        hits(&v)
    };
    // Every call of the body is one of `calls_at`.
    let mut all = 0;
    crate::visit_stmts(body, &mut |st| {
        let one = std::slice::from_ref(st);
        if matches!(st.kind, StmtKind::Call(_) | StmtKind::Store { .. })
            && (crate::constprop::calls_any(one, names) || calls_through_cells(one, data, cells))
        {
            all += 1;
        }
    });
    if calls_at.is_empty() || all != calls_at.len() {
        return false;
    }
    // A `goto` between the call and the store could leave that path.
    let jumps = |st: &Stmt| {
        let mut g = false;
        crate::visit_stmts(std::slice::from_ref(st), &mut |s| g |= matches!(s.kind, StmtKind::Goto(_)));
        g
    };
    calls_at.iter().all(|&c| {
        if mentions(&body[c]) || jumps(&body[c]) {
            return false;
        }
        for st in &body[c + 1..] {
            if !mentions(st) {
                if jumps(st) {
                    return false;
                }
                continue;
            }
            return match &st.kind {
                StmtKind::Store { addr: Addr::Frame(p), value } if *p == o && value.ty().bytes() == n => {
                    let mut v = Vec::new();
                    let probe = Stmt { kind: StmtKind::Discard(value.clone()), span: st.span };
                    stmt_objects(&probe, &mut Sink { pick: &pick, out: &mut v });
                    !hits(&v)
                }
                _ => false,
            };
        }
        // Not mentioned after the call at all: not live across it either.
        true
    })
}

/// Each assignment of the function result in `body` made a store into its
/// frame slot `slot` (a result kept in the frame, `Function::result_in_frame`).
fn results_to_slot(body: &mut [Stmt], slot: i32) {
    for s in body {
        match &mut s.kind {
            StmtKind::SetResult(e) => {
                s.kind = StmtKind::Store { addr: Addr::Frame(slot), value: e.clone() };
            }
            StmtKind::If { then_, else_, .. } => {
                results_to_slot(then_, slot);
                results_to_slot(else_, slot);
            }
            StmtKind::Repeat { body, .. } | StmtKind::While { body, .. } => results_to_slot(body, slot),
            StmtKind::For(l) => results_to_slot(&mut l.body, slot),
            StmtKind::Case { arms, otherwise, .. } => {
                for a in arms {
                    results_to_slot(&mut a.body, slot);
                }
                if let Some(o) = otherwise {
                    results_to_slot(o, slot);
                }
            }
            _ => {}
        }
    }
}

/// A function whose only assignment of its result is a constant returns it
/// from its exit, on every path: a `return` before the assignment lands on
/// it, and an assignment before other statements has no code of its own
/// (Reported by ../source: /lib/gprlib gdm_$$dn3000_cir, two `return`s to
/// the `clr.l D0` 0x2445E of `f := 0; end;`, gdm_$$dn3000_arc 0x247D2,
/// three routines of gdm_dn580, /com/edacl doworld; /lib/streams
/// sio_close, `f := false` first, its 0 loaded at the end; bead
/// domain-pascal-fcv5).  The reference only asks for an assignment "at some
/// point within the action part" (ref 2.2.3.1, p. 2-16); a function with several assignments, or one of a
/// computed value, leaves it so (/lib/kslib acl_$add_entry 0x1026A).
fn constant_result_at_exit(body: &mut Vec<Stmt>, end: Span) {
    let (mut sets, mut constant, mut returns, mut label) = (0, false, false, 0);
    crate::visit_stmts(body, &mut |s| match &s.kind {
        StmtKind::SetResult(e) => {
            sets += 1;
            constant = matches!(e, Expr::Const { ty, .. } if !ty.pointer);
        }
        StmtKind::Return => returns = true,
        StmtKind::Label(l) | StmtKind::Goto(l) => label = label.max(*l + 1),
        _ => {}
    });
    let last = matches!(body.last(), Some(Stmt { kind: StmtKind::SetResult(_), .. }));
    if sets != 1 || !constant || last && !returns {
        return;
    }
    // Take the assignment out, and send each `return` to `label`.
    fn go(body: &mut Vec<Stmt>, label: u32, set: &mut Option<Stmt>) {
        body.retain(|s| {
            let is = matches!(s.kind, StmtKind::SetResult(_));
            if is {
                *set = Some(s.clone());
            }
            !is
        });
        for s in body {
            match &mut s.kind {
                StmtKind::Return => s.kind = StmtKind::Goto(label),
                StmtKind::If { then_, else_, .. } => {
                    go(then_, label, set);
                    go(else_, label, set);
                }
                StmtKind::Repeat { body, .. } | StmtKind::While { body, .. } => go(body, label, set),
                StmtKind::For(l) => go(&mut l.body, label, set),
                StmtKind::Case { arms, otherwise, .. } => {
                    for a in arms {
                        go(&mut a.body, label, set);
                    }
                    if let Some(o) = otherwise {
                        go(o, label, set);
                    }
                }
                _ => {}
            }
        }
    }
    if matches!(body.last(), Some(Stmt { kind: StmtKind::Return, .. })) {
        body.pop();
    }
    let mut set = None;
    go(body, label, &mut set);
    let mut jumps = false;
    crate::visit_stmts(body, &mut |s| jumps |= matches!(s.kind, StmtKind::Goto(l) if l == label));
    if jumps {
        body.push(Stmt { kind: StmtKind::Label(label), span: end });
    }
    body.extend(set);
}

/// Whether `body` calls through one of `cells` of its data section `data`
/// (a position-independent unit's call of an `abnormal` routine).
fn calls_through_cells(
    body: &[Stmt],
    data: &str,
    cells: &std::collections::HashSet<(String, i32)>,
) -> bool {
    if cells.is_empty() {
        return false;
    }
    let mut found = false;
    crate::visit_stmts(body, &mut |s| {
        let mut calls = Vec::new();
        stmt_calls(s, &mut calls);
        found |= calls.iter().any(|c| {
            matches!(c.pointer(), Some(Expr::Load { addr: Addr::Static(o), .. })
                if cells.contains(&(data.to_string(), *o)))
        });
    });
    found
}

/// Every call `s` makes, statement calls and function calls in
/// expressions.
pub(crate) fn stmt_calls<'a>(s: &'a Stmt, out: &mut Vec<&'a Call>) {
    let e = |x: &'a Expr, out: &mut Vec<&'a Call>| expr_calls(x, out);
    match &s.kind {
        StmtKind::SetResult(x) => e(x, out),
        StmtKind::Store { addr, value }
        | StmtKind::StoreBits { addr, value, .. }
        | StmtKind::StoreBitElem {
            array: addr,
            index: value,
            ..
        }
        | StmtKind::StoreSetMember {
            set: addr,
            elem: value,
            ..
        } => {
            addr_calls(addr, out);
            e(value, out);
        }
        StmtKind::StoreSetConst { set, .. } => addr_calls(set, out),
        StmtKind::StoreSetRange { set, lo, hi, .. } => {
            addr_calls(set, out);
            e(hi, out);
            e(lo, out);
        }
        StmtKind::Copy { dst, src, .. } | StmtKind::VaryingCopy { dst, src, .. } => {
            addr_calls(dst, out);
            addr_calls(src, out);
        }
        StmtKind::Call(c) => {
            out.push(c);
            call_arg_calls(c, out);
        }
        StmtKind::Fill { start, value, .. } => {
            addr_calls(start, out);
            e(value, out);
        }
        StmtKind::If { cond, then_, else_ } => {
            cond_calls(cond, out);
            for st in then_.iter().chain(else_) {
                stmt_calls(st, out);
            }
        }
        StmtKind::Repeat { body, until } => {
            for st in body {
                stmt_calls(st, out);
            }
            if let Some(u) = until {
                cond_calls(u, out);
            }
        }
        StmtKind::While { cond, body } => {
            cond_calls(cond, out);
            for st in body {
                stmt_calls(st, out);
            }
        }
        StmtKind::For(l) => {
            e(&l.from, out);
            e(&l.to, out);
            for st in &l.body {
                stmt_calls(st, out);
            }
        }
        StmtKind::Case {
            selector,
            arms,
            otherwise,
        } => {
            e(selector, out);
            for st in arms
                .iter()
                .flat_map(|a| &a.body)
                .chain(otherwise.iter().flatten())
            {
                stmt_calls(st, out);
            }
        }
        StmtKind::Discard(x) => e(x, out),
        StmtKind::Return
        | StmtKind::Disable
        | StmtKind::Enable
        | StmtKind::Exit
        | StmtKind::Next
        | StmtKind::Label(_)
        | StmtKind::Goto(_) => {}
    }
}

fn call_arg_calls<'a>(c: &'a Call, out: &mut Vec<&'a Call>) {
    for a in &c.args {
        match a {
            Arg::Value { value, .. } | Arg::Temp { value, .. } => expr_calls(value, out),
            Arg::Address { addr, .. } => addr_calls(addr, out),
            Arg::Call { call, .. } => {
                out.push(call);
                call_arg_calls(call, out);
            }
        }
    }
    if let Some(x) = c.pointer() {
        expr_calls(x, out);
    }
}

/// Whether evaluating `c` calls a function.
pub fn cond_makes_call(c: &Cond) -> bool {
    let mut calls = Vec::new();
    cond_calls(c, &mut calls);
    !calls.is_empty()
}

fn cond_calls<'a>(c: &'a Cond, out: &mut Vec<&'a Call>) {
    match c {
        Cond::Compare { lhs, rhs, .. } => {
            expr_calls(lhs, out);
            expr_calls(rhs, out);
        }
        Cond::Test(e) | Cond::Odd(e) => expr_calls(e, out),
        Cond::Not(x) => cond_calls(x, out),
        Cond::AndThen(a, b) | Cond::OrElse(a, b) | Cond::And(a, b) | Cond::Or(a, b) => {
            cond_calls(a, out);
            cond_calls(b, out);
        }
        Cond::Block { lhs, rhs, .. } => {
            addr_calls(lhs, out);
            addr_calls(rhs, out);
        }
        Cond::SetEmpty { set, .. } => addr_calls(set, out),
    }
}

fn expr_calls<'a>(e: &'a Expr, out: &mut Vec<&'a Call>) {
    match e {
        Expr::Const { .. } => {}
        Expr::Load { addr, .. } | Expr::Bits { addr, .. } | Expr::AddrOf(addr) => {
            addr_calls(addr, out)
        }
        Expr::SetMember { elem, set, .. } => {
            expr_calls(elem, out);
            expr_calls(set, out);
        }
        Expr::SetMemberAt { elem, set, .. }
        | Expr::BitElem {
            index: elem,
            array: set,
            ..
        } => {
            expr_calls(elem, out);
            addr_calls(set, out);
        }
        Expr::Binary { lhs, rhs, .. } | Expr::SetOp { lhs, rhs, .. } => {
            expr_calls(lhs, out);
            expr_calls(rhs, out);
        }
        Expr::Unary { operand: x, .. }
        | Expr::Convert { value: x, .. }
        | Expr::SetSr(x)
        | Expr::SetOf { elem: x, .. } => expr_calls(x, out),
        Expr::Call { call, .. } => {
            out.push(call);
            call_arg_calls(call, out);
        }
        Expr::Test(c) => cond_calls(c, out),
    }
}

fn addr_calls<'a>(a: &'a Addr, out: &mut Vec<&'a Call>) {
    match a {
        Addr::Frame(_)
        | Addr::Enclosing(_)
        | Addr::Static(_)
        | Addr::OtherStatic { .. }
        | Addr::Symbol { .. }
        | Addr::Const(_) => {}
        Addr::Volatile { addr, .. } => addr_calls(addr, out),
        Addr::Indirect { base, .. } => expr_calls(base, out),
        Addr::Index { base, index, .. } => {
            addr_calls(base, out);
            expr_calls(index, out);
        }
    }
}

fn stmt_uses_static(s: &Stmt) -> bool {
    match &s.kind {
        StmtKind::SetResult(e) => expr_uses_static(e),
        StmtKind::Store { addr, value }
        | StmtKind::StoreBits { addr, value, .. }
        | StmtKind::StoreBitElem {
            array: addr,
            index: value,
            ..
        }
        | StmtKind::StoreSetMember {
            set: addr,
            elem: value,
            ..
        } => addr_uses_static(addr) || expr_uses_static(value),
        StmtKind::StoreSetConst { set, .. } => addr_uses_static(set),
        StmtKind::StoreSetRange { set, lo, hi, .. } => {
            addr_uses_static(set) || expr_uses_static(hi) || expr_uses_static(lo)
        }
        StmtKind::Copy { dst, src, .. } | StmtKind::VaryingCopy { dst, src, .. } => addr_uses_static(dst) || addr_uses_static(src),
        StmtKind::Call(c) => call_uses_static(c),
        StmtKind::Fill { start, value, .. } => addr_uses_static(start) || expr_uses_static(value),
        StmtKind::If { cond, then_, else_ } => {
            cond_uses_static(cond) || then_.iter().chain(else_).any(stmt_uses_static)
        }
        StmtKind::Repeat { body, until } => {
            body.iter().any(stmt_uses_static) || until.as_ref().is_some_and(cond_uses_static)
        }
        StmtKind::While { cond, body } => {
            cond_uses_static(cond) || body.iter().any(stmt_uses_static)
        }
        StmtKind::For(l) => {
            l.home.as_ref().is_some_and(addr_uses_static)
                || expr_uses_static(&l.from)
                || expr_uses_static(&l.to)
                || l.body.iter().any(stmt_uses_static)
        }
        StmtKind::Case {
            selector,
            arms,
            otherwise,
        } => {
            expr_uses_static(selector)
                || arms
                    .iter()
                    .flat_map(|a| &a.body)
                    .chain(otherwise.iter().flatten())
                    .any(stmt_uses_static)
        }
        StmtKind::Discard(e) => expr_uses_static(e),
        StmtKind::Return
        | StmtKind::Disable
        | StmtKind::Enable
        | StmtKind::Exit
        | StmtKind::Next
        | StmtKind::Label(_)
        | StmtKind::Goto(_) => false,
    }
}

fn cond_uses_static(c: &Cond) -> bool {
    match c {
        Cond::Compare { lhs, rhs, .. } => expr_uses_static(lhs) || expr_uses_static(rhs),
        Cond::Test(e) | Cond::Odd(e) => expr_uses_static(e),
        Cond::Not(x) => cond_uses_static(x),
        Cond::AndThen(a, b) | Cond::OrElse(a, b) | Cond::And(a, b) | Cond::Or(a, b) => {
            cond_uses_static(a) || cond_uses_static(b)
        }
        Cond::Block { lhs, rhs, .. } => addr_uses_static(lhs) || addr_uses_static(rhs),
        Cond::SetEmpty { set, .. } => addr_uses_static(set),
    }
}

/// The pointer of a call through a routine pointer is a use when it is
/// read off A5 (RING_INTERRUPT 0xE0AB1C `movea.l (A5),A0`); the call
/// itself is not (the callee is a top-level routine and sets its own A5,
/// codegen-patterns 4).
fn call_uses_static(c: &Call) -> bool {
    c.args.iter().any(|a| match a {
        Arg::Value { value, .. } | Arg::Temp { value, .. } => expr_uses_static(value),
        Arg::Address { addr, .. } => addr_uses_static(addr),
        Arg::Call { call, .. } => call_uses_static(call),
    }) || c.pointer().is_some_and(expr_uses_static)
}

fn expr_uses_static(e: &Expr) -> bool {
    match e {
        Expr::Const { .. } => false,
        Expr::Load { addr, .. } | Expr::Bits { addr, .. } | Expr::AddrOf(addr) => {
            addr_uses_static(addr)
        }
        Expr::SetMember { elem, set, .. } => expr_uses_static(elem) || expr_uses_static(set),
        Expr::SetMemberAt { elem, set, .. }
        | Expr::BitElem {
            index: elem,
            array: set,
            ..
        } => expr_uses_static(elem) || addr_uses_static(set),
        Expr::Binary { lhs, rhs, .. } | Expr::SetOp { lhs, rhs, .. } => {
            expr_uses_static(lhs) || expr_uses_static(rhs)
        }
        Expr::Unary { operand: x, .. }
        | Expr::Convert { value: x, .. }
        | Expr::SetSr(x)
        | Expr::SetOf { elem: x, .. } => expr_uses_static(x),
        Expr::Call { call, .. } => call_uses_static(call),
        Expr::Test(c) => cond_uses_static(c),
    }
}

fn addr_uses_static(a: &Addr) -> bool {
    match a {
        Addr::Static(_) => true,
        Addr::Frame(_)
        | Addr::Enclosing(_)
        | Addr::OtherStatic { .. }
        | Addr::Symbol { .. }
        | Addr::Const(_) => false,
        Addr::Volatile { addr, .. } => addr_uses_static(addr),
        Addr::Indirect { base, .. } => expr_uses_static(base),
        Addr::Index { base, index, .. } => addr_uses_static(base) || expr_uses_static(index),
    }
}

/// The routine's own scalar local variables ([`Function::scalar_locals`]):
/// the frame variables other than the function result variable (parameter
/// copies are not frame variables), of 1, 2 or 4 bytes, of an ordinal,
/// set or pointer type.
///
/// Not a record or an array, even one of 4 bytes or less used only as a
/// whole: the image keeps `status_$t` locals (a packed record,
/// base.ins.pas) in the frame in routines with registers to spare
/// (MST_$ALLOC_ASID 0xE42DB2 and FLP_$CINIT 0xE3E0D6, `status` at
/// `(-4,A6)`, stored and tested there with three and two of D2-D7 saved;
/// `tools/localsurvey.py c`, bead domain-pascal-iyd).
///
/// Not the locals its nested routines reach (`uplevel`): they read and
/// write them through the frame (ref 2.4), which the selector's per-body
/// analysis (codegen-patterns 12.5) does not see.  The image keeps such
/// locals in memory: PMAP_$FLUSH's word at `(-0x50,A6)` (0xE13784 `clr.w`,
/// 0xE13938 `addq.w #1`, 0xE1398C `tst.w`), which its nested 0xE1360C reads
/// as `(-0x50,A4)` (0xE1362E), while its boolean in D3 (0xE137A8 `sne D3`,
/// read at 0xE138F8 and 0xE139C0), which no nested routine reads, is held
/// in a register (bead domain-pascal-thc).
fn scalar_locals(p: &Program, r: &Routine, uplevel: &[(i32, u32)]) -> Vec<ValueParam> {
    let result = r.result.as_ref().and_then(|res| res.var);
    r.frame_vars
        .iter()
        .filter(|&&v| Some(v) != result)
        .filter_map(|&v| {
            let var = p.var(v);
            let dpc_sema::Storage::Frame { offset } = var.storage else {
                return None;
            };
            let ty = register_scalar(p, var.ty)?;
            if overlaps(uplevel, offset, ty.bytes()) {
                return None;
            }
            Some(ValueParam { offset, ty })
        })
        .collect()
}

/// [`Function::double_locals`].
fn double_locals(p: &Program, r: &Routine, uplevel: &[(i32, u32)]) -> Vec<i32> {
    r.frame_vars
        .iter()
        .filter_map(|&v| match p.var(v).storage {
            Storage::Frame { offset }
                if real::prec_of(p, p.var(v).ty) == Some(real::Prec::D)
                    && !overlaps(uplevel, offset, 8) =>
            {
                Some(offset)
            }
            _ => None,
        })
        .collect()
}

fn is_univ(p: &Program, ty: TypeId) -> bool {
    matches!(p.types.kind(p.types.canon(ty)), TypeKind::UnivPtr)
}

/// [`Function::univ_locals`].
fn univ_locals(p: &Program, r: &Routine) -> Vec<i32> {
    r.frame_vars
        .iter()
        .filter_map(|&v| match p.var(v).storage {
            Storage::Frame { offset } if is_univ(p, p.var(v).ty) => Some(offset),
            _ => None,
        })
        .collect()
}

/// [`Function::open_statics`].
fn open_statics(p: &Program, r: &Routine) -> Vec<(i32, u32)> {
    let own = p.compiler_revision.as_deref() != Some("8.89");
    p.vars
        .iter()
        .filter_map(|v| match &v.storage {
            Storage::Static {
                global,
                section,
                offset,
                ..
            } if *section == r.data_section && (*global || own && v.static_in.is_some()) => {
                Some((*offset as i32, p.types.size(v.ty)))
            }
            _ => None,
        })
        .collect()
}

/// The IR type of a variable of type `ty` that a backend may hold in a
/// register ([`scalar_locals`], [`set_body_statics`]): 1, 2 or 4 bytes
/// (8 for `integer64`) of an ordinal, set or pointer type, not volatile.
/// A volatile variable is referenced in memory as written (ref 3.15.1,
/// p. 3-56: `i: [volatile] integer`), never held in a register.
fn register_scalar(p: &Program, ty: TypeId) -> Option<Scalar> {
    let width = width_of_type(&p.types, ty)?;
    let mut t = ty;
    while let dpc_sema::types::TypeKind::Subrange { base, .. } = p.types.kind(t) {
        t = *base;
    }
    use dpc_sema::types::TypeKind as K;
    let scalar = matches!(
        p.types.kind(t),
        K::Integer16
            | K::Integer32
            | K::Integer64
            | K::Boolean
            | K::Char
            | K::Enum { .. }
            | K::Set { .. }
            | K::Pointer { .. }
            | K::UnivPtr
            | K::RoutinePointer(_)
    );
    (scalar && !p.types.has_volatile_part(ty)).then(|| scalar_of_type(&p.types, ty, width))
}

/// List [`Function::body_statics`] for a program's action part: the
/// program's own variables ([`BodyStatic`]) that no other routine of the
/// unit names.  A variable declared at the program's level in its default
/// data section, not `define`d (another unit may name an exported one;
/// no `define`d program variable is seen in /com, so whether Apollo held
/// one is not known: kept in memory), of [`register_scalar`]'s types.
fn set_body_statics(p: &Program, functions: &mut [Function]) {
    let Some(main) = p.main else {
        return;
    };
    let sym = p.routine(main).symbol.clone();
    let mut elsewhere = Vec::new();
    for f in functions.iter().filter(|f| f.symbol != sym) {
        for st in &f.body {
            stmt_statics(st, &mut elsewhere);
        }
    }
    let Some(f) = functions.iter_mut().find(|f| f.symbol == sym) else {
        return;
    };
    if f.data_section != p.data_section {
        return;
    }
    for &v in &p.unit_vars {
        let var = p.var(v);
        let Storage::Static {
            global: false,
            section,
            offset,
            ..
        } = &var.storage
        else {
            continue;
        };
        if *section != p.data_section || is_overlay(p, section) {
            continue;
        }
        let (Some(ty), Ok(home)) = (register_scalar(p, var.ty), i32::try_from(*offset)) else {
            continue;
        };
        let n = ty.bytes() as i32;
        if elsewhere
            .iter()
            .any(|&(o, size)| o < home + n && home < o + size.max(1) as i32)
        {
            continue;
        }
        // One with an initial value that the body may read before it sets it
        // is read from the data block, which has the value (/etc/find_orphans'
        // `no_list` and `list_gone`, tested at 0x8788 and 0x87BE, set only at
        // 0x8784 and 0x87BA, Reported by ../source; bead domain-pascal-4938g).
        // One without is held all the same (/com/fst's `unit`).
        if var.init.is_some() && read_at_entry(&f.body, home, ty.bytes()) {
            continue;
        }
        f.body_statics.push(crate::BodyStatic {
            home: crate::Home::Static(home),
            ty,
            local: None,
        });
    }
}

/// The value parameters the callee copies on entry, in parameter order
/// (ref 5.2 Table 5-1, p. 5-5, "no mode", default convention; 5.2 p. 5-4
/// "by making a local copy of the argument").  `dpc-sema` gave each copy
/// its frame slot (`Param::copy_offset`); the body refers to the copy
/// ([`var_addr`]).
///
/// A record or array with device parts is refused: no entry
/// copy of one is seen, and [`ParamCopy`] has no volatile marking for
/// the selector.  (An assignment of one is the ordinary block copy, its
/// moves marked volatile, [`copy`]; codegen-patterns 5.5.)
fn param_copies(p: &Program, r: &Routine) -> Res<(Vec<ParamCopy>, Vec<Stmt>)> {
    let mut chars = Vec::new();
    let mut out = Vec::new();
    for prm in &r.params {
        let Some(copy) = prm.copy_offset else {
            continue;
        };
        if p.types.has_volatile_part(prm.ty)
            && matches!(
                p.types.kind(prm.ty),
                TypeKind::Record(_) | TypeKind::Array { .. }
            )
            && !p.types.has_device_part(prm.ty)
        {
            // The entry copy reads the argument once, front to back, as an
            // assignment of the record does (/lib/awslib's twait takes a
            // mutex_$lock_rec_t by value; bead domain-pascal-bs69m); the
            // body's uses of the copy are volatile as any variable's.
            best_effort(
                p.var(prm.var).span,
                "copying a value parameter that is a record or array with volatile parts is",
            )?;
        } else if p.types.has_device_part(prm.ty) {
            return Err(unsupported(
                p.var(prm.var).span,
                "copying a value parameter that is a record or array with device parts (ref \
                 3.15.1-3.15.3) is",
            ));
        }
        // The copy moves words and longwords from the argument's address
        // ([`ParamCopy`]), which a byte-aligned parameter type lets be odd
        // (ref 3.15.6.8 p. 3-76; the 68010 traps; see [`check_even`]):
        // a scalar, and a record with an `aligned(0)` of its own or a
        // 2-byte one that inherits it ([`type_is_even`], as for a
        // reference through the parameter; bead domain-pascal-cr4a: an
        // `[aligned(0)]` packed record argument at an odd offset was
        // copied with `move.w (A0),(-2,A6)`).  No byte copy of a parameter
        // at entry is seen (below), so these are refused.
        if p.types.size(prm.ty) > 1
            && (p.types.attrs(prm.ty).align == Some(1) || p.types.get(prm.ty).align_attr == Some(1))
            && !type_is_even(p, prm.ty)
        {
            return Err(unsupported(
                p.var(prm.var).span,
                "copying a value parameter of a byte-aligned type (`aligned(0)`) of more than \
                 one byte, whose argument may be at an odd address (the 68010 traps on an odd \
                 word or longword access; the original's code for one is not known, ref \
                 3.15.6.6) is",
            ));
        }
        // No byte copy of the kernel's compiled code copies a parameter's
        // argument to the frame at entry (of the 50 `move.b (Am)+,(An)+`
        // copies of codegen-patterns 5.2, "Arrays of char", the one at a
        // routine's start, ACL_ 0xE45134, copies into an `out`
        // parameter).  SR10.2 /etc/invol copies an array of char so
        // (reported, not the kernel: get_length 0x9630 `movea.l (8,A6),A0;
        // lea (-40,A6),A1; moveq #31,D0; move.b (A0)+,(A1)+; dbf`; bead
        // domain-pascal-hi5e): a byte copy as the body's first statement,
        // best effort.  Other one-byte elements stay refused.
        if byte_copy(p, prm.ty) == ByteCopy::Chars {
            best_effort(
                p.var(prm.var).span,
                "copying a value parameter that is an array of char at entry (byte by byte; no \
                 kernel site) is",
            )?;
            chars.push(Stmt {
                kind: StmtKind::Copy {
                    dst: Addr::Frame(copy),
                    src: Addr::Indirect {
                        base: Box::new(Expr::Load {
                            addr: Addr::Frame(prm.value_offset),
                            ty: ptr_scalar(p),
                        }),
                        offset: 0,
                    },
                    bytes: p.types.size(prm.ty),
                    chars: true,
                },
                span: p.var(prm.var).span,
            });
            continue;
        }
        // A varying string: as many longwords as its length takes, not the
        // declared size, which a short constant's cell does not have
        // (/etc/color7_ee_write 0x826A `lea (-144,A6),A2; move.w (A1),D0;
        // addq.w #2,D0; lsr.w #2,D0; move.l (A1)+,(A2)+; dbf D0`; bead
        // domain-pascal-v3gw9), as the body's first statement.  Its slot
        // is whole longwords (`Checker::place_object`).
        if matches!(p.types.kind(p.types.canon(prm.ty)), TypeKind::Varying { .. }) {
            let bytes = p.types.size(prm.ty);
            chars.push(Stmt {
                kind: StmtKind::VaryingCopy {
                    dst: Addr::Frame(copy),
                    src: Addr::Indirect {
                        base: Box::new(Expr::Load {
                            addr: Addr::Frame(prm.value_offset),
                            ty: ptr_scalar(p),
                        }),
                        offset: 0,
                    },
                    dst_bytes: bytes.next_multiple_of(4),
                    src_bytes: bytes,
                },
                span: p.var(prm.var).span,
            });
            continue;
        }
        if byte_copy(p, prm.ty) != ByteCopy::No {
            return Err(unsupported(
                p.var(prm.var).span,
                "copying a value parameter that is an array of char or of one-byte elements (the \
                 original's entry copy of one is not seen: codegen-patterns 5.2 \"Arrays of \
                 char\", bead domain-pascal-4lf1) is",
            ));
        }
        out.push(ParamCopy {
            slot: prm.value_offset,
            copy,
            bytes: p.types.size(prm.ty),
            span: p.var(prm.var).span,
        });
    }
    Ok((out, chars))
}

/// The parameters passed by value, in parameter order (ref 5.2 Table 5-1,
/// p. 5-5).  Only scalar-sized ones: a by-value parameter of another size
/// cannot be read as one value anyway.
fn value_params(p: &Program, r: &Routine) -> Vec<ValueParam> {
    r.params
        .iter()
        .filter(|prm| prm.passing() == Passing::ByValue && !prm.conv.local_copy)
        .filter_map(|prm| {
            width_of_type(&p.types, prm.ty).map(|width| ValueParam {
                offset: prm.value_offset,
                ty: scalar_of_type(&p.types, prm.ty, width),
            })
        })
        .collect()
}

fn result_spec(p: &Program, r: &Routine, res: &dpc_sema::FnResult) -> Res<ResultSpec> {
    let class = match res.reg {
        ResultReg::Data => ResultClass::Data,
        // codegen-patterns 3, "Pointer results": in A0 by default (ref
        // 5.5.10, p. 5-20); which forms are compiled is the selector's
        // business.
        ResultReg::Address => ResultClass::Address,
        // `d0_return` (ref 5.5.10, p. 5-20: "Puts the value of the
        // returned pointer in A0 and also in data register D0"): selected
        // as a pointer result, copied at the end
        // ([`Function::result_in_both`]).
        ResultReg::AddressAndData => ResultClass::Address,
        // A 4-byte record: in D0 as a longword (codegen-patterns 3,
        // "Record results"); the result variable stays in its frame slot
        // ([`record_result_assignment`]).
        ResultReg::Record => {
            array_result(p, res.ty, r.span)?;
            ResultClass::Data
        }
        // Through a hidden address, no register (`lower_routine_in_context`
        // gives such a function no [`ResultSpec`]).
        ResultReg::Hidden => unreachable!("a hidden-address result has no result register"),
        ResultReg::Unknown => {
            return Err(Diagnostic::error(
                r.span,
                dpc_sema::conv::unknown_result_message(res.ty, &p.types),
            ))
        }
    };
    // The result variable of a volatile type (`function f: [volatile]
    // integer32`, ref 3.15.1): the selector may hold the result variable in
    // a register, which a volatile object never is (ref 3.15.1 p. 3-56;
    // [`scalar_locals`]); how the original treated one is not seen.
    if p.types.has_volatile_part(res.ty) {
        return Err(unsupported(
            r.span,
            "a function result of a volatile, atomic or device type (ref 3.15.1-3.15.3) is",
        ));
    }
    let size = p.types.size(res.ty);
    let width = width_of_type(&p.types, res.ty)
        .ok_or_else(|| unsupported(r.span, format!("a {size}-byte function result is")))?;
    let mut ty = scalar_of_type(&p.types, res.ty, width);
    // A 4-byte integer result in A0 (`a0_return`, ref 5.5.11 p. 5-20:
    // "Puts into A0 any values returned from that routine that should go
    // into a register"): returned as the selector returns a pointer.  The
    // image's TTY_$I_GET_DESC 0xE667B0 and SIO_$I_GET_DESC 0xE66808 (read
    // as integer32 `a0_return` functions by ../source, after their callers'
    // `move.l A0,D0` parking) end with the pointer-result form
    // (codegen-patterns 3, "Pointer results").
    if class == ResultClass::Address && !ty.pointer && width == ptr_ty().width {
        ty = ptr_ty();
    }
    Ok(ResultSpec { class, ty })
}

/// The statements of `r`'s body.
fn lower_body(
    p: &Program,
    id: RoutineId,
    r: &Routine,
    result: Option<ResultSpec>,
    uplevel: &[(i32, u32)],
) -> Res<(Vec<Stmt>, Vec<i32>, usize, Vec<(i32, usize)>, Vec<u32>)> {
    let block = r.body.as_ref().expect("routine with a body");
    RESULT_TEMPS.with(|t| t.borrow_mut().clear());
    real::reset_temps();
    let labels = routine_labels(&block.stmts)?;
    let cx = Cx {
        p,
        id,
        r,
        result,
        labels,
        uplevel,
        with_temps: Default::default(),
        with_elem_temps: Default::default(),
        with_slot_of: Default::default(),
        for_indices: Default::default(),
        hidden_assigned: Default::default(),
    };
    let mut out = cx.seq(&block.stmts)?;
    // A result slot a nested routine assigns (an uplevel object): the
    // function's own assignments store into it too, and it is loaded into
    // the result register at each `return` and at the end (db's fp,
    // get_fp_input's result at -0x1B0, written by bad_spec).
    // So is a result in a register assigned by elements or fields, whether
    // or not it is assigned whole too, and a record result assigned other
    // than once by the last statement (Reported by ../source: /lib/gprlib
    // text.pas gpr_status 0x130D0..0x1312E, `move.l #..,(-8,A6)` in four
    // arms of a case, `move.l (8,A6),(-8,A6)` in the last, then one
    // `move.l (-8,A6),D0` before the epilogue, 0x13128; gprlib gap 99,
    // bead domain-pascal-y175).
    let parts = r.result.is_some() && !is_hidden_result(r) && assigns_result_part(&block.stmts, id);
    if let (Some(res), Some(v)) = (result, r.result.as_ref().and_then(|x| x.var)) {
        if let dpc_sema::Storage::Frame { offset } = p.var(v).storage {
            let nested = uplevel.iter().any(|&(o, _)| o == offset) && !is_hidden_result(r);
            let transferred = res.class == ResultClass::Address && transfers_integer_result(p, &block.stmts, id);
            if nested || parts || transferred || (is_record_result(r) && !record_result_once(&out)) {
                if parts || is_record_result(r) {
                    record_result_note(&out, r.span, nested)?;
                }
                fn rewrite(body: &mut Vec<Stmt>, slot: i32, ty: Scalar) {
                    let load = || Expr::Load {
                        addr: Addr::Frame(slot),
                        ty,
                    };
                    let mut k = 0;
                    while k < body.len() {
                        match &mut body[k].kind {
                            // The slot itself, just stored
                            // ([`record_result_assignment`]).
                            StmtKind::SetResult(Expr::Load {
                                addr: Addr::Frame(o), ..
                            }) if *o == slot => {
                                body.remove(k);
                                continue;
                            }
                            StmtKind::SetResult(e) => {
                                let e = std::mem::replace(e, Expr::Const { value: 0, ty });
                                body[k].kind = StmtKind::Store {
                                    addr: Addr::Frame(slot),
                                    value: e,
                                };
                            }
                            StmtKind::Return => {
                                let span = body[k].span;
                                body.insert(k, Stmt { kind: StmtKind::SetResult(load()), span });
                                k += 1;
                            }
                            StmtKind::If { then_, else_, .. } => {
                                rewrite(then_, slot, ty);
                                rewrite(else_, slot, ty);
                            }
                            StmtKind::Repeat { body: b, .. } | StmtKind::While { body: b, .. } => {
                                rewrite(b, slot, ty)
                            }
                            StmtKind::For(l) => rewrite(&mut l.body, slot, ty),
                            StmtKind::Case { arms, otherwise, .. } => {
                                for a in arms {
                                    rewrite(&mut a.body, slot, ty);
                                }
                                if let Some(o) = otherwise {
                                    rewrite(o, slot, ty);
                                }
                            }
                            _ => {}
                        }
                        k += 1;
                    }
                }
                rewrite(&mut out, offset, res.ty);
                out.push(Stmt {
                    kind: StmtKind::SetResult(Expr::Load {
                        addr: Addr::Frame(offset),
                        ty: res.ty,
                    }),
                    span: r.span,
                });
            }
        }
    }
    let with_temps = cx.with_temps.into_inner();
    let elem_temps = cx.with_elem_temps.get();
    let with_slot_of = cx.with_slot_of.into_inner();
    let result_temps = RESULT_TEMPS.with(|t| t.take());
    check_uplevel_indices(&out, uplevel)?;
    check_for_indices(&mut out)?;
    if r.result.is_some() {
        // ISO requires an assignment to the function variable (the
        // reference's error "No assignment to function variable"); a body
        // with none is not compiled.
        let mut assigned = cx.hidden_assigned.get();
        crate::visit_stmts(&out, &mut |s| {
            assigned |= matches!(s.kind, StmtKind::SetResult(_));
        });
        // Assigned only by elements or fields (`f[i] := x`, `f.a := x`;
        // SR9's /com/lbr fix_oname) through a hidden address: the stores
        // reach the caller's object already.  (One in a register is loaded
        // from its slot, above.)
        assigned |= is_hidden_result(r) && assigns_result_part(&block.stmts, id);
        // Ref 9 Diagnostic Messages: "No assignment to function variable"
        // is an error only under -std (p. 9-44: "NOTE: This is an error only
        // if you compile with the -std option"): otherwise compiled, the
        // result left as it is (Reported by ../source: /lib translations,
        // bead domain-pascal-l4qy).  Best effort: no image form compared.
        if !assigned {
            best_effort(
                r.span,
                "a function with no assignment to its result (compiled, the result left \
                 unset: an error only under -std) is",
            )?;
        }
    }
    Ok((out, with_temps, elem_temps, with_slot_of, result_temps))
}

/// No `for` loop of `body` has an index that a nested routine reaches
/// (bead domain-pascal-thc).  The selector keeps an index in a register
/// for its loop (codegen-patterns 7.4), where a nested routine called from
/// the body would not see it.  The image keeps such an index in the frame:
/// RINGLOG_$CNTL 0xE72226, whose nested 0xE721CC runs its own loop over
/// the same variable through the static link (0xE721F0 `move.w
/// #1,(-2,A2)`, 0xE7220A `addq.w #1,(-2,A2)`), steps its loop at
/// 0xE72296..0xE722B0 in memory (`clr.w (-2,A6)`, `muls.w (-2,A6),D1`,
/// `addq.w #1,(-2,A6)`, beside the `dbf` count in D0): `Cx::for_loop`
/// gives such a loop a [`ForLoop::home`], so this holds by construction
/// (a check kept for the loops of the register form).
fn check_uplevel_indices(body: &[Stmt], uplevel: &[(i32, u32)]) -> Res<()> {
    if uplevel.is_empty() {
        return Ok(());
    }
    for st in body {
        let inner: Vec<&[Stmt]> = match &st.kind {
            StmtKind::For(l) => {
                if l.home.is_none() && overlaps(uplevel, l.index.offset, l.index.ty.bytes()) {
                    return Err(unsupported(
                        st.span,
                        "a `for` loop whose index a nested routine reaches (kept in the frame, \
                         RINGLOG_$CNTL 0xE72296..0xE722B0, codegen-patterns 7.4) is",
                    ));
                }
                vec![&l.body]
            }
            StmtKind::If { then_, else_, .. } => vec![then_, else_],
            StmtKind::Repeat { body, .. } | StmtKind::While { body, .. } => vec![body],
            StmtKind::Case {
                arms, otherwise, ..
            } => arms
                .iter()
                .map(|a| a.body.as_slice())
                .chain(otherwise.as_deref())
                .collect(),
            _ => vec![],
        };
        for b in inner {
            check_uplevel_indices(b, uplevel)?;
        }
    }
    Ok(())
}

/// The index variables of the [`StmtKind::For`] loops of `body` are read
/// only inside loops over them, whole, or after one, and never assigned or
/// addressed outside them (ref p. 4-89: "You may not assign a value to
/// index_variable within the body of the for loop").  The selector keeps an
/// index in a register (codegen-patterns 7.4); inside its loop it may also
/// be passed by address to a value or `in` parameter (its register stored
/// to its slot first, "The index passed by address").
///
/// A read after the loop (legal after `exit`, `goto` or `return`, ref p.
/// 4-90; after normal termination Domain Pascal "forbids the use of the
/// value" and warns, message 235, "Potential illegal use of FOR index
/// variable", Diagnostic Messages p. 9-31) reads the register the loop
/// left: the image keeps the
/// index there, one step past the last value after normal termination
/// (codegen-patterns 7.4, "The index read after its loop").  Accepted
/// where the read lies in the statements after it in the same sequence,
/// with no other loop over the index nested among them and no label there
/// that a `goto` from elsewhere reaches; a loop with a run-time bound has
/// the target set the index before its guard (bead domain-pascal-trdz).
///
/// The refusal, and the index it is about when keeping that index in
/// memory makes the use an ordinary one ([`check_for_indices`]).
fn check_for_indices_once(body: &[Stmt]) -> Result<(), (Diagnostic, Option<i32>)> {
    /// A loop whose index the statements after it may read
    /// ([`Check::after`]).
    struct After {
        offset: i32,
        /// The [`Check::depth`] of the sequence holding the loop.
        depth: usize,
        /// The labels every `goto` to which lies in the loop or after it.
        labels: Vec<u32>,
        /// Why a read here is refused, once something between the loop
        /// and the read makes it so.
        taint: Option<&'static str>,
    }
    struct Check {
        /// Every `for` index of the body.
        all: Vec<ValueParam>,
        /// The indices of the loops being walked.
        active: Vec<i32>,
        /// The loops the statement being walked follows in a sequence.
        after: Vec<After>,
        /// Nesting of statement sequences.
        depth: usize,
        /// `(label, gotos)` of the routine.
        gotos: Vec<(u32, usize)>,
        /// The index of the loop whose bounds are being walked.
        bounding: Vec<i32>,
        /// The homes of the loops being walked whose index is kept in
        /// memory ([`ForLoop::home`]).
        homes: Vec<Addr>,
        span: Span,
        /// The index whose use outside its loops the last refusal was
        /// about, when keeping it in memory instead serves
        /// ([`check_for_indices`]).
        culprit: std::cell::Cell<Option<i32>>,
    }
    /// The `goto`s of `body`, by label.
    fn gotos_of(body: &[Stmt], out: &mut Vec<(u32, usize)>) {
        crate::visit_stmts(body, &mut |s| {
            if let StmtKind::Goto(l) = s.kind {
                match out.iter_mut().find(|e| e.0 == l) {
                    Some(e) => e.1 += 1,
                    None => out.push((l, 1)),
                }
            }
        });
    }
    impl Check {
        fn hit(&self, o: i32, size: u32) -> bool {
            self.all
                .iter()
                .any(|l| o < l.offset + l.ty.bytes() as i32 && l.offset < o + size as i32)
        }
        /// The size of the `for` index at `o` (a byte, a word or a
        /// longword).
        fn index_bytes(&self, o: i32) -> i32 {
            self.all
                .iter()
                .find(|l| l.offset == o)
                .map_or(2, |l| l.ty.bytes() as i32)
        }
        /// Whether a load of `ty` at `o` reads a `for` index whole.
        fn whole(&self, o: i32, ty: &Scalar) -> bool {
            self.all
                .iter()
                .any(|l| l.offset == o && l.ty.width == ty.width)
        }
        fn bad(&self, o: i32, size: u32) -> Diagnostic {
            self.culprit.set(
                self.all
                    .iter()
                    .find(|l| o < l.offset + l.ty.bytes() as i32 && l.offset < o + size as i32)
                    .map(|l| l.offset),
            );
            unsupported(
                self.span,
                "the index variable of a `for` loop assigned, addressed or read in part outside \
                 its loops \
                 (another live range of the variable, in another register: AREA_$FREE_\
                 SEGMENTS 0xE0863C `move.w D3,D2` for `n := first_n` after a loop over n in \
                 D5; not modelled, codegen-patterns 7.4) is",
            )
        }
        /// A whole read of the index at `o` outside its loops.
        fn read(&self, o: i32) -> Res<()> {
            // Every refusal of [`Self::read_at`] is of a read that an index
            // kept in memory makes an ordinary one.
            let r = self.read_at(o);
            if r.is_err() {
                self.culprit.set(Some(o));
            }
            r
        }
        fn read_at(&self, o: i32) -> Res<()> {
            if self.bounding.contains(&o) {
                // `for i := 1 to i do` after an earlier loop over i: the
                // bound would read the register that loop left while the
                // new loop takes the variable over (no site seen).
                return Err(unsupported(
                    self.span,
                    "a `for` loop whose bound reads its own index variable (the value an earlier \
                     loop left; no site seen, codegen-patterns 7.4) is",
                ));
            }
            let Some(a) = self.after.iter().rev().find(|a| a.offset == o) else {
                return Err(unsupported(
                    self.span,
                    "the index variable of a `for` loop read before its loop or outside the \
                     statements that follow the loop in its sequence (codegen-patterns 7.4) is",
                ));
            };
            // A loop with a run-time bound: the target sets the index
            // before the guard, so that a loop the guard skips leaves it
            // `from` (XNS_IDP_$REGISTER_ADDR 0xE1905E reads D1, which the
            // image sets at 0xE1902A after the guard; best effort, the
            // target's warning; bead domain-pascal-trdz).
            match a.taint {
                Some(m) => Err(unsupported(self.span, m)),
                None => Ok(()),
            }
        }
        fn addr(&self, a: &Addr, size: u32) -> Res<()> {
            match a {
                Addr::Frame(o)
                    if self
                        .active
                        .iter()
                        .any(|&l| *o < l + self.index_bytes(l) && l < *o + size as i32) =>
                {
                    Err(unsupported(
                        self.span,
                        "the index variable of a `for` loop assigned, addressed or read in part \
                         in its loop (ref p. 4-89: \"You may not assign a value to \
                         index_variable within the body of the for loop\") is",
                    ))
                }
                Addr::Frame(o) if self.hit(*o, size) => Err(self.bad(*o, size)),
                Addr::Frame(_)
                | Addr::Enclosing(_)
                | Addr::Static(_)
                | Addr::OtherStatic { .. }
                | Addr::Symbol { .. }
                | Addr::Const(_) => Ok(()),
                Addr::Volatile { addr, .. } => self.addr(addr, size),
                // The whole object is reached through the base.
                Addr::Indirect { base, .. } => self.expr(base),
                Addr::Index { base, index, .. } => {
                    self.addr(base, 1)?;
                    self.expr(index)
                }
            }
        }
        fn expr(&self, e: &Expr) -> Res<()> {
            match e {
                Expr::Load {
                    addr: Addr::Frame(o),
                    ty,
                } if self.active.contains(o) && self.whole(*o, ty) => Ok(()),
                Expr::Load {
                    addr: Addr::Frame(o),
                    ty,
                } if self.whole(*o, ty) => self.read(*o),
                Expr::Load { addr, ty } => self.addr(addr, ty.bytes()),
                Expr::Bits { addr, field, .. } => self.addr(addr, field.unit.bytes()),
                Expr::AddrOf(a) => self.addr(a, 1),
                Expr::Const { .. } => Ok(()),
                Expr::SetMember { elem, set, .. } => {
                    self.expr(elem)?;
                    self.expr(set)
                }
                Expr::SetMemberAt { elem, set, bytes, .. } => {
                    self.expr(elem)?;
                    self.addr(set, *bytes)
                }
                Expr::BitElem {
                    array,
                    bytes,
                    index,
                    ..
                } => {
                    self.expr(index)?;
                    self.addr(array, *bytes)
                }
                Expr::Binary { lhs, rhs, .. } | Expr::SetOp { lhs, rhs, .. } => {
                    self.expr(lhs)?;
                    self.expr(rhs)
                }
                Expr::Unary { operand: x, .. }
                | Expr::Convert { value: x, .. }
                | Expr::SetSr(x)
                | Expr::SetOf { elem: x, .. } => self.expr(x),
                Expr::Call { call, .. } => self.call(call),
                Expr::Test(c) => self.cond(c),
            }
        }
        fn call(&self, c: &Call) -> Res<()> {
            for a in &c.args {
                match a {
                    Arg::Value { value, .. } | Arg::Temp { value, .. } => self.expr(value)?,
                    // The index of a loop being walked passed to a value or
                    // `in` parameter by address: the selector stores its
                    // register to the variable's slot first
                    // (codegen-patterns 7.4, "The index passed by
                    // address").  To a `var`, `out` or `in out` one the
                    // callee could assign it (ref p. 4-89: "You may not
                    // assign a value to index_variable within the body").
                    Arg::Address {
                        addr: Addr::Frame(o),
                        writable: false,
                        ..
                    } if self.active.contains(o) => {}
                    Arg::Address { addr, .. } => self.addr(addr, 1)?,
                    Arg::Call { call, .. } => self.call(call)?,
                }
            }
            if let Some(x) = c.pointer() {
                self.expr(x)?;
            }
            Ok(())
        }
        fn cond(&self, c: &Cond) -> Res<()> {
            match c {
                Cond::Compare { lhs, rhs, .. } => {
                    self.expr(lhs)?;
                    self.expr(rhs)
                }
                Cond::Test(e) | Cond::Odd(e) => self.expr(e),
                Cond::Not(x) => self.cond(x),
                Cond::AndThen(a, b) | Cond::OrElse(a, b) | Cond::And(a, b) | Cond::Or(a, b) => {
                    self.cond(a)?;
                    self.cond(b)
                }
                Cond::Block { lhs, rhs, size, .. } => {
                    self.addr(lhs, *size)?;
                    self.addr(rhs, *size)
                }
                Cond::SetEmpty { set, size } => self.addr(set, *size),
            }
        }
        fn stmts(&mut self, body: &[Stmt]) -> Res<()> {
            self.depth += 1;
            let base = self.after.len();
            for (k, st) in body.iter().enumerate() {
                self.span = st.span;
                match &st.kind {
                    StmtKind::SetResult(e) | StmtKind::Discard(e) => self.expr(e)?,
                    StmtKind::Store { addr, value } => {
                        self.addr(addr, value.ty().bytes())?;
                        self.expr(value)?;
                    }
                    StmtKind::StoreBits {
                        addr, field, value, ..
                    } => {
                        self.addr(addr, field.unit.bytes())?;
                        self.expr(value)?;
                    }
                    StmtKind::StoreBitElem {
                        array,
                        bytes,
                        index,
                        ..
                    }
                    | StmtKind::StoreSetMember {
                        set: array,
                        bytes,
                        elem: index,
                        ..
                    } => {
                        self.addr(array, *bytes)?;
                        self.expr(index)?;
                    }
                    StmtKind::StoreSetConst { set, bits } => self.addr(set, bits.len() as u32)?,
                    StmtKind::StoreSetRange {
                        set, bytes, lo, hi, ..
                    } => {
                        self.addr(set, *bytes)?;
                        self.expr(hi)?;
                        self.expr(lo)?;
                    }
                    StmtKind::Copy {
                        dst, src, bytes, ..
                    } => {
                        self.addr(dst, *bytes)?;
                        self.addr(src, *bytes)?;
                    }
                    StmtKind::VaryingCopy {
                        dst,
                        src,
                        dst_bytes,
                        src_bytes,
                    } => {
                        self.addr(dst, *dst_bytes)?;
                        self.addr(src, *src_bytes)?;
                    }
                    StmtKind::Call(c) => self.call(c)?,
                    StmtKind::Fill { start, value, .. } => {
                        self.addr(start, 1)?;
                        self.expr(value)?;
                    }
                    StmtKind::If { cond, then_, else_ } => {
                        self.cond(cond)?;
                        self.stmts(then_)?;
                        self.stmts(else_)?;
                    }
                    StmtKind::Repeat { body, until } => {
                        self.stmts(body)?;
                        if let Some(u) = until {
                            self.cond(u)?;
                        }
                    }
                    StmtKind::While { cond, body } => {
                        self.cond(cond)?;
                        self.stmts(body)?;
                    }
                    // An index kept in memory: its bounds are evaluated
                    // before it is set (`Selector::for_wide`), it is read
                    // in memory after the loop; only a loop over it nested
                    // in another one is refused, as below.
                    StmtKind::For(ForLoop {
                        home: Some(h),
                        from,
                        to,
                        body: inner,
                        ..
                    }) => {
                        self.expr(from)?;
                        self.expr(to)?;
                        if self.homes.contains(h) {
                            return Err(unsupported(
                                self.span,
                                "a `for` loop over the index of an enclosing `for` loop (an \
                                 assignment of its index, ref p. 4-89) is",
                            ));
                        }
                        self.homes.push(h.clone());
                        self.stmts(inner)?;
                        self.homes.pop();
                    }
                    StmtKind::For(l) => {
                        self.bounding.push(l.index.offset);
                        let bounds = self.expr(&l.from).and_then(|()| self.expr(&l.to));
                        self.bounding.pop();
                        bounds?;
                        if self.active.contains(&l.index.offset) {
                            // A loop over the index of an enclosing loop
                            // assigns it.
                            return Err(unsupported(
                                self.span,
                                "a `for` loop over the index of an enclosing `for` loop (an \
                                 assignment of its index, ref p. 4-89) is",
                            ));
                        }
                        let off = l.index.offset;
                        // A loop over the index among the statements after
                        // an earlier loop over it: a read after both may be
                        // reached from either (refused); a later loop of
                        // the same sequence replaces the earlier.
                        let depth = self.depth;
                        self.after.retain(|a| a.offset != off || a.depth != depth);
                        for a in &mut self.after {
                            if a.offset == off {
                                a.taint.get_or_insert(
                                    "the index variable of a `for` loop read after it where \
                                     another loop over it, nested among the statements \
                                     between, may have set it (two live ranges meeting; not \
                                     modelled, codegen-patterns 7.4) is",
                                );
                            }
                        }
                        self.active.push(off);
                        self.stmts(&l.body)?;
                        self.active.pop();
                        let mut mine = Vec::new();
                        gotos_of(&l.body, &mut mine);
                        gotos_of(&body[k + 1..], &mut mine);
                        let labels = mine
                            .iter()
                            .filter(|(lab, n)| self.gotos.contains(&(*lab, *n)))
                            .map(|&(lab, _)| lab)
                            .collect();
                        self.after.push(After {
                            offset: off,
                            depth,
                            labels,
                            taint: None,
                        });
                    }
                    StmtKind::Label(lab) => {
                        for a in &mut self.after {
                            if !a.labels.contains(lab) {
                                a.taint.get_or_insert(
                                    "the index variable of a `for` loop read after it past a \
                                     label a `goto` from before the loop reaches (the index \
                                     not set on that path; not modelled, codegen-patterns 7.4) \
                                     is",
                                );
                            }
                        }
                    }
                    StmtKind::Case {
                        selector,
                        arms,
                        otherwise,
                    } => {
                        self.expr(selector)?;
                        for a in arms {
                            self.stmts(&a.body)?;
                        }
                        if let Some(o) = otherwise {
                            self.stmts(o)?;
                        }
                    }
                    StmtKind::Return
                    | StmtKind::Disable
                    | StmtKind::Enable
                    | StmtKind::Exit
                    | StmtKind::Next
                    | StmtKind::Goto(_) => {}
                }
            }
            self.after.truncate(base);
            self.depth -= 1;
            Ok(())
        }
    }
    fn collect(body: &[Stmt], out: &mut Vec<ValueParam>) {
        for st in body {
            match &st.kind {
                StmtKind::For(l) => {
                    // An index kept in memory ([`ForLoop::home`]) is an
                    // ordinary variable outside its loop.
                    if l.home.is_none() {
                        out.push(l.index);
                    }
                    collect(&l.body, out);
                }
                StmtKind::If { then_, else_, .. } => {
                    collect(then_, out);
                    collect(else_, out);
                }
                StmtKind::Repeat { body, .. } | StmtKind::While { body, .. } => collect(body, out),
                StmtKind::Case {
                    arms, otherwise, ..
                } => {
                    for a in arms {
                        collect(&a.body, out);
                    }
                    if let Some(o) = otherwise {
                        collect(o, out);
                    }
                }
                _ => {}
            }
        }
    }
    let mut all = Vec::new();
    collect(body, &mut all);
    let mut homes = false;
    crate::visit_stmts(body, &mut |s| {
        homes |= matches!(&s.kind, StmtKind::For(l) if l.home.is_some())
    });
    if all.is_empty() && !homes {
        return Ok(());
    }
    let mut gotos = Vec::new();
    gotos_of(body, &mut gotos);
    let mut check = Check {
        all,
        active: Vec::new(),
        after: Vec::new(),
        depth: 0,
        gotos,
        bounding: Vec::new(),
        homes: Vec::new(),
        span: body[0].span,
        culprit: Default::default(),
    };
    check.stmts(body).map_err(|d| (d, check.culprit.get()))
}

/// [`check_for_indices_once`] until it holds: an index used outside its
/// loops in a way the check refuses for an index held in a register
/// (assigned, addressed or read in part there, as AREA_$FREE_SEGMENTS's
/// `n := first_n` after a loop over n; read before its loop, or after it
/// where another loop over it or a label intervenes) is kept in memory by
/// every loop over it instead ([`ForLoop::home`]), where any use of it is
/// an ordinary variable's.  Best effort (not byte-identical; bead
/// domain-pascal-trdz): the image holds such a variable in registers, one
/// per live range (AREA_$FREE_SEGMENTS 0xE0863C `move.w D3,D2` for `n :=
/// first_n` after a loop over n in D5), which `dpc` does not model.
fn check_for_indices(body: &mut [Stmt]) -> Res<()> {
    loop {
        match check_for_indices_once(body) {
            Ok(()) => return Ok(()),
            Err((d, Some(o))) => {
                if !rehome_index(body, o) {
                    return Err(d);
                }
                dpc_syntax::diag::best_effort(d)?;
            }
            Err((d, None)) => return Err(d),
        }
    }
}

/// Keep the index of every `for` loop of `body` over the local at frame
/// offset `off` in memory, at its own slot ([`check_for_indices`]);
/// whether there was one.
fn rehome_index(body: &mut [Stmt], off: i32) -> bool {
    let mut hit = false;
    for s in body {
        match &mut s.kind {
            StmtKind::For(l) => {
                if l.home.is_none() && l.index.offset == off {
                    l.home = Some(Addr::Frame(off));
                    l.index.offset = 0;
                    hit = true;
                }
                hit |= rehome_index(&mut l.body, off);
            }
            StmtKind::If { then_, else_, .. } => {
                hit |= rehome_index(then_, off);
                hit |= rehome_index(else_, off);
            }
            StmtKind::Repeat { body, .. } | StmtKind::While { body, .. } => {
                hit |= rehome_index(body, off)
            }
            StmtKind::Case {
                arms, otherwise, ..
            } => {
                for a in arms {
                    hit |= rehome_index(&mut a.body, off);
                }
                if let Some(o) = otherwise {
                    hit |= rehome_index(o, off);
                }
            }
            _ => {}
        }
    }
    hit
}

/// What statement lowering needs to know about the routine.
struct Cx<'a> {
    p: &'a Program,
    id: RoutineId,
    r: &'a Routine,
    result: Option<ResultSpec>,
    /// The labels prefixing statements of the routine, by name, and
    /// their numbers ([`StmtKind::Label`]; [`routine_labels`]).
    labels: Vec<String>,
    /// The objects of the routine's frame its nested routines reach
    /// ([`Function::uplevel_refs`]).
    uplevel: &'a [(i32, u32)],
    /// The `with` temporaries allocated so far ([`Function::with_temps`]).
    with_temps: std::cell::RefCell<Vec<i32>>,
    /// How many of [`Self::with_temps`] hold an array element's address
    /// (the ones given a frame slot: [`with_slots`]).
    with_elem_temps: std::cell::Cell<usize>,
    /// Those that have one: the temporary, and which of the slots.
    with_slot_of: std::cell::RefCell<Vec<(i32, usize)>>,
    /// The frame offsets of the indices of the `for` loops whose bodies
    /// are being lowered ([`Cx::with_stmt`]).
    for_indices: std::cell::RefCell<Vec<i32>>,
    /// The body assigns its hidden-address result
    /// ([`hidden_result_assignment`]).
    hidden_assigned: std::cell::Cell<bool>,
}

thread_local! {
    /// The data section of the routine being lowered
    /// ([`lower_routine_in_context`]): a static variable of another is an
    /// [`Addr::OtherStatic`] ([`var_addr`]).
    static DATA_SECTION: std::cell::RefCell<Option<String>> =
        const { std::cell::RefCell::new(None) };
}

/// Sets [`DATA_SECTION`] for the lowering of one routine and restores the
/// previous value however it ends.
struct DataSectionScope(Option<String>);

impl DataSectionScope {
    fn enter(section: &str) -> DataSectionScope {
        DataSectionScope(DATA_SECTION.with(|d| d.replace(Some(section.to_string()))))
    }
}

impl Drop for DataSectionScope {
    fn drop(&mut self) {
        let prev = self.0.take();
        DATA_SECTION.with(|d| *d.borrow_mut() = prev);
    }
}

thread_local! {
    /// The records of the `with` statements whose bodies are being lowered
    /// (ref "With", pp. 4-211..4-214): the [`dpc_sema::WithId`], the
    /// record designator as written, and the address the body's
    /// references to the record stand for ([`Cx::with_stmt`]).
    static WITHS: std::cell::RefCell<Vec<(u32, SExpr, Addr)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// Under `--with-pointer-slots`, the pointer variables whose `with v^`
    /// body is being lowered and the address of the temporary that holds
    /// their value ([`Cx::with_stmt`]): the body never changes `v`
    /// ([`Cx::with_stable`]), and a reference to it reads the temporary.
    static WITH_POINTERS: std::cell::RefCell<Vec<(VarId, Addr)>> =
        const { std::cell::RefCell::new(Vec::new()) };
    /// The same for a pointer that is a field of an enclosing `with`'s
    /// record (`with p^, q^ do`, `q` a field of `p^`; [`with_field`]).
    static WITH_FIELDS: std::cell::RefCell<Vec<((u32, u32), Addr)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// Whether offset `o` of the routine's own data block ([`Addr::Static`])
/// lies among the unit's large statics (`dpc_sema::Program::large_statics`;
/// [`crate::Function::large_statics_from`]).
fn large_static(p: &Program, o: i32) -> bool {
    DATA_SECTION.with(|d| {
        let d = d.borrow();
        p.large_statics.iter().any(|(s, from)| {
            d.as_ref().is_none_or(|x| x == s) && i64::from(o) >= i64::from(*from)
        })
    })
}

/// Address `a` split into the address with no constant displacement and
/// that displacement, for an array's base under a `with` element
/// ([`Cx::with_stmt`]): a frame, data-area, symbol or pointer base.  An
/// element of an outer array and a volatile wrapper are kept whole.
fn base_displacement(a: Addr) -> (Addr, i32) {
    match a {
        Addr::Frame(o) => (Addr::Frame(0), o),
        Addr::Enclosing(o) => (Addr::Enclosing(0), o),
        Addr::Static(o) => (Addr::Static(0), o),
        Addr::OtherStatic { section, offset } => (Addr::OtherStatic { section, offset: 0 }, offset),
        Addr::Symbol { name, offset } => (Addr::Symbol { name, offset: 0 }, offset),
        Addr::Indirect { base, offset } => (Addr::Indirect { base, offset: 0 }, offset),
        a => (a, 0),
    }
}

/// The designator and address bound to `with` record `w`
/// ([`WITHS`]).
fn with_binding(w: dpc_sema::WithId) -> (SExpr, Addr) {
    try_with_binding(w).expect("a with record is referenced inside its with statement")
}

/// [`with_binding`], or `None` outside the record's `with` statement.
fn try_with_binding(w: dpc_sema::WithId) -> Option<(SExpr, Addr)> {
    WITHS.with(|ws| {
        let ws = ws.borrow();
        ws.iter()
            .rev()
            .find(|(id, _, _)| *id == w.0)
            .map(|(_, e, a)| (e.clone(), a.clone()))
    })
}

/// Pops the bindings a `with` statement pushed ([`WITHS`]), however its
/// lowering ends.
struct WithScope(usize, usize, usize);

impl Drop for WithScope {
    fn drop(&mut self) {
        WITHS.with(|ws| ws.borrow_mut().truncate(self.0));
        WITH_POINTERS.with(|ws| ws.borrow_mut().truncate(self.1));
        WITH_FIELDS.with(|ws| ws.borrow_mut().truncate(self.2));
    }
}

/// The variable `e` designates part of, up to a dereference
/// (`v`, `v.f`, `v[i]`; through a `with` record its designator's).
fn root_var(e: &SExpr) -> Option<VarId> {
    match &e.kind {
        ExprKind::Var { var, uplevel: 0 } => Some(*var),
        ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => root_var(base),
        // A `with` record is a record, never the pointer variable asked
        // about; one not bound here (another statement's) has no root.
        ExprKind::WithRecord(w) => try_with_binding(*w).and_then(|(e, _)| root_var(&e)),
        _ => None,
    }
}

/// Whether variable `v` may be written by `stmts` (`assign`: assigned, a
/// `for` index) or has its address taken or passed in them (`addr(v)`, an
/// argument passed by address).
fn var_touched(stmts: &[SStmt], v: VarId, assign: bool) -> bool {
    fn expr(e: &SExpr, v: VarId) -> bool {
        match &e.kind {
            ExprKind::Const
            | ExprKind::Var { .. }
            | ExprKind::Result { .. }
            | ExprKind::WithRecord(_)
            | ExprKind::RoutineAddr(_) => false,
            ExprKind::Field { base, .. } => expr(base, v),
            ExprKind::Index { base, index, .. } => expr(base, v) || expr(index, v),
            ExprKind::Deref(x) | ExprKind::Unary { operand: x, .. } | ExprKind::Transfer(x) => {
                expr(x, v)
            }
            ExprKind::Binary { lhs, rhs, .. } => expr(lhs, v) || expr(rhs, v),
            ExprKind::SetCons(items) => items
                .iter()
                .any(|(a, b)| expr(a, v) || b.as_ref().is_some_and(|b| expr(b, v))),
            ExprKind::Call(c) => call(c, v),
            ExprKind::Builtin { builtin, args } => {
                (matches!(builtin, Builtin::Addr | Builtin::Eof | Builtin::Eoln) && args.iter().any(|a| root_var(a) == Some(v)))
                    || args.iter().any(|a| expr(a, v))
            }
        }
    }
    fn call(c: &SCall, v: VarId) -> bool {
        c.args.iter().any(|a| {
            (a.conv.passing == Passing::ByAddress && root_var(&a.expr) == Some(v))
                || expr(&a.expr, v)
        }) || matches!(&c.callee, SCallee::Pointer(x) if expr(x, v))
    }
    fn stmt(s: &SStmt, v: VarId, assign: bool) -> bool {
        let all = |ss: &[SStmt]| ss.iter().any(|s| stmt(s, v, assign));
        match &s.kind {
            SStmtKind::Empty | SStmtKind::Goto(_) | SStmtKind::Exit | SStmtKind::Next => false,
            SStmtKind::Return => false,
            SStmtKind::Labeled { stmt: x, .. } => stmt(x, v, assign),
            SStmtKind::Assign { target, value } => {
                (assign && root_var(target) == Some(v)) || expr(target, v) || expr(value, v)
            }
            SStmtKind::Call(c) => call(c, v),
            SStmtKind::Builtin { args, .. } => args.iter().any(|a| expr(a, v)),
            SStmtKind::Compound(b) => all(&b.stmts),
            SStmtKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                expr(cond, v)
                    || stmt(then_branch, v, assign)
                    || else_branch.as_ref().is_some_and(|e| stmt(e, v, assign))
            }
            SStmtKind::Case {
                expr: x,
                arms,
                otherwise,
            } => {
                expr(x, v)
                    || arms.iter().any(|a| stmt(&a.stmt, v, assign))
                    || otherwise.as_ref().is_some_and(|o| all(o))
            }
            SStmtKind::While { cond, body } => expr(cond, v) || stmt(body, v, assign),
            SStmtKind::Repeat { body, cond } => all(body) || expr(cond, v),
            SStmtKind::For {
                var,
                from,
                to,
                body,
                ..
            } => {
                (assign && root_var(var) == Some(v))
                    || expr(from, v)
                    || expr(to, v)
                    || stmt(body, v, assign)
            }
            SStmtKind::With { items, body } => {
                items.iter().any(|(_, r)| expr(r, v)) || stmt(body, v, assign)
            }
        }
    }
    stmts.iter().any(|s| stmt(s, v, assign))
}

/// How a statement uses an expression ([`walk_body`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Use {
    Read,
    /// Assigned, or a `for` index.
    Written,
    /// An argument passed by address.
    Passed,
    /// `addr(e)`.
    Addr,
}

/// Every expression in `stmts`, its parts after it: `f` is told how each is
/// used, the parts of a designator being read (`p` in `p^.n := 0`).
fn walk_body(stmts: &[SStmt], f: &mut dyn FnMut(&SExpr, Use)) {
    fn expr(e: &SExpr, u: Use, f: &mut dyn FnMut(&SExpr, Use)) {
        f(e, u);
        match &e.kind {
            ExprKind::Var { .. }
            | ExprKind::Const
            | ExprKind::Result { .. }
            | ExprKind::WithRecord(_)
            | ExprKind::RoutineAddr(_) => {}
            ExprKind::Field { base, .. } => expr(base, Use::Read, f),
            ExprKind::Index { base, index, .. } => {
                expr(base, Use::Read, f);
                expr(index, Use::Read, f);
            }
            ExprKind::Deref(x) | ExprKind::Unary { operand: x, .. } | ExprKind::Transfer(x) => {
                expr(x, Use::Read, f)
            }
            ExprKind::Binary { lhs, rhs, .. } => {
                expr(lhs, Use::Read, f);
                expr(rhs, Use::Read, f);
            }
            ExprKind::SetCons(items) => {
                for (a, b) in items {
                    expr(a, Use::Read, f);
                    if let Some(b) = b {
                        expr(b, Use::Read, f);
                    }
                }
            }
            ExprKind::Call(c) => call(c, f),
            ExprKind::Builtin { builtin, args } => {
                let u = if matches!(builtin, Builtin::Addr | Builtin::Eof | Builtin::Eoln) {
                    Use::Addr
                } else {
                    Use::Read
                };
                for a in args {
                    expr(a, u, f);
                }
            }
        }
    }
    fn call(c: &SCall, f: &mut dyn FnMut(&SExpr, Use)) {
        if let SCallee::Pointer(x) = &c.callee {
            expr(x, Use::Read, f);
        }
        for a in &c.args {
            let u = if a.conv.passing == Passing::ByAddress {
                Use::Passed
            } else {
                Use::Read
            };
            expr(&a.expr, u, f);
        }
    }
    fn one(s: &SStmt, f: &mut dyn FnMut(&SExpr, Use)) {
        walk_body(std::slice::from_ref(s), f)
    }
    for s in stmts {
        match &s.kind {
            SStmtKind::Empty
            | SStmtKind::Goto(_)
            | SStmtKind::Exit
            | SStmtKind::Next
            | SStmtKind::Return => {}
            SStmtKind::Labeled { stmt, .. } => one(stmt, f),
            SStmtKind::Assign { target, value } => {
                expr(target, Use::Written, f);
                expr(value, Use::Read, f);
            }
            SStmtKind::Call(c) => call(c, f),
            SStmtKind::Builtin { args, .. } => {
                for a in args {
                    expr(a, Use::Written, f);
                }
            }
            SStmtKind::Compound(b) => walk_body(&b.stmts, f),
            SStmtKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                expr(cond, Use::Read, f);
                one(then_branch, f);
                if let Some(e) = else_branch {
                    one(e, f);
                }
            }
            SStmtKind::Case {
                expr: x,
                arms,
                otherwise,
            } => {
                expr(x, Use::Read, f);
                for a in arms {
                    one(&a.stmt, f);
                }
                if let Some(o) = otherwise {
                    walk_body(o, f);
                }
            }
            SStmtKind::While { cond, body } => {
                expr(cond, Use::Read, f);
                one(body, f);
            }
            SStmtKind::Repeat { body, cond } => {
                walk_body(body, f);
                expr(cond, Use::Read, f);
            }
            SStmtKind::For {
                var,
                from,
                to,
                body,
                ..
            } => {
                expr(var, Use::Written, f);
                expr(from, Use::Read, f);
                expr(to, Use::Read, f);
                one(body, f);
            }
            SStmtKind::With { items, body } => {
                for (_, r) in items {
                    expr(r, Use::Read, f);
                }
                one(body, f);
            }
        }
    }
}

/// How many times `stmts` name variable `v`, read or assigned, not counting
/// its address passed as an argument (which leaves it in its slot).
fn var_mentions(stmts: &[SStmt], v: VarId) -> usize {
    let mut n = 0;
    walk_body(stmts, &mut |e, u| {
        if u != Use::Passed && matches!(e.kind, ExprKind::Var { var, .. } if var == v) {
            n += 1;
        }
    });
    n
}

/// A field of an enclosing `with` statement's record, `x.f` or `x.f.g`:
/// the `with` and the field's offset in its record.
fn with_field(e: &SExpr) -> Option<(u32, u32)> {
    let ExprKind::Field {
        base,
        offset,
        bits: None,
        ..
    } = &e.kind
    else {
        return None;
    };
    match &base.kind {
        ExprKind::WithRecord(w) => Some((w.0, *offset)),
        _ => with_field(base).map(|(w, o)| (w, o + offset)),
    }
}

/// Whether `stmts` change pointer field `e` (`x.f`) of a record as far as
/// they themselves say: that field of any record of its type assigned,
/// passed by address or its address taken, or such a record, or one that
/// holds it, assigned whole.  A callee's changes are not looked for, as the
/// image does not ([`Cx::with_stmt`]).
fn field_touched(p: &Program, stmts: &[SStmt], e: &SExpr) -> bool {
    let ExprKind::Field { base, offset, .. } = &e.kind else {
        return true;
    };
    let size = |t| p.types.size(t);
    let (ty, at) = (base.ty, *offset..*offset + size(e.ty));
    let mut touched = false;
    walk_body(stmts, &mut |x, u| {
        touched |= match &x.kind {
            _ if u == Use::Read => false,
            ExprKind::Field { base, offset, .. } if base.ty == ty => {
                *offset < at.end && at.start < *offset + size(x.ty)
            }
            _ => u == Use::Written && (x.ty == ty || size(x.ty) > size(ty)),
        };
    });
    touched
}

/// The first offset of the `with` temporaries ([`Function::with_temps`]):
/// far below any frame object, never addressed in memory.
pub const WITH_TEMP_BASE: i32 = -0x4000_0000;

/// A structured statement on the way from a routine's statement part to
/// a statement inside it ([`routine_labels`]): the statement (its
/// address), which of its parts (an `if`'s `then`/`else`, a `case`'s arm,
/// `otherwise` last), and its kind.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Part {
    stmt: usize,
    part: usize,
    kind: Entered,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Entered {
    If,
    Case,
    /// `for`, `while`, `repeat`.
    Loop,
    With,
}

/// The labels prefixing statements of a routine's statement part `stmts`,
/// in source order (their numbers in [`StmtKind::Label`]), after checking
/// the routine's `goto` statements (ref "Goto", pp. 4-95..4-97):
///
/// - a `goto` to a label of an enclosing routine (a non-local `goto`,
///   legal by p. 4-97) is not supported yet: its frame unwinding (A6, SP
///   and the saved registers of the routines left) has not been looked
///   for in the image;
/// - a jump into a `for`, `while`, `repeat`, `with` or `case` statement
///   from outside it is refused: p. 4-95 forbids it ("It is illegal to
///   use goto to jump inside a structured statement (for example, a for,
///   while, case, with, or repeat) from outside that statement"), while
///   Appendix D, p. D-4 (ISO 6.8.1) says "Domain Pascal permits jumps
///   between branches of a case statement and from one structured
///   statement into the middle of another" (open question 30 in
///   docs/reference-clarifications.md);
/// - allowed: a jump out of any statement, within one statement
///   sequence, between the arms of one `case` (p. D-4), and into an `if`
///   statement's parts (p. 6-23: illegal only under `-iso`, the default
///   being `-niso`).  A compound statement only groups (ref "Begin",
///   p. 4-31): jumping into one is jumping to its statement.
fn routine_labels(stmts: &[SStmt]) -> Res<Vec<String>> {
    type Path = Vec<Part>;
    fn walk(
        stmts: &[SStmt],
        path: &mut Path,
        defs: &mut Vec<(String, Path)>,
        gotos: &mut Vec<(String, Path, Span)>,
    ) {
        for s in stmts {
            one(s, path, defs, gotos);
        }
    }
    fn one(
        s: &SStmt,
        path: &mut Path,
        defs: &mut Vec<(String, Path)>,
        gotos: &mut Vec<(String, Path, Span)>,
    ) {
        let id = s as *const SStmt as usize;
        let mut inside = |part: usize, kind: Entered, body: &[SStmt], path: &mut Path| {
            path.push(Part {
                stmt: id,
                part,
                kind,
            });
            walk(body, path, defs, gotos);
            path.pop();
        };
        match &s.kind {
            SStmtKind::Labeled { label, stmt } => {
                defs.push((label.clone(), path.clone()));
                one(stmt, path, defs, gotos);
            }
            SStmtKind::Compound(b) => walk(&b.stmts, path, defs, gotos),
            SStmtKind::If {
                then_branch,
                else_branch,
                ..
            } => {
                inside(0, Entered::If, std::slice::from_ref(then_branch), path);
                if let Some(e) = else_branch {
                    inside(1, Entered::If, std::slice::from_ref(e), path);
                }
            }
            SStmtKind::Case {
                arms, otherwise, ..
            } => {
                for (i, a) in arms.iter().enumerate() {
                    inside(i, Entered::Case, std::slice::from_ref(&a.stmt), path);
                }
                if let Some(o) = otherwise {
                    inside(arms.len(), Entered::Case, o, path);
                }
            }
            SStmtKind::While { body, .. } | SStmtKind::For { body, .. } => {
                inside(0, Entered::Loop, std::slice::from_ref(body), path)
            }
            SStmtKind::Repeat { body, .. } => inside(0, Entered::Loop, body, path),
            SStmtKind::With { body, .. } => {
                inside(0, Entered::With, std::slice::from_ref(body), path)
            }
            SStmtKind::Goto(name) => gotos.push((name.clone(), path.clone(), s.span)),
            _ => {}
        }
    }
    let (mut defs, mut gotos) = (Vec::new(), Vec::new());
    walk(stmts, &mut Vec::new(), &mut defs, &mut gotos);
    for (name, from, span) in &gotos {
        // A label of an enclosing routine: a non-local `goto`
        // ([`Cx::nonlocal_goto`]).
        let Some((_, to)) = defs.iter().find(|(n, _)| n == name) else {
            let _ = span;
            continue;
        };
        let common = to.iter().zip(from).take_while(|(a, b)| a == b).count();
        let mut entered = &to[common..];
        if let (Some(t), Some(f)) = (entered.first(), from.get(common)) {
            // Another part of a statement the `goto` is in: between the
            // arms of a `case` (p. D-4) or the parts of an `if` (p. 6-23).
            if t.stmt == f.stmt {
                entered = &entered[1..];
            }
        }
        // TODO(ref-question): open question 30 (p. 4-95 against p. D-4).
        // Best effort pending the owner's ruling (bead domain-pascal-sq4a;
        // docs/reference-clarifications.md, question 30): a plain jump to
        // the label, as the original compiler evidently accepted (MST_$TOUCH
        // 0xE0DD68 `bcc.w 0xE0DF12`, a `goto` into a `with`; MST_$INVALIDATE
        // 0xE442B8 likewise).  The statement entered is not set up: a loop's
        // counter and a `with`'s base are whatever they hold, so code at the
        // label that reads them, or reaches the loop's end, is undefined, as
        // the reference leaves it.
        if entered.iter().any(|p| p.kind != Entered::If) {
            // Refused where that undefined state is reached: the code at
            // the label can run on to a `for` loop's end (its `dbf` or
            // step on a count never loaded) or read an entered `with`'s
            // record (its base never evaluated).  The kernel's jumps
            // (MST_$TOUCH, MST_$FORK: leave by `goto` or `return`;
            // MST_$INVALIDATE: into a `with` only, leaving by `exit`) do
            // neither.  A `while` or `repeat` reached at its end tests its
            // condition, which needs no set up; a `case` arm none.
            for p in entered {
                if let Some(why) = entry_unset(stmts, p, name) {
                    return Err(unsupported(*span, why));
                }
            }
            best_effort(
                *span,
                "a `goto` into a `for`, `while`, `repeat`, `with` or `case` statement from \
                 outside it (illegal by ref p. 4-95, permitted by Appendix D p. D-4: open \
                 question 30) is",
            )?;
        }
    }
    Ok(defs.into_iter().map(|(n, _)| n).collect())
}

/// Whether a `goto` to `label` entering statement part `p` from outside
/// ([`routine_labels`]) reaches state the entered statement sets up: for
/// a `for`, the code from the label may run on to the loop's end (the
/// count and index never loaded); for a `with`, it may read one of the
/// statement's records (the base never evaluated).  The reason, or `None`.
/// A `goto` to a label inside the statement is followed (the code from
/// that label is taken too); conservative otherwise: a statement other
/// than `goto`, `return` or `exit` may complete; a loop inside holding
/// the label is taken from the label, then whole (and on after it) when
/// that code may reach its end or leave it by `exit` (MST_$FORK's `fail`
/// in a `with` in a `for` in a `for`, left by `return`).
fn entry_unset(stmts: &[SStmt], p: &Part, label: &str) -> Option<&'static str> {
    fn find(stmts: &[SStmt], id: usize) -> Option<&SStmt> {
        stmts.iter().find_map(|s| find_one(s, id))
    }
    fn find_one(s: &SStmt, id: usize) -> Option<&SStmt> {
        if s as *const SStmt as usize == id {
            return Some(s);
        }
        match &s.kind {
            SStmtKind::Labeled { stmt, .. }
            | SStmtKind::While { body: stmt, .. }
            | SStmtKind::For { body: stmt, .. }
            | SStmtKind::With { body: stmt, .. } => find_one(stmt, id),
            SStmtKind::Compound(b) => find(&b.stmts, id),
            SStmtKind::Repeat { body, .. } => find(body, id),
            SStmtKind::If {
                then_branch,
                else_branch,
                ..
            } => find_one(then_branch, id)
                .or_else(|| else_branch.as_ref().and_then(|e| find_one(e, id))),
            SStmtKind::Case {
                arms, otherwise, ..
            } => arms
                .iter()
                .find_map(|a| find_one(&a.stmt, id))
                .or_else(|| otherwise.as_ref().and_then(|o| find(o, id))),
            _ => None,
        }
    }
    let s = find(stmts, p.stmt)?;
    let (SStmtKind::For { body, .. } | SStmtKind::With { body, .. }) = &s.kind else {
        return None;
    };
    let mut inner = Vec::new();
    labels_in(std::slice::from_ref(s), &mut inner);
    let mut tail = Tail {
        label: label.to_string(),
        seen: Vec::new(),
        loops: 0,
        next: false,
    };
    // The labels reached so far, and whether the code from one runs on
    // to the end of the statement's body.
    let (mut todo, mut done, mut end) = (vec![label.to_string()], Vec::new(), false);
    while let Some(l) = todo.pop() {
        if done.contains(&l) {
            continue;
        }
        tail.label = l.clone();
        done.push(l);
        end |= tail.enter(body) == Some(true);
        let mut gotos = Vec::new();
        for t in &tail.seen {
            gotos_in(t, &mut gotos);
        }
        todo.extend(
            gotos
                .into_iter()
                .filter(|g| inner.contains(g) && !done.contains(g)),
        );
    }
    match &s.kind {
        SStmtKind::For { .. } => (end || tail.next).then_some(
            "a `goto` into a `for` statement whose code at the label can reach the loop's end \
             (its count and index never set up; open question 30) is",
        ),
        SStmtKind::With { items, .. } => {
            let reads = tail.seen.iter().any(|t| {
                stmt_any(t, &|e| {
                    matches!(&e.kind, ExprKind::WithRecord(w) if items.iter().any(|(i, _)| i == w))
                })
            });
            reads.then_some(
                "a `goto` into a `with` statement whose code at the label reads its record (the \
                 record never evaluated; open question 30) is",
            )
        }
        _ => None,
    }
}

/// The labels `goto` statements in `s` name, at any depth.
fn gotos_in(s: &SStmt, out: &mut Vec<String>) {
    match &s.kind {
        SStmtKind::Goto(l) => out.push(l.clone()),
        SStmtKind::Labeled { stmt, .. }
        | SStmtKind::While { body: stmt, .. }
        | SStmtKind::For { body: stmt, .. }
        | SStmtKind::With { body: stmt, .. } => gotos_in(stmt, out),
        SStmtKind::Compound(b) => b.stmts.iter().for_each(|t| gotos_in(t, out)),
        SStmtKind::Repeat { body, .. } => body.iter().for_each(|t| gotos_in(t, out)),
        SStmtKind::If {
            then_branch,
            else_branch,
            ..
        } => {
            gotos_in(then_branch, out);
            if let Some(e) = else_branch {
                gotos_in(e, out);
            }
        }
        SStmtKind::Case {
            arms, otherwise, ..
        } => {
            arms.iter().for_each(|a| gotos_in(&a.stmt, out));
            if let Some(o) = otherwise {
                o.iter().for_each(|t| gotos_in(t, out));
            }
        }
        _ => {}
    }
}

/// The labels defined in `stmts`, at any depth.
fn labels_in(stmts: &[SStmt], out: &mut Vec<String>) {
    for s in stmts {
        match &s.kind {
            SStmtKind::Labeled { label, stmt } => {
                out.push(label.clone());
                labels_in(std::slice::from_ref(stmt), out);
            }
            SStmtKind::While { body, .. }
            | SStmtKind::For { body, .. }
            | SStmtKind::With { body, .. } => labels_in(std::slice::from_ref(body), out),
            SStmtKind::Compound(b) => labels_in(&b.stmts, out),
            SStmtKind::Repeat { body, .. } => labels_in(body, out),
            SStmtKind::If {
                then_branch,
                else_branch,
                ..
            } => {
                labels_in(std::slice::from_ref(then_branch), out);
                if let Some(e) = else_branch {
                    labels_in(std::slice::from_ref(e), out);
                }
            }
            SStmtKind::Case {
                arms, otherwise, ..
            } => {
                for a in arms {
                    labels_in(std::slice::from_ref(&a.stmt), out);
                }
                if let Some(o) = otherwise {
                    labels_in(o, out);
                }
            }
            _ => {}
        }
    }
}

/// The code a jump to `label` runs inside a statement ([`entry_unset`]):
/// [`Tail::enter`] collects the whole statements it may run in `seen`; a
/// `goto` ends the code there (the code from a label inside the entered
/// statement is taken separately, [`entry_unset`]).
struct Tail<'s> {
    label: String,
    seen: Vec<&'s SStmt>,
    /// The loops inside the entered statement that hold the label and
    /// enclose the code taken: an `exit` there leaves only such a loop.
    loops: usize,
    /// A `next` outside such loops was taken: it goes to the entered
    /// loop's end (its step and `dbf`).
    next: bool,
}

impl<'s> Tail<'s> {
    /// From the label, inside `s`: `None` when `s` does not contain it,
    /// otherwise whether control may complete `s`.
    fn enter(&mut self, s: &'s SStmt) -> Option<bool> {
        match &s.kind {
            SStmtKind::Labeled { label, stmt } if *label == self.label => {
                self.take(stmt);
                Some(self.completes(stmt))
            }
            SStmtKind::Labeled { stmt, .. } => self.enter(stmt),
            SStmtKind::Compound(b) => self.seq(&b.stmts),
            SStmtKind::If {
                then_branch,
                else_branch,
                ..
            } => self
                .enter(then_branch)
                .or_else(|| else_branch.as_ref().and_then(|e| self.enter(e))),
            SStmtKind::Case {
                arms, otherwise, ..
            } => arms
                .iter()
                .find_map(|a| self.enter(&a.stmt))
                .or_else(|| otherwise.as_ref().and_then(|o| self.seq(o))),
            SStmtKind::With { body, .. } => self.enter(body),
            // A loop inside holding the label: the code from it, and when
            // that may run on to the loop's end (or leave it by `exit`),
            // the whole loop again and what follows it.
            SStmtKind::While { body, .. } | SStmtKind::For { body, .. } => {
                self.loops += 1;
                let r = self.enter(body);
                self.loops -= 1;
                self.again(s, r?)
            }
            SStmtKind::Repeat { body, .. } => {
                self.loops += 1;
                let r = self.seq(body);
                self.loops -= 1;
                self.again(s, r?)
            }
            _ => None,
        }
    }

    /// Statement `s` may run: into [`Tail::seen`], and a `next` in it
    /// outside its loops noted ([`Tail::next`]) when no loop inside the
    /// entered statement encloses it.
    fn take(&mut self, s: &'s SStmt) {
        fn free_next(s: &SStmt) -> bool {
            match &s.kind {
                SStmtKind::Next => true,
                SStmtKind::Labeled { stmt, .. } | SStmtKind::With { body: stmt, .. } => {
                    free_next(stmt)
                }
                SStmtKind::Compound(b) => b.stmts.iter().any(free_next),
                SStmtKind::If {
                    then_branch,
                    else_branch,
                    ..
                } => free_next(then_branch) || else_branch.as_ref().is_some_and(|e| free_next(e)),
                SStmtKind::Case {
                    arms, otherwise, ..
                } => {
                    arms.iter().any(|a| free_next(&a.stmt))
                        || otherwise.as_ref().is_some_and(|o| o.iter().any(free_next))
                }
                _ => false,
            }
        }
        if self.loops == 0 && free_next(s) {
            self.next = true;
        }
        self.seen.push(s);
    }

    /// [`Tail::enter`] of loop `s` once the code from the label in its
    /// body may complete (`completes`).
    fn again(&mut self, s: &'s SStmt, completes: bool) -> Option<bool> {
        if completes {
            self.seen.push(s);
        }
        Some(completes)
    }

    /// [`Tail::enter`] for a statement sequence: the statement holding the
    /// label, then those after it while each may complete.
    fn seq(&mut self, stmts: &'s [SStmt]) -> Option<bool> {
        let i = stmts.iter().position(|s| {
            let mut l = Vec::new();
            labels_in(std::slice::from_ref(s), &mut l);
            l.iter().any(|n| *n == self.label)
        })?;
        if !self.enter(&stmts[i])? {
            return Some(false);
        }
        for t in &stmts[i + 1..] {
            self.take(t);
            if !self.completes(t) {
                return Some(false);
            }
        }
        Some(true)
    }

    /// Whether control may leave `s` at its end (conservative).
    fn completes(&self, s: &SStmt) -> bool {
        match &s.kind {
            SStmtKind::Goto(_) | SStmtKind::Return => false,
            // Out of a loop inside holding the label: on after that loop.
            SStmtKind::Exit => self.loops > 0,
            SStmtKind::Labeled { stmt, .. } | SStmtKind::With { body: stmt, .. } => {
                self.completes(stmt)
            }
            SStmtKind::Compound(b) => b.stmts.iter().all(|t| self.completes(t)),
            SStmtKind::If {
                then_branch,
                else_branch,
                ..
            } => {
                self.completes(then_branch)
                    || else_branch.as_ref().is_none_or(|e| self.completes(e))
            }
            SStmtKind::Case {
                arms, otherwise, ..
            } => {
                arms.iter().any(|a| self.completes(&a.stmt))
                    || otherwise
                        .as_ref()
                        .is_none_or(|o| o.iter().all(|t| self.completes(t)))
            }
            _ => true,
        }
    }
}

/// Whether `pred` holds of an expression in `s`, at any depth.
fn stmt_any(s: &SStmt, pred: &dyn Fn(&SExpr) -> bool) -> bool {
    fn expr(e: &SExpr, f: &dyn Fn(&SExpr) -> bool) -> bool {
        f(e) || match &e.kind {
            ExprKind::Const
            | ExprKind::Var { .. }
            | ExprKind::Result { .. }
            | ExprKind::WithRecord(_)
            | ExprKind::RoutineAddr(_) => false,
            ExprKind::Field { base, .. } => expr(base, f),
            ExprKind::Index { base, index, .. } => expr(base, f) || expr(index, f),
            ExprKind::Deref(x) | ExprKind::Unary { operand: x, .. } | ExprKind::Transfer(x) => {
                expr(x, f)
            }
            ExprKind::Binary { lhs, rhs, .. } => expr(lhs, f) || expr(rhs, f),
            ExprKind::SetCons(items) => items
                .iter()
                .any(|(a, b)| expr(a, f) || b.as_ref().is_some_and(|b| expr(b, f))),
            ExprKind::Call(c) => call(c, f),
            ExprKind::Builtin { args, .. } => args.iter().any(|a| expr(a, f)),
        }
    }
    fn call(c: &SCall, f: &dyn Fn(&SExpr) -> bool) -> bool {
        c.args.iter().any(|a| expr(&a.expr, f))
            || matches!(&c.callee, SCallee::Pointer(x) if expr(x, f))
    }
    let all = |ss: &[SStmt]| ss.iter().any(|t| stmt_any(t, pred));
    match &s.kind {
        SStmtKind::Empty
        | SStmtKind::Goto(_)
        | SStmtKind::Exit
        | SStmtKind::Next
        | SStmtKind::Return => false,
        SStmtKind::Labeled { stmt, .. } => stmt_any(stmt, pred),
        SStmtKind::Assign { target, value } => expr(target, pred) || expr(value, pred),
        SStmtKind::Call(c) => call(c, pred),
        SStmtKind::Builtin { args, .. } => args.iter().any(|a| expr(a, pred)),
        SStmtKind::Compound(b) => all(&b.stmts),
        SStmtKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            expr(cond, pred)
                || stmt_any(then_branch, pred)
                || else_branch.as_ref().is_some_and(|e| stmt_any(e, pred))
        }
        SStmtKind::Case {
            expr: x,
            arms,
            otherwise,
        } => {
            expr(x, pred)
                || arms.iter().any(|a| stmt_any(&a.stmt, pred))
                || otherwise.as_ref().is_some_and(|o| all(o))
        }
        SStmtKind::While { cond, body } => expr(cond, pred) || stmt_any(body, pred),
        SStmtKind::Repeat { body, cond } => all(body) || expr(cond, pred),
        SStmtKind::For {
            var,
            from,
            to,
            body,
            ..
        } => expr(var, pred) || expr(from, pred) || expr(to, pred) || stmt_any(body, pred),
        SStmtKind::With { items, body } => {
            items.iter().any(|(_, r)| expr(r, pred)) || stmt_any(body, pred)
        }
    }
}

/// The statements of a statement sequence, with `begin ... end` blocks
/// flattened into it (a compound statement only groups, ref "Begin",
/// p. 4-31) and empty statements dropped.
fn flatten<'s>(stmts: &'s [SStmt], out: &mut Vec<&'s SStmt>) {
    for s in stmts {
        match &s.kind {
            SStmtKind::Empty => {}
            SStmtKind::Compound(b) => flatten(&b.stmts, out),
            _ => out.push(s),
        }
    }
}

impl Cx<'_> {
    /// The number of the label `name` of the routine ([`routine_labels`]).
    /// `goto L` to a label of an enclosing routine (a non-local `goto`,
    /// ref "Goto", p. 4-97): a call of the Pascal run time's `pas_$nlg2`
    /// with the label's address and the enclosing routine's frame
    /// (pushed last), which leaves the frames between and continues at
    /// the label, where the enclosing routine reloads its data base
    /// ([`Function::nonlocal_labels`]).  Reported, not checked against
    /// the kernel (SR10.2 /lib: dblib's xpstk get_caller 0x10FA0 `pea
    /// (0x11274,PC); pea (A0); jsr pas_$nlg2`, clib's qspace, pmlib's
    /// loadu_int, ftnlib's fio_$open: ../source evidence/lib).  Best
    /// effort (bead domain-pascal-15kt).  Refused: a label inside a `for`
    /// whose count is not in the frame ([`label_in_loop`]).
    fn nonlocal_goto(&self, name: &str, span: Span) -> Res<Stmt> {
        let p = self.p;
        let mut levels = 0u32;
        let mut cur = self.r.parent;
        while let Some(pid) = cur {
            levels += 1;
            let pr = p.routine(pid);
            if let Some(b) = pr.body.as_ref() {
                let labels = routine_labels(&b.stmts).unwrap_or_default();
                if let Some(k) = labels.iter().position(|n| n == name) {
                    if label_in_loop(&b.stmts, name) {
                        return Err(unsupported(
                            span,
                            "a non-local `goto` to a label inside a `for` loop of the main program is",
                        ));
                    }
                    best_effort(
                        span,
                        "a non-local `goto` (a call of the run time's pas_$nlg2; no kernel site, \
                         ../source evidence/lib) is",
                    )?;
                    NLG_TARGETS.with(|t| t.borrow_mut().push((pr.symbol.clone(), k as u32)));
                    let frame = if levels == 1 {
                        Addr::Enclosing(0)
                    } else {
                        outer(Addr::Frame(0), levels, 0)
                    };
                    let slot = p.pointer_size;
                    return Ok(Stmt {
                        kind: StmtKind::Call(Call {
                            callee: runtime_callee(p, "PAS_$NLG2"),
                            args: vec![
                                Arg::Address {
                                    addr: frame,
                                    slot,
                                    writable: false,
                                    held: crate::HeldArg::default(),
                                },
                                Arg::Address {
                                    addr: Addr::Symbol {
                                        name: nonlocal_label_symbol(&pr.symbol, k as u32),
                                        offset: 0,
                                    },
                                    slot,
                                    writable: false,
                                    held: crate::HeldArg::default(),
                                },
                            ],
                            pad: 0,
                            link: None,
                            abi: None,
                            nosave: false,
                        }),
                        span,
                    });
                }
            }
            cur = pr.parent;
        }
        // A label of the program body: the program's routines are nested
        // in the body for this (ref 2.4; codegen-patterns 6, "A `goto` to
        // the program body"), the body's frame the static link.
        if let Some(main) = p.main.filter(|&m| m != self.id) {
            let body = p.routine(main).body.as_ref();
            let labels = body.map(|b| routine_labels(&b.stmts).unwrap_or_default());
            if let Some(k) = labels.and_then(|l| l.iter().position(|n| n == name)) {
                // From a routine nested in a program routine: the body's
                // frame through the links, the program routine's own in its
                // link slot ([`set_body_links`]; Reported by ../source:
                // /usr/apollo/bin/emt, Apollo's emt.pas line 1436,
                // term_timeout nested in process_terminator, `goto
                // LOCAL_MODE`).
                let mut depth = 0u32;
                let mut cur = self.r.parent;
                while let Some(pid) = cur {
                    depth += 1;
                    cur = p.routine(pid).parent;
                }
                if body.is_some_and(|b| label_in_loop(&b.stmts, name)) {
                    return Err(unsupported(
                        span,
                        "a non-local `goto` to a label inside a `for` loop of the main program is",
                    ));
                }
                best_effort(
                    span,
                    "a non-local `goto` (a call of the run time's pas_$nlg2; no kernel site, \
                     ../source evidence/com/siotf) is",
                )?;
                let main_sym = p.routine(main).symbol.clone();
                NLG_TARGETS.with(|t| t.borrow_mut().push((main_sym.clone(), k as u32)));
                BODY_GOTOS.with(|t| t.borrow_mut().push(self.r.symbol.clone()));
                let slot = p.pointer_size;
                let frame = if depth == 0 {
                    Addr::Enclosing(0)
                } else {
                    outer(Addr::Frame(0), depth + 1, 0)
                };
                return Ok(Stmt {
                    kind: StmtKind::Call(Call {
                        callee: runtime_callee(p, "PAS_$NLG2"),
                        args: vec![
                            Arg::Address {
                                addr: frame,
                                slot,
                                writable: false,
                                held: crate::HeldArg::default(),
                            },
                            Arg::Address {
                                addr: Addr::Symbol {
                                    name: nonlocal_label_symbol(&main_sym, k as u32),
                                    offset: 0,
                                },
                                slot,
                                writable: false,
                                held: crate::HeldArg::default(),
                            },
                        ],
                        pad: 0,
                        link: None,
                        abi: None,
                        nosave: false,
                    }),
                    span,
                });
            }
        }
        Err(unsupported(span, format!("a `goto` to `{name}`, a label no enclosing routine has, is")))
    }

    fn label(&self, name: &str) -> u32 {
        self.labels
            .iter()
            .position(|n| n == name)
            .expect("labels and local gotos are checked by routine_labels") as u32
    }

    /// A statement sequence.
    fn seq(&self, stmts: &[SStmt]) -> Res<Vec<Stmt>> {
        let p = self.p;
        let mut flat = Vec::new();
        flatten(stmts, &mut flat);
        let mut out = Vec::new();
        for (fi, s) in flat.iter().enumerate() {
            // The previous statement's floating point temporaries free
            // ([`real::end_stmt`]).
            real::end_stmt();
            // A char a following `if` compares (the first `if` of the next
            // three statements): in a register already in an 8.7(10)
            // program, `ord` of it a word operation (rldev 0x82BA `first :=
            // ord(arg[1]) - ord('0'); last := first; if (arg[1] = 'a') or
            // ...`: `clr.w D0; move.b (A5),D0; move.b D0,D2; subi.w #48,D0`,
            // D2 compared after; [`binary`]).  The window is dpc's.
            let mut ahead = Vec::new();
            if let Some(SStmtKind::If { cond, .. }) = flat
                .iter()
                .skip(fi + 1)
                .take(3)
                .map(|n| &n.kind)
                .find(|k| matches!(k, SStmtKind::If { .. }))
            {
                sexpr_compared_chars(p, cond, &mut ahead);
            }
            let depth = COMPARED_CHARS.with(|v| {
                let mut v = v.borrow_mut();
                let d = v.len();
                v.extend(ahead);
                d
            });
            let _restore = Restore(depth);
            match &s.kind {
                SStmtKind::Assign { target, value } if matches!(target.kind, ExprKind::Result { routine, uplevel: 0 } if routine == self.id) => {
                    if let Some(q) = real::prec_of(p, target.ty).filter(|&q| q == real::Prec::S || p.double_values) {
                        let home = self.r.result.as_ref().and_then(|res| res.var).and_then(|v| {
                            match p.var(v).storage {
                                dpc_sema::Storage::Frame { offset } => Some(offset),
                                _ => None,
                            }
                        });
                        out.extend(real::result(p, s, value, q, home)?);
                    } else if let Some(q) = real::prec_of(p, target.ty).filter(|_| is_hidden_result(self.r)) {
                        // A double through the hidden result address
                        // (swtu_$ctod 0xC3A4 `lea (-40,A6),A0; movea.l
                        // (8,A6),A1; move.l (A0)+,(A1); move.l
                        // (A0)+,(4,A1)`; bead domain-pascal-ba22).
                        let var = self.r.result.as_ref().and_then(|res| res.var).expect("a result variable");
                        out.extend(real::assign_at(p, s, var_addr(p, var, s.span)?, q, value)?);
                        self.hidden_assigned.set(true);
                    } else if is_hidden_result(self.r) && hidden_call(p, value).is_some() {
                        // `f := g(x)`: through a temporary, as to any
                        // variable (Reported by ../source: /lib/ftnlib
                        // namelist's next_token, which calls itself so;
                        // bead domain-pascal-99xwk).
                        out.extend(self.hidden_call_assignment(s, target, value)?);
                        self.hidden_assigned.set(true);
                    } else if is_hidden_result(self.r) {
                        out.push(hidden_result_assignment(p, self.r, s, value)?);
                        self.hidden_assigned.set(true);
                    } else if is_record_result(self.r) {
                        out.extend(record_result_assignment(p, self.r, s, value)?);
                    } else {
                        out.push(result_assignment(p, s, value, self.result)?);
                    }
                }
                // An enclosing function's result, from a nested routine:
                // a store into its frame slot through the static link
                // (Reported by ../source: db's fp, bad_spec's
                // `get_fp_input := false` as `clr.b (-0x1B0,A2)`); the
                // function keeps its result in that slot and loads it at
                // its exits (`lower_body`).  A plain register result only.
                SStmtKind::Assign { target, value }
                    if matches!(target.kind, ExprKind::Result { uplevel, .. } if uplevel > 0)
                        && {
                            let ExprKind::Result { routine, .. } = target.kind else {
                                unreachable!()
                            };
                            let r = p.routine(routine);
                            !is_hidden_result(r)
                                && !is_record_result(r)
                                && real::prec_of(p, target.ty).is_none()
                                && r.result.as_ref().and_then(|x| x.var).is_some_and(|v| {
                                    matches!(p.var(v).storage, dpc_sema::Storage::Frame { .. })
                                })
                        } =>
                {
                    best_effort(
                        target.span,
                        "assigning an enclosing function's result from a nested routine (its \
                         frame slot through the link, loaded at the function's exits) is",
                    )?;
                    out.push(store(p, s, target, value)?);
                }
                SStmtKind::Assign { target, .. }
                    if matches!(target.kind, ExprKind::Result { .. }) =>
                {
                    return Err(unsupported(
                        target.span,
                        "assignment to an enclosing function's result is",
                    ));
                }
                // A real target (bead domain-pascal-338r): the floating
                // point interpreter ([`real::assign`]).
                // A double function's result assigned to a double: as a
                // record result's, through a temporary (best effort, no
                // caller seen; bead domain-pascal-ba22).
                SStmtKind::Assign { target, value }
                    if real::prec_of(p, target.ty).is_some()
                        && hidden_call(p, value).is_some()
                        && p.types.size(target.ty) == p.types.size(value.ty)
                        && !matches!(target.kind, ExprKind::Result { .. }) =>
                {
                    best_effort(
                        value.span,
                        "a call of a function returning double (its result through a hidden \
                         address, as a record's; no caller seen) is",
                    )?;
                    out.extend(self.hidden_call_assignment(s, target, value)?)
                }
                SStmtKind::Assign { target, value }
                    if real::prec_of(p, target.ty).is_some()
                        && !matches!(target.kind, ExprKind::Result { .. }) =>
                {
                    out.extend(real::assign(p, s, target, value)?)
                }
                SStmtKind::Assign { target, value }
                    if matches!(
                        value.kind,
                        ExprKind::Builtin {
                            builtin: Builtin::Substr,
                            ..
                        }
                    ) =>
                {
                    out.extend(substr_assignment(p, s, target, value)?)
                }
                // `varying := varying` (ref p. 4-205), of one maximum or
                // two: the length word, characters and null
                // ([`StmtKind::VaryingCopy`]).  Of one maximum: reported by
                // domain-c, DOMAIN C 6.9's about_to_write_to_line, cc.m68k
                // 0x06843E `lea (416,A5),A0; lea (208,A5),A1; move.w
                // (A0),D0; addq.w #2,D0; lsr.w #2,D0; move.l (A0)+,(A1)+;
                // dbf D0` (its gap 1, bead domain-pascal-4zaa).  A
                // function's result is a hidden call's, below.
                SStmtKind::Assign { target, value }
                    if matches!(p.types.kind(p.types.canon(target.ty)), TypeKind::Varying { .. })
                        && matches!(p.types.kind(p.types.canon(value.ty)), TypeKind::Varying { .. })
                        && value.value.is_none()
                        && hidden_call(p, value).is_none() =>
                {
                    best_effort(
                        s.span,
                        "a variable-length string assigned to another (the length word, characters \
                         and null copied by longwords, as the DOMAIN C compiler's \
                         about_to_write_to_line; no kernel site) is",
                    )?;
                    if volatile_access(p, target).is_some() || volatile_access(p, value).is_some() {
                        return Err(unsupported(
                            s.span,
                            "a volatile or device variable-length string assigned (no site) is",
                        ));
                    }
                    out.push(Stmt {
                        kind: StmtKind::VaryingCopy {
                            dst: addr_of(p, target)?,
                            src: addr_of(p, value)?,
                            dst_bytes: p.types.size(target.ty),
                            src_bytes: p.types.size(value.ty),
                        },
                        span: s.span,
                    });
                }
                // `varying := array of char` (ref p. 4-206).
                SStmtKind::Assign { target, value }
                    if matches!(p.types.kind(p.types.canon(target.ty)), TypeKind::Varying { .. })
                        && value.value.is_none()
                        && value.is_designator()
                        && p.types.char_array_len(value.ty).is_some() =>
                {
                    out.extend(array_to_varying(p, s, target, value)?)
                }
                SStmtKind::Assign { target, value } if hidden_call(p, value).is_some() => {
                    out.extend(self.hidden_call_assignment(s, target, value)?)
                }
                // A string or character constant to a varying string: a
                // short value stored as longwords ([`varying_stores`]),
                // a longer one copied from a cell ([`copy`]).
                SStmtKind::Assign { target, value }
                    if matches!(p.types.kind(target.ty), TypeKind::Varying { .. })
                        && matches!(value.value, Some(ConstValue::Str(_) | ConstValue::Char(_))) =>
                {
                    match varying_stores(p, s, target, value)? {
                        Some(v) => out.extend(v),
                        None => out.push(copy(p, s, target, value)?),
                    }
                }
                SStmtKind::Assign { target, value }
                    if is_block(p, target)
                        || byte_array_copy(p, target, value)
                        || string_to_chars(p, target, value) =>
                {
                    out.push(copy(p, s, target, value)?)
                }
                // The same packed record with and without a `[byte]` size
                // attribute (the 1-byte side is a scalar's size, the
                // 2-byte side a word's): the one byte copied as a block
                // ([`copy`]; bead domain-pascal-7kpw).
                SStmtKind::Assign { target, value }
                    if p.types.canon(target.ty) == p.types.canon(value.ty)
                        && p.types.size(target.ty) != p.types.size(value.ty)
                        && matches!(
                            p.types.kind(p.types.canon(target.ty)),
                            TypeKind::Record(_)
                        ) =>
                {
                    out.push(copy(p, s, target, value)?)
                }
                SStmtKind::Assign { target, value }
                    if is_set(p, target.ty) && p.types.size(target.ty) > 4 =>
                {
                    out.extend(large_set_store(p, s, target, value)?)
                }
                SStmtKind::Assign { target, value } => out.push(store(p, s, target, value)?),
                SStmtKind::Call(c) => {
                    CALL_STATEMENT.set(true);
                    let call = call(p, c, s.span);
                    CALL_STATEMENT.set(false);
                    // The set temporaries among its arguments first.
                    out.extend(FORMED_SETS.take());
                    out.push(Stmt {
                        kind: StmtKind::Call(call?),
                        span: s.span,
                    })
                }
                SStmtKind::For {
                    var,
                    from,
                    dir,
                    to,
                    body,
                    count: Some(c),
                } => out.extend(self.memory_for_loop(s, var, from, *dir, to, body, *c)?),
                SStmtKind::For {
                    var,
                    from,
                    dir,
                    to,
                    body,
                    count: None,
                } => out.push(self.for_loop(s, var, from, *dir, to, body)?),
                SStmtKind::If {
                    cond,
                    then_branch,
                    else_branch,
                } => {
                    if cond.value.is_some() {
                        // The part a constant condition never runs is dead
                        // code, eliminated at `-opt 1` and above (ref
                        // 6.4.24, p. 6-27); constant expressions are
                        // computed at every level (same page).  A removed
                        // part leaves nothing in the image, and the
                        // kernel's optimisation level is not recorded.
                        return Err(unsupported(
                            cond.span,
                            "an `if` with a constant condition (whether the original removes the \
                             part it never runs is not seen, codegen-patterns 7.1) is",
                        ));
                    }
                    if let (None, Some(SStmtKind::Assign { target, value })) =
                        (else_branch, sole_stmt(then_branch).map(|t| &t.kind))
                    {
                        if narrowing_select(p, cond, target, value) {
                            best_effort(
                                s.span,
                                "a select `if a < b then a := b` that narrows `b` into `a` (the \
                                 compare and the store at the wider width in `a`'s register, \
                                 XNS_ERROR_$SEND 0xE17A04 `move.l (A3),D5`; codegen-patterns 8, \
                                 bead domain-pascal-dzad) is",
                            )?;
                        }
                    }
                    // The condition first, as the code tests it before
                    // either part: what lowering numbers by first use
                    // (another unit's variables' cells, codegen-patterns 4)
                    // goes in code order (Reported by ../source: /com/obty,
                    // an `else if` chain's cells numbered innermost first
                    // before this).
                    let c = match or_of_calls(p, cond)? {
                        Some((pre, c)) => {
                            out.extend(pre);
                            c
                        }
                        None => cond_of(p, cond)?,
                    };
                    let mut chars = Vec::new();
                    compared_chars(&c, &mut chars);
                    let depth = COMPARED_CHARS.with(|v| {
                        let mut v = v.borrow_mut();
                        let d = v.len();
                        v.extend(chars);
                        d
                    });
                    let then_ = self.seq(std::slice::from_ref(then_branch));
                    COMPARED_CHARS.with(|v| v.borrow_mut().truncate(depth));
                    let then_ = then_?;
                    if then_.is_empty() {
                        // An empty `then` and no `else` (ref "Statements", p. 4-188: the
                        // empty statement is a statement): the test and
                        // its branch dropped, the condition's operands
                        // evaluated for nothing ([`empty_if_operands`]).
                        // SAU8 PBU2_$ASSOC 0x3C6169E `bfextu
                        // (0x10,A2){5:3},D5`, never tested, D5 the next
                        // loop's index (`moveq #1,D5`, 0x3C616B0): `if
                        // dcte^.unit_info.bus <> io_$bus_vme then ;`, its
                        // Multibus arm configured out (../source
                        // pascal-translation-notes findings 700, 702; the
                        // SAU7 likewise).  An operand in memory leaves no
                        // instruction ([`StmtKind::Discard`] of a load
                        // reads nothing), a packed field its extraction, a
                        // call its call.  With an `else` part, what the
                        // original emitted (a branch on the negated
                        // condition?) is not known.
                        // With an `else` part: the negated condition and the
                        // `else` part as the `then` part (Reported by
                        // ../source: /usr/apollo/bin/emt, Apollo's emt.pas
                        // line 1183 in do_command, `if i = 2 then {nothing}
                        // else ...`; best effort, the form not compared).
                        if let Some(e) = else_branch {
                            best_effort(
                                s.span,
                                "an `if` with an empty `then` part and an `else` part (tested \
                                 negated, the `else` part as its `then` part; not compared) is",
                            )?;
                            let else_ = self.seq(std::slice::from_ref(e))?;
                            out.push(Stmt {
                                kind: StmtKind::If {
                                    cond: Cond::Not(Box::new(c)),
                                    then_: else_,
                                    else_: Vec::new(),
                                },
                                span: s.span,
                            });
                            continue;
                        }
                        let ops = empty_if_operands(&c);
                        let Some(ops) = ops else {
                            return Err(unsupported(
                                s.span,
                                "an `if` with an empty `then` part is",
                            ));
                        };
                        out.extend(ops.into_iter().map(|e| Stmt {
                            kind: StmtKind::Discard(e),
                            span: s.span,
                        }));
                        continue;
                    }
                    let else_ = match else_branch {
                        Some(e) => self.seq(std::slice::from_ref(e))?,
                        None => Vec::new(),
                    };
                    out.push(Stmt {
                        kind: StmtKind::If {
                            cond: c,
                            then_,
                            else_,
                        },
                        span: s.span,
                    });
                }
                SStmtKind::Repeat { body, cond } => {
                    // `until false` (any condition whose value is the
                    // constant `false`: constant expressions are computed
                    // at every optimisation level, ref 6.4.24, p. 6-27): a
                    // loop with no test, a `bra` back to its head
                    // (codegen-patterns 7.2, MEM_LITES 0xE0C410).
                    // `until true` runs the body once; whether the
                    // original kept a loop head for it is not seen.
                    // The body first, as the code runs it before the
                    // test (first-use numbering in code order, above).
                    let body = self.seq(body)?;
                    if body.is_empty() {
                        best_effort(s.span, "an empty `repeat` loop is")?;
                    }
                    let until =
                        match cond.value {
                            Some(ConstValue::Bool(false)) => None,
                            Some(_) => return Err(unsupported(
                                cond.span,
                                "`repeat ... until` with a constant `true` condition (the body \
                                 run once; whether the original keeps a loop is not seen, \
                                 codegen-patterns 7.2) is",
                            )),
                            None => Some(cond_of(p, cond)?),
                        };
                    out.push(Stmt {
                        kind: StmtKind::Repeat {
                            body,
                            until,
                        },
                        span: s.span,
                    })
                }
                SStmtKind::Return => out.push(Stmt {
                    kind: StmtKind::Return,
                    span: s.span,
                }),
                SStmtKind::Case {
                    expr,
                    arms,
                    otherwise,
                } => out.push(self.case(s, expr, arms, otherwise.as_deref())?),
                // codegen-patterns 7.4: test at the bottom, entered by a
                // `bra` to the test.
                SStmtKind::While { cond, body } => {
                    if matches!(cond.value, Some(ConstValue::Bool(true))) {
                        // `while true do`: as `repeat ... until false`, a
                        // loop with no test (best effort: the two cannot
                        // be told apart in the image, codegen-patterns 7.2;
                        // Reported by ../source: /com/ios_test's source
                        // rewritten to `repeat ... until false` for it).
                        best_effort(
                            cond.span,
                            "`while true` (compiled as `repeat ... until false`, a loop with no \
                             test; whether the original kept the opening `bra` is not seen, \
                             codegen-patterns 7.2) is",
                        )?;
                        let body = self.seq(std::slice::from_ref(body))?;
                        out.push(Stmt {
                            kind: StmtKind::Repeat { body, until: None },
                            span: s.span,
                        });
                        continue;
                    }
                    if cond.value.is_some() {
                        // `while true do`: the image's loops with no test
                        // do not tell it from `repeat ... until false`
                        // (codegen-patterns 7.2: whether the opening `bra`
                        // to the test stays is not seen); `while false
                        // do`: the body is dead code, eliminated at `-opt
                        // 1` and above (ref 6.4.24, p. 6-27), which leaves
                        // no trace in the image.
                        return Err(unsupported(
                            cond.span,
                            "a `while` loop with a constant condition (`while true` cannot be told \
                             from `repeat ... until false` in the image, `while false` leaves \
                             nothing to see; codegen-patterns 7.2) is",
                        ));
                    }
                    let body = self.seq(std::slice::from_ref(body))?;
                    if body.is_empty() {
                        // An empty body: the test at the loop's top and a
                        // branch back to it, no opening `bra`, as `repeat
                        // until not c` (COLOR5_$IOINIT, SAU8 0x3C38D00
                        // `movea.l (28,A2),A0; move.w (A0),D1; btst #8,D1;
                        // bne.s 0x3C38D00`; Reported by ../source:
                        // /lib/gprlib otter_support rows 137, 509,
                        // gdm_dn3000_8 row 81; gprlib gap 38, bead
                        // domain-pascal-bte5).
                        out.push(Stmt {
                            kind: StmtKind::Repeat {
                                body,
                                until: Some(Cond::Not(Box::new(cond_of(p, cond)?))),
                            },
                            span: s.span,
                        });
                        continue;
                    }
                    out.push(Stmt {
                        kind: StmtKind::While {
                            cond: cond_of(p, cond)?,
                            body,
                        },
                        span: s.span,
                    });
                }
                // Ref pp. 4-77, 4-123; `dpc-sema` rejects them outside a
                // loop.
                SStmtKind::Exit => out.push(Stmt {
                    kind: StmtKind::Exit,
                    span: s.span,
                }),
                SStmtKind::Next => out.push(Stmt {
                    kind: StmtKind::Next,
                    span: s.span,
                }),
                // Appendix E, pp. E-3, E-4.
                SStmtKind::Builtin {
                    builtin: b @ (Builtin::Disable | Builtin::Enable),
                    ..
                } => out.push(Stmt {
                    kind: if *b == Builtin::Disable {
                        StmtKind::Disable
                    } else {
                        StmtKind::Enable
                    },
                    span: s.span,
                }),
                SStmtKind::Builtin {
                    builtin: Builtin::Discard,
                    args,
                } => out.push(self.discard(s, &args[0])?),
                // "Write, Writeln", p. 4-215 ([`write::write`]).
                SStmtKind::Builtin {
                    builtin: b @ (Builtin::Write | Builtin::Writeln),
                    args,
                } => out.extend(write::write(p, s, *b == Builtin::Writeln, args)?),
                // "Open", "Rewrite", "Close" ([`write::file_op`]).
                SStmtKind::Builtin {
                    builtin:
                        b @ (Builtin::Open
                        | Builtin::Rewrite
                        | Builtin::Close
                        | Builtin::Reset
                        | Builtin::Put
                        | Builtin::Get),
                    args,
                } => out.extend(write::file_op(p, s, *b, args)?),
                // "Read, Readln", p. 4-155 ([`write::read`]).
                SStmtKind::Builtin {
                    builtin: b @ (Builtin::Read | Builtin::Readln),
                    args,
                } => out.extend(write::read(p, s, *b == Builtin::Readln, args)?),
                // "New", p. 4-117; "Dispose", p. 4-64 (it "sets p to nil"):
                // a call of the Pascal run time's `pas_$new(out p:
                // univ_ptr; size: linteger); options(val_param)` or
                // `pas_$dispose(in out p: univ_ptr; size: linteger)`, the
                // size of `p^` (the headings: ../source
                // lib/ftnlib/new_dispose.pas, the SR10.2 ftnlib's).  No
                // kernel site; `pea size; pea var; jsr pas_$new` (or
                // pas_$dispose) as the libraries have it (Reported by
                // ../source: /lib/gprlib 0x71454, 0x718C2, 0x3501A, 0x35296,
                // 0x35390; the DOMAIN C compiler's mu_$enter_name calls
                // PAS_$NEW with 0x100E, cc.m68k 0x058FDC; bead
                // domain-pascal-338r, domain-c's gap 3).
                // `ptoc(s)`, `ctop(s)` ("Ptoc", p. 4-149; "Ctop", p.
                // 4-61): the run time's `pas_$ptoc(in out s)` and
                // `pas_$ctop(in out s)` (../source lib/ftnlib/strings.pas).
                // Reported by domain-c: DOMAIN C 6.9's addarg, cc.m68k
                // 0x05A5CE `pea (-1040,A6); jsr pas_$ptoc; addq.w #4,SP`,
                // preprocess 0x05A99A the same, 0x05ACBA pas_$ctop (its
                // gap 16, bead domain-pascal-0c29).
                SStmtKind::Builtin {
                    builtin: b @ (Builtin::Ptoc | Builtin::Ctop),
                    args,
                } => {
                    let symbol = if *b == Builtin::Ptoc { "PAS_$PTOC" } else { "PAS_$CTOP" };
                    best_effort(
                        s.span,
                        "`ptoc` or `ctop` (a call of the run time's PAS_$PTOC or PAS_$CTOP; the \
                         DOMAIN C compiler's 0x05A5CE, no kernel site) is",
                    )?;
                    if volatile_access(p, &args[0]).is_some() {
                        return Err(unsupported(
                            s.span,
                            "`ptoc` or `ctop` of a volatile or device variable-length string (no \
                             site) is",
                        ));
                    }
                    out.push(Stmt {
                        kind: StmtKind::Call(Call {
                            callee: runtime_callee(p, symbol),
                            args: vec![Arg::Address {
                                addr: addr_of(p, &args[0])?,
                                slot: 4,
                                writable: true,
                                held: crate::HeldArg::default(),
                            }],
                            pad: 0,
                            link: None,
                            abi: None,
                            nosave: false,
                        }),
                        span: s.span,
                    });
                }
                // `append(dst, s1, ..., sN)` ("Append", p. 4-21): the run
                // time's `pas_$append(nargs, maxlen, in out dst, in s1, ...,
                // s9)`, nargs N + 2 and maxlen dst's maximum length as
                // words (the heading: ../source lib/ftnlib/strings.pas;
                // Reported by ../source: SR10.2 /lib/swtlib
                // login_$full_login 0x214FC `pea (lit,PC); pea (-2056,A6);
                // move.l #$00030800,-(SP); jsr pas_$append`; bead
                // domain-pascal-gttw).
                SStmtKind::Builtin {
                    builtin: Builtin::Append,
                    args,
                } => {
                    best_effort(
                        s.span,
                        "`append` (a call of the run time's PAS_$APPEND; login_$full_login \
                         0x214FC) is",
                    )?;
                    let TypeKind::Varying { max, .. } = *p.types.kind(p.types.canon(args[0].ty)) else {
                        unreachable!("append to a varying string (dpc-sema)")
                    };
                    if volatile_access(p, &args[0]).is_some() {
                        return Err(unsupported(
                            s.span,
                            "`append` to a volatile or device variable-length string (no site) is",
                        ));
                    }
                    let word = |v: i64| Arg::Value {
                        value: Expr::Const {
                            value: v,
                            ty: Scalar::unsigned(Width::Word),
                        },
                        slot: 2,
                    };
                    let mut cargs = vec![
                        word(args.len() as i64 + 1),
                        word(max as i64),
                        Arg::Address {
                            addr: addr_of(p, &args[0])?,
                            slot: 4,
                            writable: true,
                            held: crate::HeldArg::default(),
                        },
                    ];
                    for a in &args[1..] {
                        cargs.push(varying_source(p, a, args[0].ty)?);
                    }
                    out.push(Stmt {
                        kind: StmtKind::Call(Call {
                            callee: runtime_callee(p, "PAS_$APPEND"),
                            args: cargs,
                            pad: 0,
                            link: None,
                            abi: None,
                            nosave: false,
                        }),
                        span: s.span,
                    });
                }
                SStmtKind::Builtin {
                    builtin: b @ (Builtin::New | Builtin::Dispose),
                    args,
                } => {
                    let p = self.p;
                    let TypeKind::Pointer { target } = p.types.kind(args[0].ty) else {
                        unreachable!("new/dispose of a pointer (dpc-sema)")
                    };
                    // The long form's size, from its tags (`dpc-sema`).
                    let size = match args.get(1).and_then(|a| a.value.as_ref()) {
                        Some(v) => v.ordinal().expect("an integer size (dpc-sema)"),
                        None => p.types.size(*target) as i64,
                    };
                    let sym = if *b == Builtin::New {
                        "PAS_$NEW"
                    } else {
                        "PAS_$DISPOSE"
                    };
                    out.push(Stmt {
                        kind: StmtKind::Call(Call {
                            callee: runtime_callee(p, sym),
                            args: vec![
                                Arg::Address {
                                    addr: addr_of(p, &args[0])?,
                                    slot: 4,
                                    writable: true,
                                    held: crate::HeldArg::default(),
                                },
                                Arg::Value {
                                    value: Expr::Const {
                                        value: size,
                                        ty: Scalar::signed(Width::Long),
                                    },
                                    slot: 4,
                                },
                            ],
                            pad: 0,
                            link: None,
                            abi: None,
                            nosave: false,
                        }),
                        span: s.span,
                    });
                }
                // `L: s` is the label's point, then `s` (ref "Goto",
                // p. 4-95: control goes "to the statement immediately
                // following lbl").
                SStmtKind::Labeled { label, stmt } => {
                    out.push(Stmt {
                        kind: StmtKind::Label(self.label(label)),
                        span: s.span,
                    });
                    out.extend(self.seq(std::slice::from_ref(stmt))?);
                }
                // Refused jumps were refused by [`routine_labels`].
                SStmtKind::Goto(name) if !self.labels.iter().any(|n| n == name) => {
                    out.push(self.nonlocal_goto(name, s.span)?)
                }
                SStmtKind::Goto(name) => out.push(Stmt {
                    kind: StmtKind::Goto(self.label(name)),
                    span: s.span,
                }),
                SStmtKind::With { items, body } => self.with_stmt(items, body, &mut out)?,
                _ => return Err(unsupported(s.span, "this statement is")),
            }
        }
        Ok(out)
    }

    /// `with r1, ..., rN do body` (ref "With", pp. 4-211..4-214; the
    /// alias form `with r : id`, p. 4-212, C.3.18, binds the same way):
    /// "Domain Pascal evaluates the expression v1 only once, and this
    /// evaluated expression is implied within the body" (p. 4-212); "changing
    /// p does not affect access to the record identified by the with
    /// statement".  Each record is bound, in order, to the address the
    /// body's references to it stand for (codegen-patterns 5.2, "`with`"):
    ///
    /// - a record whose address has no run-time part (a variable, a field
    ///   or a constant-indexed element of one, a by-address parameter's
    ///   object through its slot): that address, no code;
    /// - a record through a pointer variable of this routine (a local or a
    ///   by-value parameter) that the body never writes and whose address
    ///   is never taken or passed in the routine (nor reached by a nested
    ///   routine): the references go through the variable as written,
    ///   which then holds the same pointer for the whole body;
    /// - any other: the run-time part of the address, the pointer or the
    ///   element's address without its constant displacement, computed
    ///   once into a temporary held in an address register for the body
    ///   ([`Function::with_temps`]), the constant displacements folded into
    ///   each reference (NETLOG_$LOG_IT 0xE71BC6..0xE71BFC: `movea.l
    ///   (116,A5),A0; lea (0,A0,D1.w),A0`, then eleven field stores
    ///   `(-26,A0)` .. `(-2,A0)`, the 1-based array's `-26` in each; the
    ///   array's own offset in its record or variable too, SAU5
    ///   MT_PURGE_UCB 0xE75786 `lea (0x0,A0,D0.w),A3` with the units'
    ///   +0x3C in `(0x44,A3)`).
    /// `d := f(args)` for a function `f` whose result goes through a
    /// hidden address ([`ResultReg::Hidden`]; codegen-patterns 3, "Record
    /// results over 4 bytes"): the call with a frame temporary's address
    /// as its first argument, pushed last, then a record copy from the
    /// temporary into `d`.  Every compiled call of such a function stores
    /// into a temporary, never into the destination itself (17 calls
    /// whose result is assigned: PROC2_$UPGID_TO_UID 0xE41030..0xE41046
    /// `move.w (-0xa,A6),-(SP); pea (-0x14,A6); bsr.w 0xE4232A; addq.w
    /// #6,SP; lea (-0x14,A6),A0; move.l (A0)+,(-0x8,A6); move.l
    /// (A0)+,(-0x4,A6)`; TIME_$SET_ITIMER 0xE58ED2..0xE58EE4 `pea (A3); pea
    /// (-0x10,A6); bsr.w 0xE58C02; addq.w #8,SP; move.l (-0x10,A6),(A3);
    /// move.w (-0xc,A6),(0x4,A3)`, the destination its own argument;
    /// ASKNODE_$INTERNET_INFO 0xE648AC..0xE648C4 into a field through a
    /// parameter's pointer).  The temporary is placed as an expression's
    /// passed by address ([`assign_temps`]).  The pop follows the
    /// procedure-call rule: skipped when only the copy and the epilogue
    /// follow (DIR_$OLD_GET_DEFAULT_ACL 0xE56560, TIME_$SET_ITIMER
    /// 0xE58EEE, TIME_$GET_ITIMER 0xE58F4C).
    ///
    /// A destination whose address needs a call (the order of the two
    /// calls is not seen) is refused.
    fn hidden_call_assignment(&self, s: &SStmt, target: &SExpr, value: &SExpr) -> Res<Vec<Stmt>> {
        let p = self.p;
        let c = hidden_call(p, value).expect("a call of a hidden-result function");
        let bytes = p
            .types
            .size(hidden_result_ty(p, c).expect("a hidden-result call"));
        if p.types.size(target.ty) != bytes {
            return Err(unsupported(
                value.span,
                "assigning a record or array of another size is",
            ));
        }
        if volatile_access(p, target).is_some() || p.types.has_volatile_part(target.ty) {
            // The temporary's copy into the target would be [`copy`]'s,
            // but its selection marks no volatile references here, and no
            // such assignment is seen.
            return Err(unsupported(
                s.span,
                "assigning a function's record result to a record or array with volatile or \
                 device parts (not seen; ref 3.15.1-3.15.3) is",
            ));
        }
        check_even(p, target)?;
        let call = call(p, c, value.span)?;
        let Some(Arg::Address { addr: tmp, .. }) = call.args.first().cloned() else {
            unreachable!("`call` passes a hidden-address result's temporary first")
        };
        let copy = Stmt {
            kind: StmtKind::Copy {
                dst: addr_of(p, target)?,
                src: tmp,
                bytes,
                // An array of char copied as one (db's dst, a 3-byte
                // `string3_t` result).
                chars: byte_copy(p, target.ty) == ByteCopy::Chars,
            },
            span: s.span,
        };
        let mut inner = Vec::new();
        stmt_calls(&copy, &mut inner);
        if !inner.is_empty() {
            return Err(unsupported(
                target.span,
                "a record function result assigned to a designator whose address needs a call \
                 (the order of the calls is not seen) is",
            ));
        }
        Ok(vec![
            Stmt {
                kind: StmtKind::Call(call),
                span: s.span,
            },
            copy,
        ])
    }

    fn with_stmt(
        &self,
        items: &[(dpc_sema::WithId, SExpr)],
        body: &SStmt,
        out: &mut Vec<Stmt>,
    ) -> Res<()> {
        let p = self.p;
        let _scope = WithScope(
            WITHS.with(|ws| ws.borrow().len()),
            WITH_POINTERS.with(|ws| ws.borrow().len()),
            WITH_FIELDS.with(|ws| ws.borrow().len()),
        );
        for (wid, rec) in items {
            let slots = self.with_elem_temps.get();
            // `with g(...) do` over a call's record result through a hidden
            // address (Reported by ../source: db's asm, `with
            // find_add_symbol(...) do`): the call into its frame temporary,
            // the `with` bound to it.  Best effort: the image's call site
            // is read as returning the record's address in A0 (asm
            // 0x10E86), not settled.
            if let Some(c) = hidden_call(p, rec) {
                best_effort(
                    rec.span,
                    "`with` over a call's record result (bound to its result temporary; the \
                     image's form not settled, asm 0x10E86) is",
                )?;
                let call = call(p, c, rec.span)?;
                let Some(Arg::Address { addr: tmp, .. }) = call.args.first().cloned() else {
                    unreachable!("`call` passes a hidden-address result's temporary first")
                };
                out.push(Stmt {
                    kind: StmtKind::Call(call),
                    span: rec.span,
                });
                WITHS.with(|ws| ws.borrow_mut().push((wid.0, rec.clone(), tmp)));
                continue;
            }
            // `with p^` under `--with-pointer-slots`: a 4-byte frame slot
            // too, which the code never addresses (Reported by
            // ../source: SR10.2 /lib/swtlib cl, eight routines whose one
            // frame object is a `with state^`, each `link #-4`, state^ in
            // an address register throughout, cl_$get_flag_info 0x1016C;
            // the kernel has both, HINT_$ADD_NET 0xE49C76 `link #0`; bead
            // domain-pascal-njy0).
            let a = addr_of(p, rec)?;
            // Not for a pointer parameter passed by value whose value has
            // no other use: it has no register of its own, and the `with`'s
            // is loaded from its argument slot (SR10.2 /lib/gprlib
            // gsr_wide_arc linepts 0x37768 `link #-8`, the 4 bytes of an
            // `internal` routine and a boolean, `movea.l (8,A6),A0`;
            // arcpts 0x37806; /lib/streams get_byte_pos 0x1D4A6, its
            // address passed `pea (8,A6)`).  One used elsewhere is held,
            // and the temporary a copy: rm's move_children 0xC066 `movea.l
            // A2,A0`, `link #-8`.  An `in` one has the temporary:
            // /lib/dblib xpstk_$get_pc 0x12166 `link #-4`.  Bead
            // domain-pascal-meqe.
            let by_value = matches!(&a, Addr::Indirect { base, .. }
                if matches!(&**base, Expr::Load { addr: Addr::Frame(o), ty } if *o > 0 && ty.pointer))
                && self.only_use(rec);
            //
            // Rev 8.89 always has it: cc.a88k PDS_$MAKE_POINTER_REC 0x6B9C2
            // `movea.l A0,A1`, the stores through A0, `movea.l A1,A0`;
            // OBJ_$GET_NAME, OBJ_$OPEN_W 0x8ADB2 `move.l A0,(-4,A6)`, then
            // `movea.l A0,A2` (bead domain-pascal-e5akw).
            let own = (p.with_pointer_slots || rev_8_89(p)) && matches!(rec.kind, ExprKind::Deref(_)) && !by_value;
            if own {
                self.with_elem_temps.set(self.with_elem_temps.get() + 1);
            }
            // Under the option the temporary is its own object, as its slot
            // says: the pointer variable, then only copied, is held in a
            // data register (TTY_$K_FLUSH_OUTPUT 0xE1C10A `move.l A0,D0;
            // tst.l (A2); bne; movea.l D0,A2`, `link #-12`: the pointer, a
            // word, the temporary; bead domain-pascal-w5vq).
            // `with x do`, `x` another unit's record: its address in a
            // temporary too, held in an address register, with a frame slot
            // (PEB_$ASSOC 0xE5AD38 `link #-4; movea.l #0xE24C78,A0`, then
            // `(20,A0)` for PEB_$INFO's fields, PEB_$DISSOC 0xE5ADA4,
            // PEB_$TOUCH 0xE70870, PCHIST_$COUNT 0xE1A1A0; the DOMAIN C
            // compiler's perfsummary cc.m68k 0x97A56), where 213 routines
            // of cc.m68k that name the same record without a `with` use
            // absolute operands, one 73 times.  Not a constant element:
            // RING_$SETUP_RX_DMA's `with dma[0]` stays absolute.  Bead
            // domain-pascal-mkub.
            let symbol = matches!(a, Addr::Symbol { .. })
                && matches!(rec.kind, ExprKind::Var { .. });
            if symbol {
                self.with_elem_temps.set(self.with_elem_temps.get() + 1);
            }
            let bound = if !symbol && (self.with_static(&a) || (!own && self.with_stable(rec, body))) {
                a
            } else {
                if volatile_access(p, rec).is_some() {
                    best_effort(
                        rec.span,
                        "a `with` statement over a volatile record reached at run time is",
                    )?;
                }
                // What the pointer's type says of the record's alignment
                // ([`pointing_at`]) holds for its temporary.
                let tmp_ty = match &a {
                    Addr::Indirect { base, .. } if base.ty().pointer => Scalar {
                        points_at: base.ty().points_at,
                        ..ptr_ty()
                    },
                    _ => ptr_ty(),
                };
                let (value, offset) = match a {
                    // A pointer's temporary: no frame slot (HINT_$ADD_NET
                    // 0xE49C76 `link #0`; Uncertain, bead
                    // domain-pascal-njy0).
                    Addr::Indirect { base, offset } => (*base, offset),
                    // An element's: a frame slot ([`with_slots`]).
                    Addr::Index {
                        base,
                        index,
                        scale,
                        offset,
                    } => {
                        self.with_elem_temps.set(self.with_elem_temps.get() + 1);
                        // The array's own place in its variable (a field's
                        // offset, the variable's in its data area or frame)
                        // is a constant displacement too: the base's
                        // register alone, `(0,An,Dx)`, every field's
                        // displacement carrying it (SAU5 MT_PURGE_UCB
                        // 0xE75770..0xE757CA, `with mt_$scb.units[u]` with
                        // `units` at +0x3C: `movea.l #MT_$SCB,A0; mulu.w
                        // (A2),D0; lea (0x0,A0,D0.w),A3; bset.b
                        // #0x2,(0x44,A3)`, `pea (0x3c,A3)`, `tst.l
                        // (0x3c,A3)`; the same at 0xE75870, 0xE75B36,
                        // 0xE75C22, 0xE762BC, 0xE767C4, 0xE769A0; bead
                        // domain-pascal-3m13).  Kept in the base when the
                        // folded displacements would not fit 16 bits, and
                        // for an element at an enclosing `for` loop's
                        // index: the selector matches such a temporary to
                        // the loop's stepped array by its base and moves
                        // the array's offset into the references itself
                        // (`dpc-m68k` `with_rebase`, DBUF_$INVALIDATE
                        // 0xE3AA12).
                        let rec_bytes = i64::from(p.types.size(rec.ty));
                        // An `integer` index is widened ([`addr_of`]).
                        let plain = match &*index {
                            Expr::Convert { value, .. } => value,
                            _ => &index,
                        };
                        // Rev 8.89 steps no pointer through a pointer's
                        // array: folded as outside a loop (Reported by domain-c:
                        // mmt_$allocate_ltss_to_refs, cc.a88k 0x254CCA
                        // `lea (0,A0,D3.l),A2`; bead domain-pascal-kyr9w).
                        let at_for_index = matches!(&**plain,
                            Expr::Load { addr: Addr::Frame(o), .. }
                            if self.for_indices.borrow().contains(o)
                                && !(rev_8_89(p)
                                    && matches!(
                                        base_displacement((*base).clone()).0,
                                        Addr::Indirect { .. }
                                    )));
                        // An array of an overlay section that the selector
                        // reaches through a biased base or refuses at its
                        // offset ([`Selector::symbol_bias`]: 60000 bytes in
                        // for 0x7C00 and beyond of a section of more than
                        // 0x8000 bytes; between, or 0x7C00 and beyond of a
                        // smaller one, refused): the offset kept in the
                        // base, so that the bias and the refusals apply.
                        let (b, d) = base_displacement(*base);
                        let biased = || {
                            let mut x = rec;
                            loop {
                                match &x.kind {
                                    ExprKind::Field { base, .. } | ExprKind::Transfer(base) => {
                                        x = base
                                    }
                                    _ => break,
                                }
                            }
                            let ExprKind::Index { base: arr, .. } = &x.kind else {
                                return true;
                            };
                            match overlay_var(p, &**arr) {
                                Some((_, size)) if size > 0x8000 => d != 0,
                                Some(_) => d >= 0x7C00,
                                None => false,
                            }
                        };
                        let total = i64::from(d) + i64::from(offset);
                        let fits = i16::try_from(total).is_ok()
                            && i16::try_from(total + rec_bytes).is_ok();
                        // An array among the unit's large statics: the
                        // offset kept in the base, which the target
                        // addresses otherwise than the rest of the block
                        // ([`large_static`]).
                        let fold = d != 0
                            && !at_for_index
                            && !(matches!(b, Addr::Symbol { .. }) && biased())
                            && !(matches!(b, Addr::Static(_)) && large_static(p, d));
                        // An element of a pointer's array indexed from far
                        // beyond 16 bits (the SAU9 MMAP through a pointer,
                        // `array[16#10000..16#1FFFF]` of 16-byte entries):
                        // the element's offset is part of the temporary's
                        // value, not of the fields' displacements
                        // (OS_$COLD_START 0x40034B6 `lea (0,A0,D1.l),A1;
                        // movea.l A1,A3; adda.l #-0x100000,A3; bset
                        // #6,(A3)`, the selector's `lea_into` form; bead
                        // domain-pascal-4bjx).  A symbol's array is
                        // biased instead (`dpc-m68k` `with_bias`).
                        let far_pointer =
                            matches!(b, Addr::Indirect { .. }) && i16::try_from(offset).is_err();
                        if fold && !fits && !far_pointer {
                            // Best effort (not byte-identical): no image site
                            // of a `with` element whose folded displacements
                            // pass 16 bits; the offset kept in the base.
                            best_effort(
                                rec.span,
                                "a `with` over an element of an array whose offset in its \
                                 variable, folded into the fields' displacements, would not fit \
                                 16 bits (the offset kept in the `lea`: no site seen, \
                                 codegen-patterns 5.2, \"`with`\") is",
                            )?;
                        }
                        let (base, elem_offset, offset) = if far_pointer {
                            (b.offset_by(d), offset, 0)
                        } else if fold && fits {
                            (b, 0, total as i32)
                        } else {
                            (b.offset_by(d), 0, offset)
                        };
                        (
                            Expr::AddrOf(Addr::Index {
                                base: Box::new(base),
                                index,
                                scale,
                                offset: elem_offset,
                            }),
                            offset,
                        )
                    }
                    a @ Addr::Symbol { .. } => (Expr::AddrOf(a), 0),
                    _ => return Err(unsupported(rec.span, "this `with` record is")),
                };
                let mut temps = self.with_temps.borrow_mut();
                let tmp = WITH_TEMP_BASE - 8 * temps.len() as i32;
                temps.push(tmp);
                if self.with_elem_temps.get() > slots {
                    self.with_slot_of.borrow_mut().push((tmp, slots));
                }
                out.push(Stmt {
                    kind: StmtKind::Store {
                        addr: Addr::Frame(tmp),
                        value,
                    },
                    span: rec.span,
                });
                if own && self.with_stable(rec, body) {
                    if let ExprKind::Deref(ptr) = &rec.kind {
                        if let ExprKind::Var { var, uplevel: 0 } = ptr.kind {
                            WITH_POINTERS
                                .with(|ws| ws.borrow_mut().push((var, Addr::Frame(tmp))));
                        }
                    }
                }
                // A pointer field of an enclosing `with`'s record, named
                // again in the body: the temporary too, past calls (SR10.2
                // /lib/gprlib gpr_trait_line 0x6B8B2 and 0x6B918, `with
                // cur_bitmap^: bm, bm.vdh^ do`, the argument `bm.vdh` `pea
                // (A3)`; gpr_frame_multiline 0x6A644 `attr = nil` `cmpa.w
                // #0,A3`; bead domain-pascal-w3jw).
                if let ExprKind::Deref(ptr) = &rec.kind {
                    if let Some(f) = with_field(ptr) {
                        if own && !field_touched(p, std::slice::from_ref(body), ptr) {
                            WITH_FIELDS
                                .with(|ws| ws.borrow_mut().push((f, Addr::Frame(tmp))));
                        }
                    }
                }
                Addr::Indirect {
                    base: Box::new(Expr::Load {
                        addr: Addr::Frame(tmp),
                        ty: tmp_ty,
                    }),
                    offset,
                }
            };
            WITHS.with(|ws| ws.borrow_mut().push((wid.0, rec.clone(), bound)));
        }
        out.extend(self.seq(std::slice::from_ref(body))?);
        Ok(())
    }

    /// Whether address `a` has no run-time part but a by-address
    /// parameter's slot or an enclosing `with` statement's temporary (`with
    /// p^ : x do with x.sub do`) ([`Self::with_stmt`]).
    fn with_static(&self, a: &Addr) -> bool {
        match a {
            Addr::Frame(_)
            | Addr::Static(_)
            | Addr::OtherStatic { .. }
            | Addr::Symbol { .. }
            | Addr::Enclosing(_) => true,
            Addr::Indirect { base, .. } => {
                matches!(&**base, Expr::Load { addr: Addr::Frame(o), .. }
                if *o <= WITH_TEMP_BASE
                    || self.r.params.iter().any(|prm| prm.passing() == Passing::ByAddress
                        && prm.copy_offset.is_none() && prm.value_offset == *o))
            }
            _ => false,
        }
    }

    /// Whether the record `p^` (or `T(p)^`) is the one place the routine
    /// uses the value of `p` ([`var_mentions`]), a parameter with no mode.
    fn only_use(&self, rec: &SExpr) -> bool {
        let ExprKind::Deref(ptr) = &rec.kind else {
            return false;
        };
        let mut x = &**ptr;
        while let ExprKind::Transfer(y) = &x.kind {
            x = y;
        }
        let ExprKind::Var { var, uplevel: 0 } = x.kind else {
            return false;
        };
        let block = self.r.body.as_ref().expect("routine with a body");
        self.r
            .params
            .iter()
            .any(|p| p.var == var && p.mode == ParamMode::Value)
            && var_mentions(&block.stmts, var) == 1
    }

    /// Whether `rec` is `v^` (or a field of it) for a pointer variable `v`
    /// of this routine's frame that `body` never writes, whose address the
    /// routine never takes or passes, and which no nested routine reaches
    /// ([`Self::with_stmt`]).
    fn with_stable(&self, rec: &SExpr, body: &SStmt) -> bool {
        let mut x = rec;
        while let ExprKind::Field { base, .. } = &x.kind {
            x = base;
        }
        let ExprKind::Deref(ptr) = &x.kind else {
            return false;
        };
        let ExprKind::Var { var, uplevel: 0 } = ptr.kind else {
            return false;
        };
        let Ok(Addr::Frame(o)) = var_addr(self.p, var, ptr.span) else {
            return false;
        };
        let block = self.r.body.as_ref().expect("routine with a body");
        !self
            .uplevel
            .iter()
            .any(|&(u, n)| u < o + 4 && o < u + n as i32)
            && !var_touched(std::slice::from_ref(body), var, true)
            && !var_touched(&block.stmts, var, false)
    }

    /// A `for` loop whose body holds a label that a nested routine's
    /// non-local `goto` reaches (`count`, its frame word from `dpc-sema`):
    /// pas_$nlg2 restores no register, so index and count stay in the
    /// frame, the count set to the passes less one and stepped down to -1,
    /// the `dbf` done in memory, the label landing before the step
    /// (Reported by ../source: db's disk_$print_dvtbl 0x2624E `move.w
    /// #9,(-86,A6); move.w #1,(-84,A6)`, the body, then at 0x26516 the
    /// label, `addq.w #1,(-84,A6); subq.w #1,(-86,A6); cmpi.w
    /// #-1,(-86,A6); bne`).  Constant bounds only (the site's); the
    /// guard of run-time bounds is not seen.
    #[allow(clippy::too_many_arguments)]
    fn memory_for_loop(
        &self,
        s: &SStmt,
        var: &SExpr,
        from: &SExpr,
        dir: ForDir,
        to: &SExpr,
        body: &SStmt,
        count: i32,
    ) -> Res<Vec<Stmt>> {
        let p = self.p;
        let (Some(f), Some(t)) = (
            from.value.as_ref().and_then(|v| v.ordinal()),
            to.value.as_ref().and_then(|v| v.ordinal()),
        ) else {
            return Err(unsupported(
                s.span,
                "a `for` loop over run-time bounds whose body a non-local `goto` reaches (the \
                 guard not seen; db's disk_$print_dvtbl has constants) is",
            ));
        };
        best_effort(
            s.span,
            "a `for` loop whose body a non-local `goto` reaches (index and count in the frame, \
             one site: db's disk_$print_dvtbl) is",
        )?;
        let down = dir == ForDir::Downto;
        let passes = if down { f - t + 1 } else { t - f + 1 };
        if passes <= 0 {
            return Ok(Vec::new());
        }
        let ty = scalar_of(p, var)?;
        let word = Scalar::signed(Width::Word);
        let idx = addr_of(p, var)?;
        let cnt = Addr::Frame(count);
        let set = |addr: Addr, value: Expr| Stmt {
            kind: StmtKind::Store { addr, value },
            span: s.span,
        };
        let step = |addr: &Addr, op: IrBinOp, ty: Scalar| Expr::Binary {
            op,
            lhs: Box::new(Expr::Load {
                addr: addr.clone(),
                ty,
            }),
            rhs: Box::new(Expr::Const { value: 1, ty }),
            ty,
        };
        let mut inner = self.seq(std::slice::from_ref(body))?;
        inner.push(set(idx.clone(), step(&idx, if down { IrBinOp::Sub } else { IrBinOp::Add }, ty)));
        inner.push(set(cnt.clone(), step(&cnt, IrBinOp::Sub, word)));
        Ok(vec![
            set(cnt.clone(), Expr::Const { value: passes - 1, ty: word }),
            set(idx, Expr::Const { value: f, ty }),
            Stmt {
                kind: StmtKind::Repeat {
                    body: inner,
                    until: Some(Cond::Compare {
                        op: Rel::Eq,
                        lhs: Expr::Load { addr: cnt, ty: word },
                        rhs: Expr::Const { value: -1, ty: word },
                    }),
                },
                span: s.span,
            },
        ])
    }

    /// A `for` statement (ref "For", pp. 4-88..4-90): the
    /// [`StmtKind::Fill`] shape when it is one (`fill`), else a
    /// [`StmtKind::For`].
    ///
    /// The index variable must be a byte, word or longword local of this
    /// routine, other than the function result variable: the selector keeps it in
    /// a register for the loop and never stores it (codegen-patterns 7.4:
    /// 307 of 320 `dbf` loops with an index step it in a register; the
    /// other 13, `addq.w #1,(d,A6)` or through a static link, are not
    /// reproduced).  Ref p. 4-89 lets the index be declared in another
    /// scope; such an index, and a local a nested routine reaches, is kept
    /// in memory ([`ForLoop::home`]; 0xE721F8, through the parent's
    /// frame).  Whether the index is read outside its loops, or
    /// assigned or addressed inside them, is checked over the whole body
    /// afterwards ([`check_for_indices`]).
    fn for_loop(
        &self,
        s: &SStmt,
        var: &SExpr,
        from: &SExpr,
        dir: ForDir,
        to: &SExpr,
        body: &SStmt,
    ) -> Res<Stmt> {
        let p = self.p;
        if p.types.attrs(var.ty).is_volatile() {
            // The index is held in a register (codegen-patterns 7.4).
            return Err(unsupported(var.span, "a volatile `for` index variable is"));
        }
        if let Some(st) = fill(p, s, var, from, dir, to, body)? {
            return Ok(st);
        }
        let vty = var.ty;
        let result = self.r.result.as_ref().and_then(|res| res.var);
        // A local of this routine that no nested routine reaches: held in
        // a register.  Any other index (ref p. 4-89 lets it be declared in
        // another scope) is kept in memory, `ForLoop::home` (RINGLOG_$CNTL
        // 0xE72296..0xE722B0 for its own frame's index, which its nested
        // 0xE721CC reaches and loops over through the static link).
        let local = match var.kind {
            ExprKind::Var {
                var: index,
                uplevel: 0,
            } => match p.var(index).storage {
                Storage::Frame { offset }
                    if self.r.frame_vars.contains(&index)
                        && Some(index) != result
                        && !overlaps(&self.uplevel, offset, p.types.size(vty)) =>
                {
                    Some(offset)
                }
                _ => None,
            },
            _ => None,
        };
        let (offset, home) = match local {
            Some(o) => (o, None),
            None => match addr_of(p, var)? {
                Addr::Volatile { .. } => {
                    return Err(unsupported(var.span, "a volatile `for` index variable is"))
                }
                a => (0, Some(a)),
            },
        };
        // A byte (`char`, a `[byte]` subrange) or longword
        // (`integer32`, `linteger`) index: the target's own loop form
        // (bead domain-pascal-1mtr; codegen-patterns 7.4, "Byte and
        // longword indices").
        let Some(width) = width_of_type(&p.types, vty) else {
            return Err(unsupported(
                var.span,
                "a `for` index variable that is not a byte, a word or a longword is",
            ));
        };
        if p.types.is_boolean(vty) {
            // `true` is stored 0xFF, not `false` + 1 (ref 3.5.3, p. 3-11):
            // stepping the index is not an increment.  No site.
            return Err(unsupported(var.span, "a boolean `for` index variable is"));
        }
        let ty = scalar_of_type(&p.types, vty, width);
        // The constant lower bound of a loop counting up, for the
        // selector's fold of `to = x - c` below.
        let up_from = match (&from.value, dir) {
            (Some(c), ForDir::To) => c.ordinal(),
            _ => None,
        };
        let is_to = |e: &SExpr| std::ptr::eq(e, to);
        let bound = |e: &SExpr| -> Res<Expr> {
            match &e.value {
                // Not the original's target: every integer bound at its own
                // value, whatever the index's type, so that a bound
                // outside it is compared as it is (ISO 7185 6.8.3.9;
                // reference-clarifications 47, the owner's answer).
                // The SAU 31 kernel needs it: AST_$ALLOCATE_PAGES' last loop
                // runs `0 to count div 4 - 1` with a count that may be 0.
                Some(c) if p.exact_for_bounds && p.types.is_integer(e.ty) && ty.bytes() < 4 => {
                    const_of(c, Scalar::signed(Width::Long), e.span)
                }
                Some(c) => const_of(c, ty, e.span),
                None if p.exact_for_bounds && p.types.is_integer(e.ty) => {
                    let before = EXACT_BOUND.with(|b| b.replace(true));
                    let v = value_of(p, e);
                    EXACT_BOUND.with(|b| b.set(before));
                    v
                }
                // An index other than a signed word held in a register: an
                // integer bound wider than the index is kept at its own
                // width, the target computing the guard and the count there
                // so that a bound outside the index's type gives an empty
                // range rather than a wrapped one (ref p. 4-90; ISO 7185
                // 6.8.3.9; reference-clarifications 47).
                // In a program, the `to` bound of an unsigned word index
                // counting up from 0: its low word, as an assignment reads
                // it, the count a word `dbf` with no guard (Reported by
                // ../source: SR10.2 /com/lst 0x9124, `for nest := 0 to
                // max_lev` of a `pinteger` index and a `linteger` bound,
                // `move.w (0x56de,A5),D7; clr.w (0x5712,A5); ...; addq.w
                // #1,(0x5712,A5); dbf D7`).  Elsewhere the
                // bound stays wide (below; reference-clarifications 47).
                None if p.is_program
                    && width == Width::Word
                    && !ty.is_signed()
                    && is_to(e)
                    && up_from == Some(0)
                    && p.types.is_integer(e.ty)
                    && p.types.size(e.ty) == 4
                    && e.value.is_none() =>
                {
                    let v = value_of(p, e)?;
                    match narrow(&v, ty) {
                        Some(n) => Ok(n),
                        None if matches!(&v, Expr::Load { addr, .. }
                            if !matches!(addr, Addr::Volatile { .. })) =>
                        {
                            Ok(Expr::Convert {
                                value: Box::new(v),
                                ty,
                                in_place: true,
                            })
                        }
                        None => Ok(Expr::Convert {
                            value: Box::new(v),
                            ty,
                            in_place: false,
                        }),
                    }
                }
                None if (width != Width::Word || home.is_some() || !ty.is_signed())
                    && p.types.is_integer(e.ty)
                    && p.types.size(e.ty) > ty.bytes() =>
                {
                    value_of(p, e)
                }
                // A byte or longword index: the bound converted as an
                // assignment converts it (`assign_convert`, `store_narrow`).
                None if width != Width::Word => {
                    let v = value_of(p, e)?;
                    let k = v.ty().bytes();
                    if let Some(x) = assign_convert(p, e, v.clone(), ty) {
                        Ok(x)
                    } else if let Some(x) = store_narrow(p, e, v, ty) {
                        x.map_err(|m| unsupported(e.span, m))
                    } else {
                        Err(unsupported(
                            e.span,
                            format!(
                                "a `for` bound of {k} bytes for an index of {} bytes is",
                                ty.bytes()
                            ),
                        ))
                    }
                }
                // The bound is converted to the index's type as in an
                // assignment (`store`).
                None => {
                    let v = value_of(p, e)?;
                    if v.ty().width == Width::Word {
                        Ok(v)
                    } else if v.ty().bytes() < 2 && p.types.is_integer(e.ty) {
                        Ok(convert(v, ty))
                    } else if let Some(n) = narrow(&v, ty) {
                        Ok(n)
                    } else if matches!(&v, Expr::Load { addr, .. }
                        if !matches!(addr, Addr::Volatile { .. }))
                        && v.ty().bytes() == 4
                        && p.types.is_integer(e.ty)
                    {
                        // A longword variable read as its low word, in
                        // place, as an assignment reads it ([`store_narrow`];
                        // codegen-patterns 7.4, "A longword bound"): 10 of
                        // 10 sites, `move.w (0x155a,A5),D0; subq.w #1,D0;
                        // bmi` for DIR_$MTTAB's count at 0x1558 (DIR_$
                        // FIND_UID 0xE4E46A and seven more DIR_ routines),
                        // EC2_$REGISTER_EC1 0xE42960 `move.w (0xe9a,A5),D0`,
                        // VTOC_$TRUNCATE 0xE3A12C `move.w (-0x32,A6),...`
                        // (a longword at -0x34).
                        Ok(Expr::Convert {
                            value: Box::new(v),
                            ty,
                            in_place: true,
                        })
                    } else if let Some(n) = narrow_low(&v, ty) {
                        // A sum or difference of longword variables: formed
                        // from their low words (Reported by ../source:
                        // /lib/gprlib fill_bg 0x2135E `move.w (18,A0),D0;
                        // subq.w #1,D0; bmi.s` for `to prop_p^.planes - 1`,
                        // planes an integer32 at 16; gap 97, bead
                        // domain-pascal-pl4b; the kernel's MST_$INIT
                        // 0xE30BF8 `words - 1`, `move.w D2,D0; subq.w
                        // #1,D0`).
                        Ok(n)
                    } else {
                        // Best effort (not byte-identical; bead
                        // domain-pascal-trdz): another longword expression or
                        // function result is kept at its own width, as for
                        // the other index kinds above, the target computing
                        // the guard and the count there (`Selector::
                        // for_wide`, `for_domain`): a bound outside the
                        // index's type gives an empty range rather than a
                        // wrapped one (ref p. 4-90; reference-clarifications
                        // question 47).
                        let why = "a `for` bound of another width than the index, other than a \
                                   longword variable read as its low word (a longword \
                                   expression or function result narrowed: no site seen, \
                                   codegen-patterns 7.4) is";
                        if !p.types.is_integer(e.ty) || v.ty().pointer {
                            return Err(unsupported(e.span, why));
                        }
                        best_effort(e.span, why)?;
                        Ok(v)
                    }
                }
            }
        };
        let from = bound(from)?;
        let to = bound(to)?;
        self.for_indices.borrow_mut().push(offset);
        let body = self.seq(std::slice::from_ref(body));
        self.for_indices.borrow_mut().pop();
        let body = body?;
        if body.is_empty() {
            best_effort(s.span, "a `for` loop with an empty body is")?;
        }
        Ok(Stmt {
            kind: StmtKind::For(ForLoop {
                index: ValueParam { offset, ty },
                home,
                from,
                to,
                down: dir == ForDir::Downto,
                body,
            }),
            span: s.span,
        })
    }

    /// `discard(x)` ("Discard", p. 4-62): "explicitly throws away the
    /// value of its exp".
    ///
    /// - A function call is called like a procedure, its result register
    ///   left unread: a call statement (ref 5.2; the result register,
    ///   codegen-patterns 3).
    /// - `set_sr(x)` (Appendix E, p. E-5) installs `x`; the old status word
    ///   is read into a register that is not used (PROC1_$SET_VT 0xE149F2
    ///   `move.w SR,D1; move.w D3,SR`; PROC1_$TS_END_CALLBACK 0xE14AF8
    ///   `move.w SR,D0; move.w D3,SR`).
    /// - Any other expression: what the original emitted (nothing, or the
    ///   evaluation) is not known.
    fn discard(&self, s: &SStmt, x: &SExpr) -> Res<Stmt> {
        if hidden_call(self.p, x).is_some() {
            // The call with a temporary of its own would do; no site.
            return Err(unsupported(x.span, HIDDEN_CALL_USE));
        }
        let kind = match &x.kind {
            ExprKind::Call(c) if x.value.is_none() => StmtKind::Call(call(self.p, c, x.span)?),
            ExprKind::Builtin {
                builtin: Builtin::SetSr,
                ..
            } => StmtKind::Discard(value_of(self.p, x)?),
            _ => {
                return Err(unsupported(
                    x.span,
                    "`discard` of an expression that is not a function call or `set_sr` is",
                ))
            }
        };
        Ok(Stmt { kind, span: s.span })
    }

    /// `case expr of ... otherwise ... end` (ref "Case", pp. 4-36..4-37).
    ///
    /// The selector is a word or longword value; a `char` (or other
    /// unsigned byte) selector is widened to a word first, `clr.w Dn;
    /// move.b x,Dn` (codegen-patterns 7.3: module-local 0xE1CC6C,
    /// ACL_$SERVER 0xE495C8, REM_FILE_$SERVER 0xE6429A).  A signed byte
    /// (a boolean, a `-128..127` subrange) is not seen as a selector.
    /// Label ranges are rejected by the parser (reference-clarifications
    /// Q7, open).
    fn case(
        &self,
        s: &SStmt,
        expr: &SExpr,
        arms: &[dpc_sema::CaseArm],
        otherwise: Option<&[SStmt]>,
    ) -> Res<Stmt> {
        let p = self.p;
        // A constant selector is dispatched at run time like any other
        // (SMD_$INIT 0xE34D50 `clr.w D0; cmpi.w #4,D0; bcc`, a jump table
        // on the constant 0).
        let mut selector = value_of(p, expr)?;
        let ty = selector.ty();
        match (ty.width, ty.sign) {
            (Width::Byte, Sign::Unsigned) => {
                selector = Expr::Convert {
                    value: Box::new(selector),
                    ty: Scalar::unsigned(Width::Word),
                    in_place: false,
                }
            }
            // A signed byte (a `-128..127` field): widened by its sign to
            // a word, as `case integer(x)` (Reported by ../source: db's
            // disasm, `case w0.disp of 0: ...; -1: ...` on a packed
            // -128..127 field, the source's `integer(...)` giving the
            // image's code).  Best effort.  A boolean selector stays
            // refused.
            (Width::Byte, Sign::Signed) if !p.types.is_boolean(expr.ty) => {
                best_effort(
                    expr.span,
                    "a signed byte (`-128..127`) `case` selector (widened by its sign, as \
                     `case integer(x)`) is",
                )?;
                selector = Expr::Convert {
                    value: Box::new(selector),
                    ty: Scalar::signed(Width::Word),
                    in_place: false,
                }
            }
            // A boolean: compared as the byte it is, true as -1
            // (/lib/awslib translate 0x12236 `cmpi.b #-1,D0; beq.s; tst.b
            // D0; beq.s; bra.s`; bead domain-pascal-bs69m).
            _ => {}
        }
        let boolean = p.types.is_boolean(expr.ty);
        let mut out = Vec::new();
        for arm in arms {
            for &l in &arm.labels {
                if !fits(l, ty) {
                    // ref 9, error 45 (p. 9-11): "(Constant) is outside the
                    // subrange of the CASE".
                    return Err(Diagnostic::error(
                        arm.stmt.span,
                        format!("case label {l} is outside the selector's range"),
                    ));
                }
            }
            out.push(CaseArm {
                labels: match boolean {
                    true => arm.labels.iter().map(|&l| -l).collect(),
                    false => arm.labels.clone(),
                },
                body: self.seq(std::slice::from_ref(&arm.stmt))?,
            });
        }
        let otherwise = match otherwise {
            Some(ss) => {
                let o = self.seq(ss)?;
                if o.is_empty() {
                    // Whether the original dispatched to the end, and how
                    // the last arm ended, is not seen.  Best effort (not
                    // byte-identical): it does nothing, so it is the `case`
                    // without `otherwise`, an unmatched selector on to the
                    // end (ref "Case", pp. 4-36..4-37).
                    best_effort(s.span, "an empty `otherwise` part is")?;
                    None
                } else {
                    Some(o)
                }
            }
            None => None,
        };
        Ok(Stmt {
            kind: StmtKind::Case {
                selector,
                arms: out,
                otherwise,
            },
            span: s.span,
        })
    }
}

/// The condition `e` (a boolean expression) as a [`Cond`]: comparisons,
/// boolean values, `not`, `and then`, `or else`.
///
/// - A comparison takes the type of its operands; a constant operand
///   takes the other operand's type and must fit it (LOG_$READ's worker
///   0xE1779A compares its `0..65535` word with `cmpi.w #0x400`, not at
///   the 32 bits of the subrange's host).  Operands of different widths
///   or signs (implicit widening, codegen-patterns 5) are not supported
///   yet; nor are sets and strings.
/// - `nil` is the pointer 0 (`tst.l (0x14,A5)` at 0xE1778C tests a
///   pointer against nil).
/// - `and`/`or` without `then`/`else` may evaluate both operands in any
///   order (ref pp. 4-18..4-19); what the original did is not catalogued:
///   not supported yet.
fn cond_of(p: &Program, e: &SExpr) -> Res<Cond> {
    if e.value.is_some() {
        return Err(unsupported(e.span, "a constant condition is"));
    }
    match &e.kind {
        ExprKind::Unary {
            op: UnOp::Not,
            operand,
        } => Ok(Cond::Not(Box::new(cond_of(p, operand)?))),
        ExprKind::Binary { op, lhs, rhs } => {
            let rel = match op {
                BinOp::AndThen => {
                    return Ok(Cond::AndThen(
                        Box::new(cond_of(p, lhs)?),
                        Box::new(cond_of(p, rhs)?),
                    ))
                }
                BinOp::OrElse => {
                    return Ok(Cond::OrElse(
                        Box::new(cond_of(p, lhs)?),
                        Box::new(cond_of(p, rhs)?),
                    ))
                }
                // Both operands evaluated and combined (ref "And", p. 4-19:
                // the system "may evaluate both"; "Or", p. 4-135: it "may
                // have to evaluate both"; the image does, codegen-patterns
                // 7.1, "Plain `and` and `or`").
                BinOp::And | BinOp::Or if p.types.is_boolean(e.ty) => {
                    let (a, b) = (Box::new(cond_of(p, lhs)?), Box::new(cond_of(p, rhs)?));
                    return Ok(if *op == BinOp::And {
                        Cond::And(a, b)
                    } else {
                        Cond::Or(a, b)
                    });
                }
                BinOp::In if rev_8_89(p) && few_members(p, lhs, rhs).is_some() => {
                    let order = few_members(p, lhs, rhs).expect("checked");
                    let mut out: Option<Cond> = None;
                    for k in order {
                        let c = SExpr {
                            kind: ExprKind::Const,
                            ty: lhs.ty,
                            value: Some(ConstValue::Int(k)),
                            span: rhs.span,
                        };
                        let c = compare(p, e, Rel::Eq, lhs, &c)?;
                        out = Some(match out {
                            None => c,
                            Some(o) => Cond::OrElse(Box::new(o), Box::new(c)),
                        });
                    }
                    return Ok(out.expect("a member"));
                }
                // `k in a + b` of a set larger than a longword, the set an
                // expression: `(k in a) or (k in b)`; `*` `and`, `-` `and
                // not` (ref "Set Operations", p. 4-176), when evaluating
                // `k` twice changes nothing.  Best effort (not
                // byte-identical; bead domain-pascal-338r, domain-c's
                // gap 8; no kernel site): the original forms the set in a
                // frame temporary, as for `s * c = []` (domain-c's gap 31,
                // reported: cc.m68k 0x10FDF0).
                BinOp::In
                    if p.types.size(rhs.ty) > 4 && rhs.value.is_none() && plain_element(lhs) =>
                {
                    if let ExprKind::Binary {
                        op: sop @ (BinOp::Add | BinOp::Mul | BinOp::Sub),
                        lhs: a,
                        rhs: b,
                    } = &rhs.kind
                    {
                        best_effort(
                            e.span,
                            "`in` on a set expression larger than a longword, as tests of its \
                             operands (no site, codegen-patterns 5.1) is",
                        )?;
                        let member = |s: &SExpr| SExpr {
                            kind: ExprKind::Binary {
                                op: BinOp::In,
                                lhs: lhs.clone(),
                                rhs: Box::new(s.clone()),
                            },
                            ty: e.ty,
                            value: None,
                            span: e.span,
                        };
                        let ca = Box::new(cond_of(p, &member(a))?);
                        let cb = Box::new(cond_of(p, &member(b))?);
                        return Ok(match sop {
                            BinOp::Add => Cond::Or(ca, cb),
                            BinOp::Mul => Cond::And(ca, cb),
                            _ => Cond::And(ca, Box::new(Cond::Not(cb))),
                        });
                    }
                    return Ok(match bool_value(p, e)? {
                        Expr::Test(c) => *c,
                        v => Cond::Test(v),
                    });
                }
                BinOp::Eq => Rel::Eq,
                BinOp::Ne => Rel::Ne,
                BinOp::Lt => Rel::Lt,
                BinOp::Le => Rel::Le,
                BinOp::Gt => Rel::Gt,
                BinOp::Ge => Rel::Ge,
                _ => {
                    return Ok(match bool_value(p, e)? {
                        // A condition the value is made of (a guarded `in`).
                        Expr::Test(c) => *c,
                        v => Cond::Test(v),
                    })
                }
            };
            compare(p, e, rel, lhs, rhs)
        }
        _ => match bool_value(p, e)? {
            // A condition the value is made of (`odd(x)`).
            Expr::Test(c) => Ok(*c),
            v => Ok(Cond::Test(v)),
        },
    }
}

/// The members `elem in set` is compared with, in order, where Rev 8.89
/// makes it a chain of compares: a constant constructor of up to four
/// members, ascending with the last two exchanged (Reported by domain-c:
/// do_coerce, cc.a88k 0x04C1F8 `move.w (2,A0),D0; cmpi.w #80; beq;
/// cmpi.w #82; beq; cmpi.w #81; bne` for `[80..82]`; 63 of 67 chains of
/// four there; bead domain-pascal-7ocwt).  Not an element of 0..31, a five
/// bit field or `x & 15` say, which is tested in a longword constant (0x2275C0), nor a
/// named set constant, a `btst` at any size (the one wide set of four so
/// tested, `[0,24,32,33]`, is tested 19 times: cc.m68k 0x108BD8;
/// inferred).
fn few_members(p: &Program, elem: &SExpr, set: &SExpr) -> Option<Vec<i64>> {
    let (ExprKind::SetCons(_), Some(ConstValue::Set(m))) = (&set.kind, &set.value) else {
        return None;
    };
    let narrow = p.types.ordinal_range(elem.ty).is_some_and(|(lo, hi)| lo >= 0 && hi <= 31)
        || masked(elem).is_some_and(|(_, m)| m <= 31);
    if !(1..=4).contains(&m.len()) || narrow || !plain_element(elem) {
        return None;
    }
    let mut m = m.clone();
    if let [.., a, b] = &mut m[..] {
        std::mem::swap(a, b);
    }
    Some(m)
}

/// Whether evaluating `e` twice is the same as once: a variable, a
/// constant, a `with` record, or fields, elements and dereferences of them,
/// with no call (an element tested against each operand of a set expression,
/// [`cond_of`]).
fn plain_element(e: &SExpr) -> bool {
    match &e.kind {
        ExprKind::Const | ExprKind::Var { .. } | ExprKind::WithRecord(_) => true,
        ExprKind::Field { base, .. } | ExprKind::Deref(base) | ExprKind::Transfer(base) => {
            plain_element(base)
        }
        ExprKind::Index { base, index, .. } => plain_element(base) && plain_element(index),
        ExprKind::Unary { operand, .. } => plain_element(operand),
        ExprKind::Binary { lhs, rhs, .. } => plain_element(lhs) && plain_element(rhs),
        _ => false,
    }
}

/// A boolean value used as a condition.
fn bool_value(p: &Program, e: &SExpr) -> Res<Expr> {
    if !p.types.is_boolean(e.ty) {
        return Err(unsupported(e.span, "this condition is"));
    }
    value_of(p, e)
}

/// `lhs rel rhs` (see [`cond_of`]).
/// `(w & c) = k` (or `<>`) for a word `w` and constants `c` and `k` of
/// 0..16#FFFF, `c` beyond `integer16` so that the AND is a longword's: the
/// AND and the comparison made at the word's width, `c` and `k` as their
/// low 16 bits; the result is the same, only the low 16 bits being able to
/// be set (MAC_OS_$ARP 0xE0C196 `move.w (6,A1),D0; andi.w #-256,D0;
/// cmpi.w #7680,D0` for `(nexthop.host[1] & 16#FF00) = 16#1E00`;
/// ring_$set_hw_mask 0xE767F4 `andi.w #-130,D2; beq`; Reported by
/// ../source: SR10.2 /lib/swtlib swtu_$print 0xE230 `move.w (A3),D0;
/// andi.w #-256,D0; bne`; bead domain-pascal-duw5).  An unsigned word
/// with any mask of 0..16#FFFF the same, but not under Rev 8.89 (bead
/// domain-pascal-0hthz).
/// Orderings keep the longword (no site).
fn word_masked(l: Expr, r: Expr, any_unsigned: bool) -> (Expr, Expr) {
    let low = |v: i64| (0..=0xffff).contains(&v);
    let parts = |x: &Expr| -> Option<(Expr, i64)> {
        let Expr::Binary { op: IrBinOp::And, lhs, rhs, ty } = x else {
            return None;
        };
        if ty.width != Width::Long || ty.pointer {
            return None;
        }
        let (w, c) = match (&**lhs, &**rhs) {
            (w, Expr::Const { value, .. }) | (Expr::Const { value, .. }, w) => (w, *value),
            _ => return None,
        };
        let Expr::Convert { value, .. } = w else {
            return None;
        };
        // Or an unsigned word with any such mask: IO_$BUILD_DCTE_LIST
        // `moveq #7,D1; and.w (2,A1),D1; beq` for `(d^.length & 7) <> 0`,
        // `length` a `0..65535`; FLP_$INT 0xE19FDC; EXCS 0xE3E2CC `moveq
        // #7,D1; clr.l D2; and.w (A3),D1; cmpi.w #7,D1` (bead
        // domain-pascal-0hthz).  Not under Rev 8.89: cc.m68k constcheck
        // 0x110640 `clr.l D0; move.w (10,A2),D0; andi.l #3,D0; bne` for
        // `(k^.size & 3) = 0`.
        let vt = value.ty();
        (vt.width == Width::Word
            && !vt.pointer
            && low(c)
            && (c > 0x7fff || any_unsigned && vt.sign == Sign::Unsigned))
            .then(|| ((**value).clone(), c))
    };
    // Against an `integer` variable the word, sign and all: /lib/gprlib
    // 0x55600 `move.w D2,D1; andi.w #$8000,D1; cmp.w D3,D1; bne` and
    // 0x37F84, `(w & 16#8000) <> first`, equal when both have the bit set
    // (as longwords 16#8000 and -32768 never would be; Reported by
    // ../source; bead domain-pascal-n0oda).
    let signed = Scalar::signed(Width::Word);
    let variable = |x: &Expr| match x {
        Expr::Convert { value, ty, .. }
            if ty.width == Width::Long
                && value.ty() == signed
                && matches!(**value, Expr::Load { .. }) =>
        {
            Some((**value).clone())
        }
        _ => None,
    };
    let masked = |x: &Expr| {
        parts(x).filter(|(w, c)| w.ty() == signed && *c > 0x7fff).map(|(w, c)| Expr::Binary {
            op: IrBinOp::And,
            lhs: Box::new(w),
            rhs: Box::new(Expr::Const { value: c as u16 as i16 as i64, ty: signed }),
            ty: signed,
        })
    };
    if let (Some(m), Some(v)) = (masked(&l), variable(&r)) {
        return (m, v);
    }
    if let (Some(v), Some(m)) = (variable(&l), masked(&r)) {
        return (v, m);
    }
    let k = match &r {
        Expr::Const { value, .. } if low(*value) => *value,
        _ => return (l, r),
    };
    let Some((w, c)) = parts(&l) else {
        return (l, r);
    };
    let ty = w.ty();
    let word = |v: i64| match ty.sign {
        Sign::Signed => v as u16 as i16 as i64,
        Sign::Unsigned => v,
    };
    (
        Expr::Binary {
            op: IrBinOp::And,
            lhs: Box::new(w),
            rhs: Box::new(Expr::Const { value: word(c), ty }),
            ty,
        },
        Expr::Const { value: word(k), ty },
    )
}

/// Whether the unit follows Rev 8.89's forms, the compiler of DOMAIN C 6.9
/// (`--compiler-revision=8.89`).
fn rev_8_89(p: &Program) -> bool {
    p.compiler_revision.as_deref() == Some("8.89")
}

/// Whether an element that may lie outside a set *variable* of more than a
/// longword is checked, `moveq #47,D0; sub.w D1,D0; bcs`: by Rev 8.89 and
/// by 8.7(10) (/etc/rtstat 0x1660) and 8.7(127), 65 sites in /lib/awslib, /lib/pmlib, /com/wbak and five
/// more against 17 unchecked, those read being masked elements and constant
/// sets (/lib/awslib 0xE214 `and.w #127`); not in the kernel (MSG_$FORK
/// 0xE73F2E).  Without it an update writes a byte beside the set (bead
/// domain-pascal-i07xd).
fn checks_large_sets(p: &Program) -> bool {
    matches!(p.compiler_revision.as_deref(), Some("8.89" | "8.7.127" | "8.7.10"))
}

/// Whether the one-byte integer `v` is compared with the constant `other`
/// in place, `cmpi.b #k,M`, rather than widened to a word first (DOMAIN C
/// 6.9, cc.a88k: 2654 compares
/// in place, chars and some data among them, by a linear disassembly; 57
/// `clr.w Dn; move.b M,Dn; cmpi.w #k,Dn`, 24 of them using Dn again,
/// 0x4F430 `cmpi.w #43,D0; beq.s; cmpi.w #45,D0`; e.g. `cmpi.b
/// #19,(7,A2,D0.w)`, reported by domain-c).  The kernel has both
/// forms: widened REM_FILE_$SERVER 0xE63722, AST_$UPDATE 0xE01B0A
/// (/lib/gprlib 0xB4A6); in place the MMAP entry's fields, MMAP_$AVAIL
/// 0xE0CC84 `cmpi.b #69,(-8188,A2)`, and a few more (bead
/// domain-pascal-j1uy).
///
/// A `[byte]` type only: a field of a packed record whose own type is a
/// word's (`0..255`), packed into a byte, is widened to it (cc.a88k, by
/// domain-c's declarations: `class: [byte] ...` at +7 in place 150 of 164
/// times, `opnd_hdr_t.num: 0..255` at +0 widened, IS_BASE_OPERAND 0x27C2B0
/// `clr.w D0; move.b (A1),D0; cmpi.w #2,D0; seq`).  Against 0 the same:
/// 31 of 32 displacements have one form only, `tst.b M` (the two `[byte]`
/// classes, +7 and +18, 12 sites) or `clr.w; move.b; tst.w` (+0, +38).
///
/// The kernel has the rule too, each field one form (a census of SAU2
/// against 0: `tst.b M` 48 sites, the MMAP entry's (-8192) all 11 of its
/// own, MMAP_$UNWIRE 0xE0CD3C; widened 75, SOCK_$CLOSE 0xE15FB8), and
/// compares two such fields as bytes, unsigned (AST_$ALLOCATE_AOTE
/// 0xE01E22 `move.b (16,A1),D0; cmp.b (16,A4),D0; bls.s`).  The default
/// since ../source's declarations tell the two apart (its 61fe6b83a:
/// nearer 17 to 20 routines on each of the eight SAUs, none further).
fn byte_in_place(p: &Program, x: &SExpr, v: &Expr, other: &SExpr) -> bool {
    let byte = |x: &SExpr| match &x.kind {
        ExprKind::Field { base, name, .. } => match p.types.kind(p.types.canon(base.ty)) {
            TypeKind::Record(r) => r.field(name).is_none_or(|f| p.types.size(f.ty) == 1),
            _ => true,
        },
        _ => true,
    };
    if !byte(x) || !matches!(v, Expr::Load { .. }) {
        return false;
    }
    match &other.value {
        Some(c) => c.ordinal().is_some_and(|c| fits(c, v.ty())),
        None => {
            p.types.is_integer(other.ty)
                && byte(other)
                && matches!(value_of(p, other), Ok(w @ Expr::Load { .. }) if w.ty() == v.ty())
        }
    }
}

fn compare(p: &Program, e: &SExpr, rel: Rel, lhs: &SExpr, rhs: &SExpr) -> Res<Cond> {
    if real::prec_of(p, lhs.ty).is_some() || real::prec_of(p, rhs.ty).is_some() {
        return real::compare(p, e, rel, lhs, rhs);
    }
    if is_set(p, lhs.ty) && is_set(p, rhs.ty) {
        return set_compare(p, e, rel, lhs, rhs);
    }
    if [lhs, rhs]
        .iter()
        .any(|x| matches!(p.types.kind(p.types.canon(x.ty)), TypeKind::Varying { .. }))
    {
        return varying_compare(p, e, rel, lhs, rhs);
    }
    if matches!(p.types.kind(lhs.ty), TypeKind::Record(_)) {
        return record_compare(p, e, rel, lhs, rhs);
    }
    if matches!(p.types.kind(lhs.ty), TypeKind::Array { .. })
        || matches!(p.types.kind(rhs.ty), TypeKind::Array { .. })
    {
        return array_compare(p, e, rel, lhs, rhs);
    }
    let comparable = |x: &SExpr| p.types.is_ordinal(x.ty) || p.types.is_pointer(x.ty);
    if !comparable(lhs) || !comparable(rhs) {
        return Err(unsupported(
            e.span,
            "comparing values other than ordinals and pointers is",
        ));
    }
    // `b = true`, `b1 <> b2`: compiled code tests booleans with `tst.b`
    // and the sign (codegen-patterns 7); a compare of a byte with 0xFF
    // occurs twice (0xE1B96C, 0xE53FDE, not shown to be booleans).  Two
    // booleans are compared as bytes: SMD_$SHOW_CURSOR 0xE6E32A..0xE6E32E
    // `move.b (-0x1c,A6),D1; cmp.b (0x38,A4),D1; bne` (`visible =
    // cur_hw^.cursor_visible`), SIO2681_$SET_LINE 0xE1D302..0xE1D30E `sne
    // D1; ...; smi D5; cmp.b D5,D1; seq D1` (two comparisons compared).
    // Best effort (not byte-identical; bead domain-pascal-uaq7): as bytes
    // everywhere, the constant `true` as 0xFF (ref 3.5.3).  A boolean is a
    // signed byte here (0xFF is -1), so an ordering (ref: `false < true`,
    // the order of the type's two values) is made by the reversed signed
    // relation.
    let flip = p.types.is_boolean(lhs.ty) || p.types.is_boolean(rhs.ty);
    if flip {
        best_effort(e.span, "comparing boolean values is")?;
    }
    let rel = if flip {
        match rel {
            Rel::Lt => Rel::Gt,
            Rel::Le => Rel::Ge,
            Rel::Gt => Rel::Lt,
            Rel::Ge => Rel::Le,
            r => r,
        }
    } else {
        rel
    };
    let operand = |x: &SExpr, other: Option<Scalar>| -> Res<Expr> {
        match (&x.value, other) {
            (Some(ConstValue::Nil), _) => Ok(Expr::Const {
                value: 0,
                ty: ptr_ty(),
            }),
            (Some(v), Some(ty)) => {
                // An integer32 constant that a word holds: a product of
                // constants, or a type transfer.  The other operand is
                // widened (ref 4.3.1, p. 4-5; MEM_$PARITY_LOG SAU7
                // 0x3C40C75C, SAU8 0x3C0BCF8; bead domain-pascal-v6xl2).
                let long = p.types.is_integer(x.ty)
                    && p.types.size(x.ty) == 4
                    && v.ordinal().is_some_and(|n| i16::try_from(n).is_ok());
                let ty = if long && ty.width == Width::Word && !ty.pointer {
                    Scalar::signed(Width::Long)
                } else {
                    ty
                };
                let c = const_of(v, ty, x.span)?;
                let Expr::Const { value, .. } = c else {
                    unreachable!()
                };
                if !fits(value, ty) {
                    let what = "comparing with a constant outside the other operand's type is";
                    // A longword against a constant of 32 bits that its
                    // type does not hold: the constant's 32 bits, compared
                    // with the operand's sign, as the image does
                    // (FILE_$SET_REFCNT 0xE5E410 `cmpi.l #-0x1,D0; bne.b`,
                    // a `0..2147483647` against -1; AST_$UPDATE_ASTE's
                    // nested routine at 0xE01518 `cmpi.l #-0x80000000,
                    // (-0x88,A0); bcs.b`, the same type `>= 16#80000000`,
                    // unsigned).
                    // So is every ordered relation of an unsigned longword
                    // and a constant written as such a bit pattern:
                    // /lib/awslib 0xCC62 `cmpi.l #-16,(-24,A6); bcc` for
                    // `t.high < 16#FFFFFFF0` (bead domain-pascal-j4ywi).
                    // One written negative, `x > -1`, is signed (ref 4.3.3,
                    // pp. 4-6..4-7, clarification 32: unsigned only against
                    // a constant in 0..2147483647; p. 9-32: the compiler
                    // knows that an unsigned variable is not negative): the
                    // constant as an `integer32`, both operands then read
                    // signed ([`widen_operands`]), the unsigned values
                    // being the same signed.  Best effort (not
                    // byte-identical): no site.
                    let ordered = !matches!(rel, Rel::Eq | Rel::Ne);
                    // An 8-byte pointer (aarch64) against a negative
                    // constant for `=` or `<>` (`p = univ_ptr(-1)`): its 64
                    // bits, as a longword takes a constant's 32 bits below.
                    if ty.width == Width::Quad && !ordered {
                        return Ok(Expr::Const { value, ty });
                    }
                    if ty.width == Width::Long
                        && ty.sign == Sign::Unsigned
                        && ordered
                        && value < 0
                        && value != -(1i64 << 31)
                    {
                        best_effort(x.span, what)?;
                        if x.ty != p.types.builtins.pattern32 {
                            return Ok(Expr::Const {
                                value,
                                ty: Scalar::signed(Width::Long),
                            });
                        }
                    }
                    if ty.width == Width::Long && (-(1i64 << 31)..(1i64 << 32)).contains(&value) {
                        let bits = value & 0xffff_ffff;
                        let value = match ty.sign {
                            Sign::Unsigned => bits,
                            Sign::Signed => bits as u32 as i32 as i64,
                        };
                        return Ok(Expr::Const { value, ty });
                    }
                    // A word against a constant beyond it: both compared
                    // as longwords (ref 4.3.1, p. 4-5: the smaller operand
                    // is expanded), so the result is the one the values
                    // give.  Best effort (not byte-identical): the
                    // reference's compiler folds such a test to its
                    // constant result and emits no code for it (p. 9-32,
                    // message 250, `x: 0..65535; IF x = -1`); no site.
                    let long = Scalar::signed(Width::Long);
                    if ty.width == Width::Word && !ty.pointer && fits(value, long) {
                        best_effort(x.span, what)?;
                        return Ok(Expr::Const { value, ty: long });
                    }
                    return Err(unsupported(x.span, what));
                }
                Ok(c)
            }
            (Some(_), None) => Err(unsupported(e.span, "comparing two constants is")),
            // A one-byte integer (`[byte] 0..255`, ref 3.15.5) is compared
            // as a word, an `integer` (ref 4.3.1, p. 4-5: integer
            // operands smaller than the operation are expanded), zero- or
            // sign-extended by its own sign: TPAD_$DATA 0xE691D8..0xE691E0
            // `clr.w D0; move.b (10,A1),D0; cmpi.w #0xdf,D0` (an
            // unsigned byte against a constant; `../source`'s Pascal type).
            // **Uncertain:** a byte compared with another byte or a
            // variable is not catalogued; the same widening is applied.
            // Rev 8.89 compares a `[byte]` in memory with a constant in
            // place ([`byte_in_place`]).
            (None, _) => {
                let v = value_of(p, x)?;
                if v.ty().width == Width::Byte && p.types.is_integer(x.ty) {
                    let other = if std::ptr::eq(x, lhs) { rhs } else { lhs };
                    if byte_in_place(p, x, &v, other) {
                        return Ok(v);
                    }
                    Ok(convert(v, Scalar::signed(Width::Word)))
                } else {
                    Ok(v)
                }
            }
        }
    };
    let (l, r) = match (&lhs.value, &rhs.value) {
        (None, Some(_)) => {
            let l = operand(lhs, None)?;
            let r = operand(rhs, Some(l.ty()))?;
            (l, r)
        }
        (Some(_), None) => {
            let r = operand(rhs, None)?;
            let l = operand(lhs, Some(r.ty()))?;
            (l, r)
        }
        _ => (operand(lhs, None)?, operand(rhs, None)?),
    };
    // A longword's remainder by a word fits a word and stays one, compared
    // with a constant (Reported by ../source: /lib/gprlib gdm_debug
    // gdm_$$debug_p_load_lut 0x45C48 `jsr M$OIS$WLW; addq.w #8,SP; move.w
    // D0,D1; cmpi.w #1,D1; beq.s; cmpi.w #2,D1`; gap 174, bead
    // domain-pascal-6urx; of SAU2's 16 M$OIS$WLW results every one is used
    // as a word), and with 0 (bead domain-pascal-4r33: TIME_
    // $ADJUST_TIME_OF_DAY 0xE16950 `jsr M$OIS$WLW; addq.w #8,SP; tst.w D0;
    // beq.s`, DISK_$GROW_QBLK_POOL 0xE3BC8C, 0xE0874A, 0xE0FF96: all 4).
    let (l, r) = match (l, r) {
        (
            l @ Expr::Binary {
                op: IrBinOp::Mod, ..
            },
            Expr::Const { value: c, ty },
        ) if ty == Scalar::signed(Width::Long)
            && l.ty() == ty
            && fits(c, Scalar::signed(Width::Word))
            && word_divisor(&l) =>
        {
            let word = Scalar::signed(Width::Word);
            (convert(l, word), Expr::Const { value: c, ty: word })
        }
        x => x,
    };
    // A word sum, difference, product or negation compared: both operands
    // computed in 32 bits, the word operation's own operands widened first
    // ([`convert`]), so that the comparison sees the value the operation
    // has, not its low word.  Ref "Type Transfer Functions", p. 4-198: for
    // `x + y > 5` on integer16 x, y "the compiler expands operands x and y
    // to 32-bit integers and performs 32-bit addition before making the
    // comparison", and `INTEGER16(x + y) > 5` (a transfer, not matched)
    // is the 16-bit form; ref 4.3.1,
    // p. 4-5.  Owner's ruling 2026-11-03 (reference-clarifications 31):
    // follow the reference.  The image has both forms: widened at
    // TPAD_$DATA 0xE69448..0xE6945A `move.w (0x170,A5),D5; ext.l D5;
    // addi.l #50,D5; move.w (-0x1e,A2),D2; ext.l D2; cmp.l D2,D5`,
    // NETWORK_$SET_SERVICE 0xE0F9D0..0xE0F9D8, SAU6 dtty_$gpu_command
    // 0x7801F6E4..0x7801F6F2 (SAU5 0xE1DFF8; ../source finding 921); at
    // the word's width at SHOW_CURSOR 0xE6E2A2 `add.w (-12,A6),D2; cmp.w
    // (80,A4),D2`, SMD_$INVERT_DISP 0xE70576 and others (bead
    // domain-pascal-9js), which a translation writes with the transfer.
    let overflows = |x: &Expr, s: &SExpr| match x {
        _ if matches!(s.kind, ExprKind::Transfer(_)) => false,
        Expr::Binary {
            op: IrBinOp::Add | IrBinOp::Sub | IrBinOp::Mul,
            ty,
            ..
        }
        | Expr::Unary {
            op: IrUnOp::Neg,
            ty,
            ..
        } => ty.width == Width::Word && !ty.pointer,
        _ => false,
    };
    let word_integer = |x: &Expr| x.ty().width == Width::Word && !x.ty().pointer;
    // A word of a non-negative subrange of `integer` (below).
    let nonneg16 = |x: &SExpr| match p.types.kind(x.ty) {
        TypeKind::Subrange { base, lo, .. } => {
            matches!(p.types.kind(*base), TypeKind::Integer16)
                && *lo >= 0
                && matches!(p.types.size(x.ty), 1 | 2)
        }
        _ => matches!(&x.kind, ExprKind::Builtin { builtin: Builtin::Ord, args }
            if args.len() == 1 && matches!(p.types.kind(p.types.canon(args[0].ty)), TypeKind::Enum { .. })),
    };
    // A variable of such a type is widened as the unsigned word it is, an
    // operand of the word operation too, the longwords compared signed
    // (gap 96, bead domain-pascal-tyuj): /lib/gprlib
    // gpr_$$rm_expose_notify_proc 0x21740 `clr.l D3; move.w D0,D3 ...
    // cmp.l D5,D3; sle`, a `0..31` word and `n_sects - 1`; /lib/dialoglib
    // heap_$get 0xFB5A `clr.l D6; move.w (2,A2),D1; move.w D1,D6; cmp.l
    // D4,D6`, `sz <> words + 1`; /lib/streams pty_$putp 0x292EA, both words.
    let (l, r) = if (overflows(&l, lhs) || overflows(&r, rhs)) && word_integer(&l) && word_integer(&r) {
        let read = |x: &Expr, s: &SExpr| {
            matches!(x, Expr::Load { .. }) && x.ty() == Scalar::signed(Width::Word) && nonneg16(s)
        };
        let zeros = |x: Expr| reinterpret(x, Scalar::integer(Width::Word, Sign::Unsigned));
        let wide = |x: Expr, s: &SExpr| {
            let t = Scalar::integer(Width::Long, x.ty().sign);
            match (x, &s.kind) {
                (x, _) if read(&x, s) => convert(zeros(x), t),
                // Both operands such variables, or one and a constant.
                (
                    Expr::Binary {
                        op: op @ (IrBinOp::Add | IrBinOp::Sub | IrBinOp::Mul),
                        lhs: a,
                        rhs: b,
                        ty,
                    },
                    ExprKind::Binary { lhs: sa, rhs: sb, .. },
                ) if ty == Scalar::signed(Width::Word)
                    && (read(&a, sa) || matches!(*a, Expr::Const { .. }))
                    && (read(&b, sb) || matches!(*b, Expr::Const { .. })) =>
                {
                    let side = |x: Expr| match x {
                        Expr::Load { .. } => convert(zeros(x), t),
                        x => convert(x, t),
                    };
                    Expr::Binary {
                        op,
                        lhs: Box::new(side(*a)),
                        rhs: Box::new(side(*b)),
                        ty: t,
                    }
                }
                (x, _) => convert(x, t),
            }
        };
        let (l, r) = (wide(l, lhs), wide(r, rhs));
        // A sum or product of values that are never negative is one of
        // them, compared unsigned like the word itself (below): cc.m68k
        // print_char 0x7E90C `clr.l D0; move.w (24,A5),D0; addq.l #1,D0;
        // cmpi.l #256,D0; bcs`, a length of 0..256 whose index is a word,
        // `(25,A5,D0.w)`; with an `integer` in it signed, the same unit's
        // 0x7E9F8 (domain-c's gap 65, bead domain-pascal-4cqm).
        if !matches!(rel, Rel::Eq | Rel::Ne)
            && unsigned_operand(p, lhs)
            && unsigned_operand(p, rhs)
            && l.ty() == Scalar::signed(Width::Long)
            && r.ty() == l.ty()
        {
            let u = Scalar::integer(Width::Long, Sign::Unsigned);
            let sum = |x: Expr| match x {
                Expr::Binary { op, lhs, rhs, .. } => Expr::Binary { op, lhs, rhs, ty: u },
                x => reinterpret(x, u),
            };
            (sum(l), sum(r))
        } else {
            (l, r)
        }
    } else {
        (l, r)
    };
    // Such a word against an unsigned one, `0..31` and `0..65535`: both
    // unsigned words, no widening (Reported by ../source: /lib/gprlib
    // gpr_circle_filled 0x53D5E `plane >= highest_plane`, `cmp.w
    // (36,A0),D3; bcs`; gap 143, bead domain-pascal-y7dk).
    let signed_word = |x: &Expr| x.ty() == Scalar::signed(Width::Word);
    let unsigned_word = Scalar::integer(Width::Word, Sign::Unsigned);
    let (l, r) = if nonneg16(lhs) && signed_word(&l) && r.ty() == unsigned_word {
        (reinterpret(l, unsigned_word), r)
    } else if nonneg16(rhs) && signed_word(&r) && l.ty() == unsigned_word {
        (l, reinterpret(r, unsigned_word))
    } else {
        (l, r)
    };
    // Such a word variable against a longword: widened as the unsigned word
    // it is ([`widen`]), the comparison unsigned when the longword is
    // (Reported by domain-c, its gap 119: cc.a88k 0x224FAA, 0x225710, 12
    // routines of bv, `clr.l; move.w ... bls`; an `integer` is `ext.l` in
    // both images, 14 sites; bead domain-pascal-53kzi).
    let zeroed = |x: Expr, s: &SExpr, other: &Expr| {
        if other.ty().width != Width::Long || other.ty().pointer || !signed_word(&x) || !nonneg16(s) {
            return x;
        }
        match x {
            Expr::Load { .. } => reinterpret(x, unsigned_word),
            // `ord` of an enumerated value.
            Expr::Convert { value, in_place: false, .. }
                if matches!(*value, Expr::Load { .. }) && value.ty().width == Width::Word =>
            {
                reinterpret(*value, unsigned_word)
            }
            x => x,
        }
    };
    let l = zeroed(l, lhs, &r);
    let r = zeroed(r, rhs, &l);
    let (l, r) = widen_operands(e, l, r)?;
    // Two longwords neither of which can be negative are ordered unsigned,
    // however deep the sum or product is ([`unsigned_operand`]; bead
    // domain-pascal-o0h7y): `a + b + 4 > c` of words, ROUTE_$INCOMING
    // 0xE87934 `bls`; `l * 2 + a > m`, DIR_$DO_OP_DIR_READU 0xE4DA88
    // `bhi`; in all 7 SAU2 routines this changes the image branches
    // unsigned.  A difference stays signed: of the routines that order one
    // of two `linteger`s, DIR_$DO_OP_RESOLVE, HINT_$LOOKUP_CACHE,
    // NAME_$LOCK_DIR and NETWORK_$REQUEST_SERVER branch signed, against
    // IO_$BUILD_DCTE_LIST 0xE3289A `bhi`.
    let signed_long = |x: &Expr| x.ty() == Scalar::signed(Width::Long);
    let (l, r) = if !matches!(rel, Rel::Eq | Rel::Ne)
        && l.ty().width == Width::Long
        && r.ty().width == Width::Long
        && !l.ty().pointer
        && !r.ty().pointer
        && (signed_long(&l) || signed_long(&r))
        && unsigned_operand(p, lhs)
        && unsigned_operand(p, rhs)
    {
        let u = Scalar::integer(Width::Long, Sign::Unsigned);
        let re = |x: Expr| match x {
            Expr::Binary { op, lhs, rhs, .. } => Expr::Binary { op, lhs, rhs, ty: u },
            x => reinterpret(x, u),
        };
        (re(l), re(r))
    } else {
        (l, r)
    };
    // Signed bytes are compared as words: Rev 8.89 has `move.b; ext.w`
    // before a `cmp.w`, a `cmpi.w` or a branch on 0 wherever it loads one
    // to compare (cc.a88k 0x9CF38, 0x90766; Reported by domain-c: 88
    // loads, no `cmp.b` before a signed branch; bead domain-pascal-94zpm).
    // The kernel's only `cmp.b` before one are in CRASH_SYSTEM's assembly
    // (0xE1E7FE, 0xE1E88E..0xE1E8AC); it tests a byte's sign in place,
    // `x < 0`, `x >= 0` (AST_$PMAP_ASSOC 0xE04380 `tst.b (185,A0); bmi`),
    // where Rev 8.89 widens too (cc.m68k 0x74FF6 `ext.w D0; bmi`).
    let signed_byte = |x: &Expr, s: &SExpr| {
        x.ty().width == Width::Byte && x.ty().sign == Sign::Signed && !p.types.is_boolean(s.ty)
    };
    let sign_test = matches!(rel, Rel::Lt | Rel::Ge) && matches!(&r, Expr::Const { value: 0, .. })
        && p.compiler_revision.as_deref() != Some("8.89");
    let (l, r) = if signed_byte(&l, lhs) && signed_byte(&r, rhs) && !sign_test {
        let word = Scalar::signed(Width::Word);
        (convert(l, word), convert(r, word))
    } else {
        (l, r)
    };
    // A 1- or 2-byte non-negative subrange of `integer` (`0..127`,
    // `0..8191`, a byte's `0..255`) ordered against a constant in its range or another such subrange:
    // unsigned words (ref 4.3.3, pp. 4-6..4-7: `<`, `<=`, `>`, `>=` are
    // unsigned when both operands are unsigned, a non-negative subrange
    // being unsigned, 'Max' p. 4-111).  Image: SOCK_$OPEN 0xE15DFA
    // `cmpi.w #32,D1; bcs.s` (a `0..8191` socket number), SAU7
    // PBU2_$DMA_START 0x3C4B6CE6 `cmpi.w #4,D2; bcs.s`, SAU9 SYSBUS_$INT
    // 0x3C40C47A `cmpi.w #8,D2; bcc.s` and the four SYSBUS_ routines after
    // it; ../source's /lib/streams ios_$validate_id 0x9E78 `cmpi.w
    // #127,(A1); bls.s` on Apollo's `ios_$id_t = 0..127`.  Only the
    // comparison: such a word keeps its sign when widened, divided or
    // compared with a signed value (bead domain-pascal-4x2).  A byte too
    // (../source's /lib/streams stream_$seek `st.modc <= 40` `bhi`; bead
    // domain-pascal-ofa7): REM_FILE_$SERVER `cmpi.w #42; bcs`,
    // RIP_$TABLE `cmpi.w #7; bhi`, ROUTE_$PROCESS `cmpi.w #16; bcs`,
    // XNS_IDP_$OS_DEMUX `cmpi.w #15; bcs`, every branch after the 23
    // compares this changes in SAU2 unsigned or an equality.
    // `ord` of an enumerated value too, a word that is never negative
    // (Reported by ../source: /lib/streams sio_mgr sio_set_modem_control
    // 0x2E9BC `cmpi.w #31; bhi`, sio_set_flag row 1862; bead
    // domain-pascal-osr5).
    let nonneg_const = |x: &SExpr| matches!(&x.value, Some(ConstValue::Int(v)) if *v >= 0);
    let (l, r) = if !matches!(rel, Rel::Eq | Rel::Ne)
        && l.ty() == Scalar::signed(Width::Word)
        && r.ty() == Scalar::signed(Width::Word)
        && ((nonneg16(lhs) && (nonneg16(rhs) || nonneg_const(rhs)))
            || (nonneg16(rhs) && nonneg_const(lhs)))
    {
        let u = Scalar::integer(Width::Word, Sign::Unsigned);
        // `ord` of an enumerated value keeps its conversion, now to the
        // unsigned word: the value loaded into a data register, as the
        // signed one was (sio_set_modem_control 0x2E9BA `move.w (A3),D0;
        // cmpi.w #31,D0; bhi.s; cmp.w (472,A5),D0`).
        let re = |x: Expr| match x {
            Expr::Convert { value, ty, in_place: false } if ty.width == Width::Word && value.ty().width == Width::Word => {
                Expr::Convert { value, ty: u, in_place: false }
            }
            x => reinterpret(x, u),
        };
        (re(l), re(r))
    } else {
        (l, r)
    };
    // An equality of two values each only retyped at its own width (`ord`
    // of an enumeration, ref 4-136): the values compared as they are, the
    // bits being the same (Reported by ../source: /lib/streams
    // stream_$redefine row 240 0x12916 `moveq #48,D1; and.b (9,A3),D1;
    // lsr.w #4,D1; cmp.w D0,D1`, a packed enumerated field against a
    // variable; bead domain-pascal-zy50).
    let strip = |x: Expr| match x {
        Expr::Convert { value, ty, in_place: false } if value.ty().width == ty.width => *value,
        x => x,
    };
    let (l, r) = if matches!(rel, Rel::Eq | Rel::Ne)
        && matches!(&l, Expr::Convert { value, ty, in_place: false } if value.ty().width == ty.width)
        && matches!(&r, Expr::Convert { value, ty, in_place: false } if value.ty().width == ty.width)
    {
        let (l, r) = (strip(l), strip(r));
        let t = l.ty();
        (l, reinterpret(r, t))
    } else {
        (l, r)
    };
    let (l, r) = if matches!(rel, Rel::Eq | Rel::Ne) {
        word_masked(l, r, !rev_8_89(p))
    } else {
        (l, r)
    };
    // The sign of an `integer`'s `lshft` is the shifted word's: /lib/gprlib
    // gsr_$$wide_arc 0x3833E `lsl.w D1,D3; smi D3` for `lshft(pattern,
    // pos mod 16) < 0` (Reported by ../source).  Orderings against 0 only:
    // that is the one compare of a word shift in the images' /lib, /com
    // and Display Manager; a shift used as a longword is widened first
    // ([`builtin_value`]; bead domain-pascal-af7rm).
    let (l, r) = {
        let word = Scalar::signed(Width::Word);
        let zero_long = |x: &Expr| matches!(x, Expr::Const { value: 0, ty } if ty.width == Width::Long);
        let shifted = |x: &Expr| match x {
            Expr::Binary { op: IrBinOp::Shl, lhs, rhs, ty } if ty.width == Width::Long => match &**lhs {
                Expr::Convert { value, .. } if value.ty() == word => Some(Expr::Binary {
                    op: IrBinOp::Shl,
                    lhs: value.clone(),
                    rhs: rhs.clone(),
                    ty: word,
                }),
                _ => None,
            },
            _ => None,
        };
        let zero_word = Expr::Const { value: 0, ty: word };
        if matches!(rel, Rel::Eq | Rel::Ne) {
            (l, r)
        } else if let (Some(x), true) = (shifted(&l), zero_long(&r)) {
            (x, zero_word)
        } else if let (true, Some(x)) = (zero_long(&l), shifted(&r)) {
            (zero_word, x)
        } else {
            (l, r)
        }
    };
    // `abs(x) > 0` (`<=`, and with the 0 on the left): unsigned, so the
    // same as `abs(x) <> 0` (`=`), which is how it is compared; best
    // effort (not checked against the image: no such site; an unsigned
    // ordering against 0 is refused by the selector).  `abs(x) >= 0` and
    // `abs(x) < 0` stay refused (constant conditions).
    let unsigned_abs = |x: &Expr| {
        let mut x = x;
        while let Expr::Convert { value, .. } = x {
            x = value;
        }
        matches!(
            x,
            Expr::Unary {
                op: IrUnOp::Abs,
                ..
            }
        ) && x.ty().sign == Sign::Unsigned
    };
    let zero = |x: &Expr| matches!(x, Expr::Const { value: 0, .. });
    let rel = match rel {
        Rel::Gt if zero(&r) && unsigned_abs(&l) && l.ty().sign == Sign::Unsigned => Rel::Ne,
        Rel::Le if zero(&r) && unsigned_abs(&l) && l.ty().sign == Sign::Unsigned => Rel::Eq,
        Rel::Lt if zero(&l) && unsigned_abs(&r) && r.ty().sign == Sign::Unsigned => Rel::Ne,
        Rel::Ge if zero(&l) && unsigned_abs(&r) && r.ty().sign == Sign::Unsigned => Rel::Eq,
        rel => rel,
    };
    // An unsigned word against 1, `x >= 1` (`x < 1`): the same as `x <> 0`
    // (`x = 0`), which is how it is compared, `tst.w; beq` (Reported by
    // ../source: SR10.2 /lib/streams create_transcript row 243 on a `0..5`
    // local; the SAU2 image has no `cmpi #1` before an unsigned branch, and
    // dpc's kernel none either; bead domain-pascal-6756).  Words only: a
    // char against `chr(1)` keeps `cmpi.b #1; scc` (MAP_CASE 0xE53FC8, in
    // an `and` formed as values).
    // Only under a stated 8.x revision: bind's compiler (Pascal 7.x,
    // 1988) compares, ASC_TO_NUMBER `moveq #1,D0; cmp.w (A1),D0; bhi.s`
    // (Reported by ../source).
    let rev8 = p.compiler_revision.as_deref().is_some_and(|r| r.starts_with("8."));
    let one = |x: &Expr| {
        rev8 && matches!(x, Expr::Const { value: 1, ty } if ty.width == Width::Word)
    };
    let to_zero = |x: Expr| match x {
        Expr::Const { ty, .. } => Expr::Const { value: 0, ty },
        x => x,
    };
    let (rel, l, r) = match rel {
        Rel::Ge if one(&r) && l.ty().sign == Sign::Unsigned => (Rel::Ne, l, to_zero(r)),
        Rel::Lt if one(&r) && l.ty().sign == Sign::Unsigned => (Rel::Eq, l, to_zero(r)),
        Rel::Le if one(&l) && r.ty().sign == Sign::Unsigned => (Rel::Ne, to_zero(l), r),
        Rel::Gt if one(&l) && r.ty().sign == Sign::Unsigned => (Rel::Eq, to_zero(l), r),
        rel => (rel, l, r),
    };
    // An ordering against 0 of an unsigned operand whose type's values all
    // fit the signed range of its width (`0..32767`, `linteger`
    // `0..2147483647`): a sign test, as the image makes it (BAT_$FREE
    // 0xE3B5B0..0xE3B5B6 `sub.l; bmi.s`, `rel < 0` of a linteger; bead
    // domain-pascal-uaq7).  The operand is seen as signed:
    // a load retyped, another value through a conversion of its width.
    //
    // A word type that uses the top bit (`0..65535`, pinteger) is tested
    // so too: the original compiler branches on the load's or `tst.w`'s
    // flags with the signed condition, so that 16#8000..16#FFFF count as
    // below 0 (bead domain-pascal-wkm5; the operand is unsigned by its
    // `cmpi.w #c; bhi/bls` bound and its zero-extension, `clr.l; move.w`
    // or `andi.l #0xffff`): `x <= 0` `ble` (MT_PURGE_UCB's module-local
    // neighbor, SAU5 0xE75916; MT_$ACQUIRE, SAU5 0xE760B6; SOCK_$PUT_INT,
    // SAU2 0xE161AA, SAU5 0xE167F6), `x > 0` `ble` around the part
    // (PKT_$BLD_INTERNET_HDR 0xE122D6), `x < 0` `bmi` (WIN_$DINIT SAU5
    // 0xE19EDE, PBU_$GET_DCTE SAU5 0xE59212).  No `tst`/load of a word is
    // followed by `bhi`/`bls`/`bcs`/`bcc` in either image's compiled code.
    // One clamp has the `=` form instead (audit_$log_cname_op 0xE4BEFE
    // `tst.w D2; bne`, read `<= 0` by ../source).  Bytes that use the top
    // bit (`0..255`) keep the unsigned relation (no site), which the
    // selector makes `=`/`<>` or a never/always test.
    let (l, r) = if matches!(rel, Rel::Lt | Rel::Le | Rel::Gt | Rel::Ge) {
        let fits = |x: &Expr, s: &SExpr| {
            let t = x.ty();
            let max = match t.width {
                Width::Byte => 0x7f,
                Width::Word => 0xffff,
                Width::Long => 0x7fff_ffff,
                Width::Quad => i64::MAX,
            };
            t.sign == Sign::Unsigned
                && matches!(p.types.ordinal_range(s.ty), Some((lo, hi)) if lo >= 0 && hi <= max)
        };
        let signed = |x: Expr| -> Expr {
            let t = Scalar::signed(x.ty().width);
            match x {
                Expr::Load { addr, .. } => Expr::Load { addr, ty: t },
                x => Expr::Convert {
                    value: Box::new(x),
                    ty: t,
                    in_place: false,
                },
            }
        };
        let zero_of = |x: &Expr| Expr::Const {
            value: 0,
            ty: Scalar::signed(x.ty().width),
        };
        match (zero(&l), zero(&r)) {
            (false, true) if fits(&l, lhs) => (signed(l), zero_of(&r)),
            (true, false) if fits(&r, rhs) => (zero_of(&l), signed(r)),
            _ => (l, r),
        }
    } else {
        (l, r)
    };
    Ok(Cond::Compare {
        op: rel,
        lhs: l,
        rhs: r,
    })
}

/// Whether the division or remainder `e` is by a value that fits a word.
fn word_divisor(e: &Expr) -> bool {
    let Expr::Binary { rhs, .. } = e else {
        return false;
    };
    match &**rhs {
        Expr::Const { value, .. } => fits(*value, Scalar::signed(Width::Word)),
        Expr::Convert { value, .. } => value.ty() == Scalar::signed(Width::Word),
        _ => false,
    }
}

/// The operands of a comparison brought to one type (ref 4.3.1 p. 4-5:
/// operands smaller than 32 bits are computed "with 32 bits of precision
/// when necessary to achieve correct arithmetic"; p. 9-32, message 250:
/// the compiler knows a negative number never equals an unsigned subrange
/// value, so comparisons have their mathematical meaning).
///
/// - A signed word and an unsigned one (`integer` against `0..65535`):
///   both widened to longwords, compared signed (codegen-patterns 7.1,
///   "Mixed widths and signs": TTY_$K_PUT 0xE67C42..0xE67C4A `move.w
///   D2,D0; clr.l D1; ext.l D0; move.w (A4),D1; cmp.l D1,D0; bge.b`;
///   tty_$i_put_chars 0xE1B050..0xE1B058; tty_$i_err 0xE1BD7C..0xE1BD8A;
///   26 `cmp.l` of two widened words in compiled code, every ordered
///   one with a signed branch; `tools/cmpsurvey.py`, widen).
/// - A word against a longword: the word widened by its own sign, when
///   the longword is signed or both are unsigned (`ext.l Dn; cmp.l
///   <ea>,Dn`, 0xE179BC; `clr.l Dn; move.w; cmp.l <ea>,Dn; bls`,
///   0xE0D7CE; 38 sites, `tools/cmpsurvey.py`, widen1).
///
/// - A signed longword and an unsigned one (`integer32` against
///   `0..2147483647`), or a signed word against an unsigned longword:
///   compared signed (ref 4.3.3, pp. 4-6..4-7: `<`, `<=`, `>`, `>=` are
///   "signed except" when both operands are unsigned run-time values or
///   one is and the other a constant in 0..2147483647), the word widened
///   by its own sign (`ext.l`, as above), the unsigned longword read as
///   it is (its values, 0..2^31-1, are the same signed).  **Uncertain:**
///   no image site of these mixes is identified (the image does not
///   show which longwords are `integer32`); the instructions are those
///   of the forms above.
///
/// Anything else that mixes widths or signs (a byte against a word) is
/// not supported yet.
fn widen_operands(e: &SExpr, l: Expr, r: Expr) -> Res<(Expr, Expr)> {
    let (lt, rt) = (l.ty(), r.ty());
    if lt == rt {
        return Ok((l, r));
    }
    let long = Scalar::signed(Width::Long);
    // `abs` of a word (`0..32767`, unsigned) against a signed word: a word
    // compare, signed (TPAD_$DATA 0xE69250 `cmp.w (-0x12,A2),D5w; bge.b`
    // and 0xE692DA, `abs(delta_x) < hysteresis` with an `integer`
    // hysteresis; codegen-patterns 8, "abs"), not the widening of a
    // `0..65535` word below: the values fit the signed word.
    let abs16 = |x: &Expr| {
        matches!(x, Expr::Unary { op: IrUnOp::Abs, ty, .. }
            if ty.width == Width::Word && ty.sign == Sign::Unsigned && !ty.pointer)
    };
    let signed_word = |t: Scalar| t == Scalar::signed(Width::Word);
    if abs16(&l) && signed_word(rt) {
        return Ok((reinterpret(l, rt), r));
    }
    if abs16(&r) && signed_word(lt) {
        return Ok((l, reinterpret(r, lt)));
    }
    match (lt.width, rt.width) {
        (Width::Word, Width::Word) => return Ok((convert(l, long), convert(r, long))),
        (Width::Word, Width::Long) if rt.sign == Sign::Signed || lt.sign == rt.sign => {
            return Ok((convert(l, rt), r))
        }
        (Width::Long, Width::Word) if lt.sign == Sign::Signed || lt.sign == rt.sign => {
            return Ok((l, convert(r, lt)))
        }
        // Here the longword is unsigned and the word signed.
        (Width::Word, Width::Long) => return Ok((convert(l, long), reinterpret(r, long))),
        (Width::Long, Width::Word) => return Ok((reinterpret(l, long), convert(r, long))),
        (Width::Long, Width::Long) => return Ok((reinterpret(l, long), reinterpret(r, long))),
        _ => {}
    }
    Err(unsupported(
        e.span,
        format!(
            "comparing a {}-byte {} value with a {}-byte {} one (implicit widening) is",
            lt.bytes(),
            sign_name(lt),
            rt.bytes(),
            sign_name(rt)
        ),
    ))
}

/// `lhs = rhs` / `lhs <> rhs` of two records (ref Table 4-1, p. 4-2:
/// `=` and `<>` for "All types"), compared in memory ([`Cond::Block`];
/// codegen-patterns 7.1, "Records").  The image compares every byte
/// (`cmpm`), so bytes no field covers (alignment padding) would take part;
/// the reference does not say what equality of records with such bytes
/// means, and the kernel sites found compare UIDs and clock values, which
/// have none: a record with uncovered bytes is not supported yet.  Arrays
/// and strings are not supported yet (the byte loop at 0xE6C278 compares
/// a 6-character array with `cmpm.b`, not `cmpm.w` as the 6-byte records
/// are, so the unit depends on more than the size).
fn record_compare(p: &Program, e: &SExpr, rel: Rel, lhs: &SExpr, rhs: &SExpr) -> Res<Cond> {
    if !matches!(rel, Rel::Eq | Rel::Ne) {
        return Err(unsupported(e.span, "ordering records is"));
    }
    if lhs.value.is_some() || rhs.value.is_some() {
        return Err(unsupported(e.span, "comparing a record constant is"));
    }
    let size = p.types.size(lhs.ty);
    // Compatible records of other sizes: an alignment attribute rounds a
    // record's size (ref 3.15.6.2, Figure 3-21 p. 3-67; Figure 3-26 p.
    // 3-71), and `[attrs] T` is `T` for compatibility.  Comparing `size`
    // bytes would read beyond the smaller one.
    if p.types.size(rhs.ty) != size {
        return Err(unsupported(
            e.span,
            "comparing records of different sizes (an alignment attribute changes a record's \
             size, ref 3.15.6.2) is",
        ));
    }
    // `cmpm` moves words or longwords through both addresses: neither may
    // be odd ([`check_even`]; ref 3.15.6.8 p. 3-76 for a parameter).
    check_even(p, lhs)?;
    check_even(p, rhs)?;
    // Four bytes: one longword compare, `move.l (8,A6),D3; cmp.l
    // (-54,A1),D3; bne` (Reported by ../source: /lib/gprlib gsr_tri
    // insert_ctl row 81, `ctl[i].pt = p` of two gsr_point_t; gap 34, bead
    // domain-pascal-6wsr).
    if size == 4 {
        let ty = Scalar::unsigned(Width::Long);
        return Ok(Cond::Compare {
            op: rel,
            lhs: Expr::Load { addr: addr_of(p, lhs)?, ty },
            rhs: Expr::Load { addr: addr_of(p, rhs)?, ty },
        });
    }
    // Bytes no field covers (padding) take part: the image compares the
    // whole record (Reported by ../source: db's asm get_expr 0x112A2
    // compares two 50-byte opval_t, a small set among their fields, as 25
    // words with `cmpm.w`).  The reference gives no rule.
    Ok(Cond::Block {
        op: rel,
        lhs: addr_of(p, lhs)?,
        rhs: addr_of(p, rhs)?,
        size,
    })
}

/// `lhs = rhs` / `lhs <> rhs` of two arrays, or of an array of `char` and
/// a string constant of its length (ref Table 4-1, p. 4-2: `=` and `<>`
/// apply to "All types"), compared in memory as records are
/// ([`record_compare`]; codegen-patterns 7.1, "Records"): DISK_IO
/// 0xE3D846 `lea (-0x78,A6),A0; lea (0x20,A3),A1; moveq #7,D1; cmpm.l
/// (A1)+,(A0)+; dbne` for `verify_info.l <> req^.header.l`, two arrays of
/// 8 longwords; the module-local DISK_ routine at 0xE6C266 `lea (2,A0),A1;
/// lea (0x44,PC),A3; moveq #5,D2; cmpm.b (A3)+,(A1)+; dbne` for `apollo <>
/// 'APOLLO'`, the constant's cell in the code section (codegen-patterns
/// 1.5), compared in bytes (bead domain-pascal-yqf6).
fn array_compare(p: &Program, e: &SExpr, rel: Rel, lhs: &SExpr, rhs: &SExpr) -> Res<Cond> {
    let string = |x: &SExpr| {
        matches!(
            (&x.value, p.types.kind(x.ty)),
            (Some(ConstValue::Str(_)), TypeKind::StringLit { .. })
        )
    };
    if !string(lhs) && !string(rhs) && !matches!(rel, Rel::Eq | Rel::Ne) {
        // Ordering two arrays of `char` of one length (ref Table 4-1, p.
        // 4-2, "Non-pointer types"): the first differing character
        // decides, by its ISO Latin-1 code, unsigned.  Reported by
        // ../source: SR10.2 /com/bind_sr9.7 quick_name (mod0 0x2818..
        // 0x2826) `moveq #31,D1; lea (40,A4),A1; cmpm.b (A1)+,(A3)+;
        // dbne D1,*-2; bls` for two 32-character names, `>`.  Best effort
        // (no kernel site; bead domain-pascal-6t2v).
        let chars = |x: &SExpr| match p.types.kind(p.types.canon(x.ty)) {
            TypeKind::Array { elem, .. } => p.types.is_char(*elem),
            _ => false,
        };
        let size = p.types.size(lhs.ty);
        if !chars(lhs) || !chars(rhs) || p.types.size(rhs.ty) != size || lhs.value.is_some()
            || rhs.value.is_some()
        {
            return Err(unsupported(e.span, "ordering records or arrays other than of `char` is"));
        }
        best_effort(e.span, "ordering arrays of `char` (no kernel site) is")?;
        return Ok(Cond::Block {
            op: rel,
            lhs: addr_of(p, lhs)?,
            rhs: addr_of(p, rhs)?,
            size,
        });
    }
    if !string(lhs) && !string(rhs) {
        // Two arrays: in longwords from 32 bytes as DISK_IO's (0xE3D846);
        // otherwise in the record forms, whose unit (`cmpm.w` for 6 bytes,
        // `cmpm.l` for 8) the image's array compares are not shown to use
        // (an array of `char` against a constant is a `cmpm.b` loop,
        // 0xE6C278).
        let size = p.types.size(lhs.ty);
        let elem = match p.types.kind(lhs.ty) {
            TypeKind::Array { elem, .. } => Some(p.types.size(*elem)),
            _ => None,
        };
        if !(elem == Some(4) && size >= 32 && size % 4 == 0) {
            best_effort(
                e.span,
                "comparing arrays other than of longwords from 32 bytes (in the record forms; \
                 the unit of the image's array loops by element size is not surveyed, \
                 codegen-patterns 7.1) is",
            )?;
        }
        return record_compare(p, e, rel, lhs, rhs);
    }
    let (var, lit) = if string(rhs) { (lhs, rhs) } else { (rhs, lhs) };
    let size = p.types.size(var.ty);
    let TypeKind::Array { elem, .. } = p.types.kind(var.ty) else {
        return Err(unsupported(
            e.span,
            "comparing a string constant with a non-array is",
        ));
    };
    if !p.types.is_char(*elem) || var.value.is_some() || p.types.size(lit.ty) != size {
        return Err(unsupported(
            e.span,
            "comparing a string constant with other than an array of `char` of its length is",
        ));
    }
    if !matches!(rel, Rel::Eq | Rel::Ne) {
        return Err(unsupported(e.span, "ordering arrays is"));
    }
    check_even(p, var)?;
    let cell = Addr::Const(pool_const(
        p,
        lit.value.as_ref().unwrap(),
        lit.ty,
        lit.span,
    )?);
    let v = addr_of(p, var)?;
    let (lhs, rhs) = if string(rhs) { (v, cell) } else { (cell, v) };
    Ok(Cond::Block {
        op: rel,
        lhs,
        rhs,
        size,
    })
}

/// `s = t` and `s <> t` (ref "Set Operations", p. 4-176) for a
/// register-sized set: the two sets' values compared as integers of the
/// set's size (codegen-patterns 5.1, "Set comparisons"; bead
/// domain-pascal-2i6f).
///
/// - `s = []`, `s <> []`: the set's value against 0, `tst` of a set
///   variable (TTY_$K_GET 0xE1C5D4 `tst.w (10,A2); beq`), the flags of the
///   `and` for an intersection or a difference (TTY 0xE1BFFE `moveq
///   #7,D1; and.w (8,A2),D1; beq.s`; PROC2_$SIGPAUSE 0xE3FAC6 `move.l
///   (-108,A4),D1; not.l D1; and.l (-100,A4),D1; beq.s`).
/// - Against a non-empty constant: `cmpi #mask` on the left operand's
///   value: PROC1_$SET_PRIORITY 0xE152AC..0xE152B6 and PROC1_$INIT
///   0xE2F9A8..0xE2F9B2 `moveq #11,D0; and.w (84,An),D0; cmpi.w #8,D0;
///   bne.s` (`flags * [0, 1, 3] = [3]` in ../source's reading); OS_$INIT
///   0xE339EC..0xE33A10 `move.w (-34,A6),D0; andi.w #-0x7ffc,D0; ...;
///   cmpi.w #4,D0; seq D0` (`boot.flags * [2, 15] = [2]` as a value);
///   RING_$SENDP 0xE75C38 `cmpi.w #0x14,D7; bne.s` (a held set, `= [2,
///   4]`).
/// - Two run-time sets: `cmp Dr,Dl`, the left operand's value in Dl:
///   SIO_$K_SET_PARAM 0xE680F6..0xE68102 `moveq #1,D1; moveq #1,D0; and.l
///   (-24,A6),D1; and.l (A2),D0; cmp.l D0,D1; beq.s` (`copy.flags1 * [0]
///   <> params.flags1 * [0]`, 7 times in that routine; the image has the
///   left operand in D1, `dpc` in D0, as 0xE49C2E's integer `and.l; and.l;
///   cmp.l D1,D0`: the register depends on the context, not reproduced
///   there); two set variables, SIO_$K_SET_PARAM 0xE682DC `move.l
///   (8,A2),D1; cmp.l (-0x10,A6),D1; bne.s` (`params.break_mask =
///   copy.break_mask`; the register may differ by context).
/// - **Uncertain:** a set in memory against a constant, `cmpi #mask,<ea>`
///   with no load, has no set site; it is the integer comparison's form
///   (0xE4FE90 `cmpi.w #4,(18,A6)`, 0xE58624 `cmpi.l #0x230001,(A0)`,
///   0xE4BAE0 `cmpi.l #0x400,(16,A3)`), as `tst <ea>` is for `[]`
///   (TTY_$K_GET 0xE1C5D4).
///
/// In each the code is the integer comparison's (codegen-patterns 7.1),
/// and `dpc` lowers the set comparison as one.
///
/// Best effort (not byte-identical; bead domain-pascal-61fd, no site
/// known for any of these):
/// - subset `s <= t` and superset `s >= t` ([`set_inclusion`]);
/// - a constant left operand of `=`/`<>` (`[2] = s`): the operands
///   swapped, `s = [2]` (the relations are symmetric);
/// - a one-byte set against a set other than `[]`: both widened to a
///   word, as for `[]` (acl_$prim_create_internal 0xE45270).
///
/// A set of more than a longword: [`large_set_compare`].
fn set_compare(p: &Program, e: &SExpr, rel: Rel, lhs: &SExpr, rhs: &SExpr) -> Res<Cond> {
    if p.types.size(lhs.ty) > 4 || p.types.size(rhs.ty) > 4 {
        return large_set_compare(p, e, rel, lhs, rhs);
    }
    if matches!(rel, Rel::Le | Rel::Ge) {
        return set_inclusion(p, rel, lhs, rhs);
    }
    if !matches!(rel, Rel::Eq | Rel::Ne) {
        return Err(unsupported(e.span, "this comparison of sets is"));
    }
    // Best effort (not byte-identical): `c = s` as `s = c`, no site.
    let (lhs, rhs) = if lhs.value.is_some() && rhs.value.is_none() {
        (rhs, lhs)
    } else {
        (lhs, rhs)
    };
    if lhs.value.is_some() {
        return Err(unsupported(e.span, "a comparison of two constant sets is"));
    }
    let empty = |x: &SExpr| matches!(&x.value, Some(ConstValue::Set(m)) if m.is_empty());
    // The operation's type: the left operand's, or a wider run-time right
    // operand's (a constructor's own type is sized by its high end, ref
    // 3.9.3 p. 3-16; [`set_value`]).
    let base = if rhs.value.is_none() && p.types.size(rhs.ty) > p.types.size(lhs.ty) {
        rhs
    } else {
        lhs
    };
    let ty = match scalar_of(p, base)? {
        // A one-byte set compared with `[]`: widened to a word and
        // tested there, acl_$prim_create_internal 0xE45270..0xE45278
        // `clr.w D1; move.b (27,A4),D1; tst.w D1; beq.s` (`prot.
        // world_rights <> []`, ../source's reading; codegen-patterns 5.1,
        // "One-byte sets"; the only site).
        // Best effort (not byte-identical): a one-byte set against a set
        // other than `[]` (no site) is widened the same way.
        t if t.width == Width::Byte => Scalar::unsigned(Width::Word),
        t => t,
    };
    let l = set_value(p, lhs, ty)?;
    let r = if empty(rhs) {
        Expr::Const { value: 0, ty }
    } else {
        set_value(p, rhs, ty)?
    };
    Ok(Cond::Compare {
        op: rel,
        lhs: l,
        rhs: r,
    })
}

/// Subset `s <= t` and superset `s >= t` of register-sized sets (ref "Set
/// Operations", p. 4-176: `s <= t` is true when every member of `s` is
/// one of `t`, `s >= t` when every member of `t` is one of `s`).
///
/// Best effort (not byte-identical; bead domain-pascal-61fd): no site is
/// known (the image cannot tell `s <= t` from `s - t = []`), so `s <= t`
/// is lowered as `s - t = []` and `s >= t` as `t - s = []`, the
/// difference's code (codegen-patterns 5.1, "Values") tested for `[]` on
/// the flags of its `and` (PROC2_$SIGPAUSE 0xE3FAC6 `move.l (-108,A4),D1;
/// not.l D1; and.l (-100,A4),D1; beq.s`).  A one-byte set is widened to a
/// word, as for `[]` (acl_$prim_create_internal 0xE45270).
fn set_inclusion(p: &Program, rel: Rel, lhs: &SExpr, rhs: &SExpr) -> Res<Cond> {
    let (sub, sup) = if rel == Rel::Le {
        (lhs, rhs)
    } else {
        (rhs, lhs)
    };
    // The operation's type: a run-time operand's, the wider one's if both
    // are (constants take the operation's type, [`set_value`]).
    let base = if sub.value.is_some()
        || (sup.value.is_none() && p.types.size(sup.ty) > p.types.size(sub.ty))
    {
        sup
    } else {
        sub
    };
    let ty = match scalar_of(p, base)? {
        t if t.width == Width::Byte => Scalar::unsigned(Width::Word),
        t => t,
    };
    Ok(Cond::Compare {
        op: Rel::Eq,
        lhs: Expr::SetOp {
            op: SetOp::Diff,
            lhs: Box::new(set_value(p, sub, ty)?),
            rhs: Box::new(set_value(p, sup, ty)?),
            ty,
        },
        rhs: Expr::Const { value: 0, ty },
    })
}

/// The units a set of `bytes` bytes (more than a longword, a whole number
/// of words, ref 3.9.3) is handled in: its offset and width, longwords
/// first, a last word for a size that is not a multiple of 4.
///
/// Bytes where an operand among `of` is a register-sized set on a
/// little-endian target ([`native_set_operand`]), words where a smaller
/// set's first byte is not on a longword of the larger's (no site).
fn large_set_units(p: &Program, bytes: u32, of: &[&SExpr]) -> Vec<(i32, Width)> {
    if of.iter().any(|e| native_set_operand(p, e)) {
        return (0..bytes as i32).map(|o| (o, Width::Byte)).collect();
    }
    if of.iter().any(|e| set_operand_off_longword(p, bytes, e)) {
        return (0..bytes as i32 / 2).map(|i| (2 * i, Width::Word)).collect();
    }
    let mut units: Vec<(i32, Width)> = (0..bytes / 4)
        .map(|i| (4 * i as i32, Width::Long))
        .collect();
    if bytes % 4 != 0 {
        units.push((4 * (bytes / 4) as i32, Width::Word));
    }
    units
}

/// The set `e` views through type transfers to set types of its size: the
/// same bytes (ref "Type Transfer Functions", p. 4-197), copied as a
/// variable is (/lib/gprlib set_event_mask 0x1B83C, `levels_t(keys)`,
/// `moveq #7,D1; move.l (A2)+,(A3)+; dbf`; gprlib gap 128, bead
/// domain-pascal-lbdu).
fn transferred_set<'a>(p: &Program, e: &'a SExpr) -> &'a SExpr {
    match &e.kind {
        ExprKind::Transfer(x)
            if e.value.is_none()
                && is_set(p, e.ty)
                && is_set(p, x.ty)
                && p.types.size(x.ty) == p.types.size(e.ty) =>
        {
            transferred_set(p, x)
        }
        _ => e,
    }
}

/// Whether `e` is or combines a set variable smaller than `bytes` whose
/// first byte falls inside a longword of a set of `bytes` bytes.
fn set_operand_off_longword(p: &Program, bytes: u32, e: &SExpr) -> bool {
    let e = transferred_set(p, e);
    if e.value.is_some() {
        return false;
    }
    if e.is_designator() {
        let n = p.types.size(e.ty);
        return is_set(p, e.ty) && n < bytes && (bytes - n) % 4 == 2;
    }
    match &e.kind {
        ExprKind::Binary { lhs, rhs, .. } => {
            set_operand_off_longword(p, bytes, lhs) || set_operand_off_longword(p, bytes, rhs)
        }
        _ => false,
    }
}

/// Whether `e` is or combines a set variable of register size on a
/// little-endian target, where it is a native integer (bit k member k:
/// its byte i holds members 8i..8i+7) and not the byte string of a larger
/// set (byte `bytes - 1 - i` holds them; docs/aarch64.md, "Byte order").
/// Its bytes are then taken one at a time, in reverse (bead
/// domain-pascal-xbb1).
fn native_set_operand(p: &Program, e: &SExpr) -> bool {
    if big_endian() || e.value.is_some() {
        return false;
    }
    if e.is_designator() {
        return is_set(p, e.ty) && p.types.size(e.ty) <= 4;
    }
    match &e.kind {
        ExprKind::Binary { lhs, rhs, .. } => {
            native_set_operand(p, lhs) || native_set_operand(p, rhs)
        }
        _ => false,
    }
}

/// The bytes of the set constant `members` in a set of `bytes` bytes (ref
/// 3.9.3 p. 3-16, Figure 3-6: member k is bit k mod 8 of the byte
/// `(bytes*8 - 1 - k) div 8`).
fn large_set_bytes(members: &[i64], bytes: u32, span: Span) -> Res<Vec<u8>> {
    let bits = bytes as i64 * 8;
    let mut out = vec![0u8; bytes as usize];
    for &k in members {
        if !(0..bits).contains(&k) {
            return Err(unsupported(
                span,
                format!("a set constant with a member outside the {bits} bits of its set is"),
            ));
        }
        out[((bits - 1 - k) / 8) as usize] |= 1 << (k % 8);
    }
    Ok(out)
}

/// The unit of `w` at offset `o` of the set constant `b` ([`large_set_bytes`])
/// as a constant of that unit.
fn large_set_unit_const(b: &[u8], o: i32, w: Width) -> Expr {
    let ty = Scalar::unsigned(w);
    let bits = image_value(&b[o as usize..(o as u32 + w.bytes()) as usize]);
    Expr::Const {
        value: imm_value(bits, ty),
        ty,
    }
}

/// Whether `x` is a set constructor or a set constant (a constructor of
/// constant members is folded into one).
fn cons_like(x: &SExpr) -> bool {
    matches!(x.kind, ExprKind::SetCons(_)) || matches!(x.value, Some(ConstValue::Set(_)))
}

/// The operands of the condition of an `if` with an empty `then` part and
/// no `else`, in evaluation order, each to be evaluated for nothing: those
/// of a comparison or a test that are not constants, of both sides of a
/// plain `and`/`or`, of the left of `and then`/`or else` (and of the
/// right when it calls nothing: a call there runs only on one outcome).
/// `None` for a condition whose effect would be lost (a call on the right
/// of `and then`/`or else`) or with no operand form (a block or set
/// comparison).
fn empty_if_operands(c: &Cond) -> Option<Vec<Expr>> {
    fn go(c: &Cond, out: &mut Vec<Expr>) -> bool {
        match c {
            Cond::Compare { lhs, rhs, .. } => {
                for e in [lhs, rhs] {
                    if !matches!(e, Expr::Const { .. }) {
                        out.push(e.clone());
                    }
                }
                true
            }
            Cond::Test(e) | Cond::Odd(e) => {
                if !matches!(e, Expr::Const { .. }) {
                    out.push(e.clone());
                }
                true
            }
            Cond::Not(c) => go(c, out),
            Cond::And(a, b) | Cond::Or(a, b) => go(a, out) && go(b, out),
            Cond::AndThen(a, b) | Cond::OrElse(a, b) => {
                let mut calls = Vec::new();
                cond_calls(b, &mut calls);
                calls.is_empty() && go(a, out) && go(b, out)
            }
            Cond::Block { .. } | Cond::SetEmpty { .. } => false,
        }
    }
    let mut out = Vec::new();
    go(c, &mut out).then_some(out)
}

/// A run-time element of a set constructor ([`large_set_cons_members`]):
/// a member, or a range with a run-time bound.
enum RunElem<'a> {
    One(&'a SExpr),
    Range(&'a SExpr, &'a SExpr),
}

/// The members of a set constructor (ref "Set Operations", p. 4-173): the
/// constant ones (single members and ranges with constant bounds) and the
/// run-time elements in their order, single members and ranges with a
/// run-time bound (built inline, [`StmtKind::StoreSetRange`]: SAU8
/// MST_$INIT 0x3C33F0E; PAS_$SET_BUILD 0xE11FA8 is never called from
/// compiled code, codegen-patterns 5.1).
fn large_set_cons_members(items: &[(SExpr, Option<SExpr>)]) -> (Vec<i64>, Vec<RunElem<'_>>) {
    let mut konst = Vec::new();
    let mut run = Vec::new();
    for (x, hi) in items {
        let lo = x.value.as_ref().and_then(|v| v.ordinal());
        match hi {
            None => match lo {
                Some(k) => konst.push(k),
                None => run.push(RunElem::One(x)),
            },
            Some(h) => match (lo, h.value.as_ref().and_then(|v| v.ordinal())) {
                (Some(a), Some(b)) => konst.extend(a..=b),
                _ => run.push(RunElem::Range(x, h)),
            },
        }
    }
    (konst, run)
}

/// The statement that sets (`value`) or clears the run-time element `x`
/// of a constructor in the set of `bytes` bytes at `dst`; with `only`,
/// every other member cleared first ([`large_set_into`]).
fn run_elem_stmt(
    p: &Program,
    dst: &Addr,
    bytes: u32,
    x: &RunElem,
    value: bool,
    only: bool,
) -> Res<StmtKind> {
    Ok(match x {
        RunElem::One(e) => StmtKind::StoreSetMember {
            set: dst.clone(),
            bytes,
            elem: set_element(p, e)?,
            guard: leaves_set(p, e, i64::from(bytes) * 8 - 1),
            value,
            only,
        },
        RunElem::Range(lo, hi) => StmtKind::StoreSetRange {
            set: dst.clone(),
            bytes,
            lo: set_element(p, lo)?,
            hi: set_element(p, hi)?,
            value,
            clear: only,
        },
    })
}

/// `d := e` for a set `d` of more than a longword (ref "Assignment", p.
/// 4-25; "Set Operations", pp. 4-173..4-175; layout ref 3.9.3), as stores
/// into `d` itself:
///
/// - a constant: [`StmtKind::StoreSetConst`], a store of each longword (a
///   last word for a size that is not a multiple of 4), `move.l
///   #imm`/`clr.l`: MSG_$INIT 0xE31BD4
///   `move.l #0x4000000,(0x1e0,A0); clr.l (0x1e4,A0)` (`[58]` of a
///   64-bit set), MST_$INIT 0xE30B98 `clr.l (MST_$ASID_LIST).l; move.l
///   #1,(MST_$ASID_LIST+4).l` (`[0]`);
/// - a set variable: a block copy ([`StmtKind::Copy`]);
/// - `[k]`, `s + [k]`, `[k] + s`, `s - [k]` with run-time members:
///   [`StmtKind::StoreSetMember`] on `d` after the rest is assigned;
///   constant members of `+`/`-` too, each set or cleared on its byte;
///   the rest of
///   `t + [k]` (`t` another set) copied into `d` first;
/// - `+`, `*`, `-` of set variables and constants: each longword (and
///   last word) of `d` stored from the operation on the same units of the
///   operands, as on register-sized sets ([`Expr::SetOp`]): MSG_$FORK
///   0xE73F68 `move.l (A4)+,D1; or.l D1,(A2)+` per longword.  Never a copy
///   of one operand followed by the other `or`ed in: an operand may be
///   `d` itself under another address (a `var` parameter, a pointer's
///   target), which the copy would overwrite before it is read.
///
/// Best effort (not byte-identical): the image forms `[k]` and the
/// operations in a frame temporary and copies it into `d` (MSG_$OPENI
/// 0xE59248..0xE5926E, MSG_$CLOSEI 0xE59454..0xE5948C, MSG_$FORK
/// 0xE73F42..0xE73F6C; codegen-patterns 5.1); `dpc` has no such
/// temporary.  The result is the same: the operands are the same object
/// as `d` or disjoint from it, each unit of `d` is formed from the same
/// unit of the operands, and a run-time member is evaluated after the
/// stores before it (a member's value cannot depend on `d`'s bits but
/// through `in`, which no kernel site does).
fn large_set_store(p: &Program, s: &SStmt, target: &SExpr, value: &SExpr) -> Res<Vec<Stmt>> {
    let volatile =
        volatile_access(p, target).is_some() || p.types.has_volatile_part(target.ty);
    check_even(p, target)?;
    let bytes = p.types.size(target.ty);
    let dst = addr_of(p, target)?;
    // Shared memory in Domain/OS user code (bead domain-pascal-w0gc0; asked
    // for by ../source, evidence/native-user/repro/volatile_big_set.pas): a
    // constant or a set copied, by plain stores, or members of `d` itself
    // changed, each by one change of its byte.  Also an operation on other
    // set variables, whose units are each stored once; one on `d` itself
    // stays refused, a change by another process between its load and its
    // store being lost.  Into a set that is not volatile, anything: the
    // operands are read by plain loads, as the m68k reads their longwords
    // (bead domain-pascal-1g9ly).
    let shared = p.shared_changes
        && (!volatile
            || value.value.is_some()
            || set_variables_only(p, value, &dst)
            || value.is_designator()
            || matches!(&value.kind, ExprKind::Binary { op, lhs, rhs }
                if match op {
                    BinOp::Add if cons_like(lhs) && !cons_like(rhs) => Some(rhs),
                    BinOp::Add | BinOp::Sub if cons_like(rhs) => Some(lhs),
                    _ => None,
                }
                .is_some_and(|x| x.is_designator() && addr_of(p, x).is_ok_and(|a| a == dst))));
    if (volatile || volatile_access(p, value).is_some())
        && !(shared && shared_set(p, target) && shared_set(p, value))
    {
        return Err(unsupported(
            s.span,
            "an assignment to or from a volatile set of more than a longword (ref \
             3.15.1-3.15.3) is",
        ));
    }
    let mut out = Vec::new();
    large_set_into(p, s.span, &dst, bytes, value, &mut out)?;
    if volatile {
        for st in &mut out {
            if let StmtKind::StoreSetMember { set, .. } | StmtKind::StoreSetRange { set, .. } = &mut st.kind {
                *set = Addr::Volatile {
                    addr: Box::new(set.clone()),
                    access: Access { device: false, atomic: false },
                };
            }
        }
    }
    Ok(out)
}

/// Whether set `e` is `+`, `*`, `-` of set variables alone, none of them the
/// one at `dst`.
fn set_variables_only(p: &Program, e: &SExpr, dst: &Addr) -> bool {
    match &e.kind {
        ExprKind::Binary { op: BinOp::Add | BinOp::Sub | BinOp::Mul, lhs, rhs } => [lhs, rhs].iter().all(|x| {
            x.value.is_none()
                && if x.is_designator() {
                    addr_of(p, x).is_ok_and(|a| a != *dst)
                } else {
                    set_variables_only(p, x, dst)
                }
        }),
        _ => false,
    }
}

/// Whether set `e` of more than a longword, if it is volatile, is ordinary
/// memory that the target reads by plain loads and changes by a call
/// ([`dpc_sema::Program::shared_changes`]).
fn shared_set(p: &Program, e: &SExpr) -> bool {
    p.shared_changes && !volatile_access(p, e).is_some_and(|a| a.device)
}

/// The statements of [`large_set_store`] that make the set of `bytes`
/// bytes at `dst` hold `value`, appended to `out`.
fn large_set_into(
    p: &Program,
    span: Span,
    dst: &Addr,
    bytes: u32,
    value: &SExpr,
    out: &mut Vec<Stmt>,
) -> Res<()> {
    let stmt = |kind| Stmt { kind, span };
    let value = transferred_set(p, value);
    if let Some(v) = &value.value {
        let ConstValue::Set(members) = v else {
            return Err(unsupported(value.span, "this set value is"));
        };
        out.push(stmt(StmtKind::StoreSetConst {
            set: dst.clone(),
            bits: large_set_bytes(members, bytes, value.span)?,
        }));
        return Ok(());
    }
    if value.is_designator() {
        let n = p.types.size(value.ty);
        if !is_set(p, value.ty) || n > bytes {
            return Err(unsupported(
                value.span,
                "assigning a set of another size is",
            ));
        }
        if volatile_access(p, value).is_some() && !shared_set(p, value) {
            return Err(unsupported(
                value.span,
                "assigning a volatile set of more than a longword is",
            ));
        }
        check_even(p, value)?;
        let src = addr_of(p, value)?;
        if n < bytes {
            // A smaller set widened (ref 3.9.3: member k is bit k of the
            // set's big-endian integer, so the smaller set's bytes are the
            // larger's last ones): its leading bytes cleared, then the
            // smaller set copied after them.  SAU8 MST_$FREE_ASID
            // 0x3C7F664..0x3C7F688 widens a 16-byte set into a 32-byte
            // frame temporary, `lea (-72,A6),A0; clr.l (A0)+` x4, then
            // `move.l (A1)+,(A3)+` x4 to -56 (`private :=
            // mst_$regions_active[asid] - [...]`).  Best effort (not
            // byte-identical): `dpc` widens into the set itself, its
            // leading bytes as a constant store ([`StmtKind::StoreSetConst`]).
            best_effort(
                value.span,
                "a set widened into a larger set (MST_$FREE_ASID 0x3C7F664 widens into a frame \
                 temporary; codegen-patterns 5.1) is",
            )?;
            out.push(stmt(StmtKind::StoreSetConst {
                set: dst.clone(),
                bits: vec![0; (bytes - n) as usize],
            }));
            let pad = (bytes - n) as i32;
            if native_set_operand(p, value) {
                for o in pad..bytes as i32 {
                    out.push(stmt(StmtKind::Store {
                        addr: dst.clone().offset_by(o),
                        value: large_set_unit(p, value, bytes, o, Width::Byte)?,
                    }));
                }
                return Ok(());
            }
            if n == 2 || n == 4 {
                // A word or longword set: one move.
                let w = if n == 2 { Width::Word } else { Width::Long };
                out.push(stmt(StmtKind::Store {
                    addr: dst.clone().offset_by(pad),
                    value: large_set_unit(p, value, bytes, pad, w)?,
                }));
                return Ok(());
            }
            out.push(stmt(StmtKind::Copy {
                dst: dst.clone().offset_by(pad),
                src,
                bytes: n,
                chars: false,
            }));
            return Ok(());
        }
        if src != *dst {
            out.push(stmt(StmtKind::Copy {
                dst: dst.clone(),
                src,
                bytes,
                chars: false,
            }));
        }
        return Ok(());
    }
    match &value.kind {
        ExprKind::SetCons(items) => {
            let (konst, run) = large_set_cons_members(items);
            if !run.is_empty() {
                best_effort(
                    value.span,
                    "a set of more than a longword built or updated in place (the image forms it in a frame \
                 temporary and copies it, MSG_$OPENI 0xE59248, MSG_$CLOSEI 0xE59454; codegen-patterns \
                 5.1) is",
                )?;
            }
            let mut run = run.into_iter();
            if konst.is_empty() {
                let first = run.next().expect("a constructor that is not constant");
                out.push(stmt(run_elem_stmt(p, dst, bytes, &first, true, true)?));
            } else {
                out.push(stmt(StmtKind::StoreSetConst {
                    set: dst.clone(),
                    bits: large_set_bytes(&konst, bytes, value.span)?,
                }));
            }
            for x in run {
                out.push(stmt(run_elem_stmt(p, dst, bytes, &x, true, false)?));
            }
            Ok(())
        }
        ExprKind::Binary {
            op: op @ (BinOp::Add | BinOp::Sub),
            lhs,
            rhs,
        } if is_set(p, value.ty)
            && (cons_like(rhs) || (*op == BinOp::Add && cons_like(lhs)))
            && (rhs.value.is_none() || lhs.value.is_none()) =>
        {
            best_effort(
                value.span,
                "a set of more than a longword built or updated in place (the image forms it in a frame \
                 temporary and copies it, MSG_$OPENI 0xE59248, MSG_$CLOSEI 0xE59454; codegen-patterns \
                 5.1) is",
            )?;
            // `x + [..]`, `[..] + x`, `x - [..]`: `x` into the set, then
            // the constructor's members set or cleared, each by its bit
            // (`bset`/`bclr #k mod 8` on its byte for a constant one, as on
            // a word set: TTY_$I_OUTPUT_BUFFER_DRAINED 0xE1B39E `bclr
            // #0,(9,A2)`; codegen-patterns 5.1).
            let (rest, cons) = if cons_like(rhs) {
                (lhs, rhs)
            } else {
                (rhs, lhs)
            };
            let (konst, run) = match (&cons.value, &cons.kind) {
                (Some(ConstValue::Set(m)), _) => (m.clone(), Vec::new()),
                (_, ExprKind::SetCons(items)) => large_set_cons_members(items),
                _ => unreachable!("a constructor or a set constant"),
            };
            large_set_bytes(&konst, bytes, cons.span)?;
            large_set_into(p, span, dst, bytes, rest, out)?;
            let add = *op == BinOp::Add;
            // A longword of the set that a constant fills: the operation on
            // the whole longword (/usr/apollo/bin/kbm 0x8762, 0x87D8, Rev
            // 8.7(127), `keys + [64..127]`: `move.l (A0)+,D1; or.l
            // D1,(A1)+; dbf` over the two longwords, from a constant).  Best
            // effort: `ori.l #-1` on each, no loop (bead
            // domain-pascal-0y0q1).  Not with the kernel's compilers: no
            // site there.
            let mut konst = konst;
            if p.compiler_revision.is_some() && add {
                for q in (0..bytes as i64 / 4).rev() {
                    let own = q * 32..(q + 1) * 32;
                    if konst.iter().filter(|k| own.contains(*k)).count() != 32 {
                        continue;
                    }
                    konst.retain(|k| !own.contains(k));
                    let ty = Scalar::unsigned(Width::Long);
                    let addr = dst.clone().offset_by(bytes as i32 - 4 * (q as i32 + 1));
                    out.push(stmt(StmtKind::Store {
                        addr: addr.clone(),
                        value: Expr::SetOp {
                            op: SetOp::Union,
                            lhs: Box::new(Expr::Load { addr, ty }),
                            rhs: Box::new(Expr::Const { value: -1, ty }),
                            ty,
                        },
                    }));
                }
            }
            for k in konst {
                out.push(stmt(StmtKind::StoreSetMember {
                    set: dst.clone(),
                    bytes,
                    elem: Expr::Const {
                        value: k,
                        ty: Scalar::signed(Width::Word),
                    },
                    value: add,
                    only: false,
                    guard: false,
                }));
            }
            for x in run {
                out.push(stmt(run_elem_stmt(p, dst, bytes, &x, add, false)?));
            }
            Ok(())
        }
        ExprKind::Binary {
            op: BinOp::Add | BinOp::Mul | BinOp::Sub,
            ..
        } if is_set(p, value.ty) => {
            best_effort(
                value.span,
                "a set of more than a longword built or updated in place (the image forms it in a frame \
                 temporary and copies it, MSG_$OPENI 0xE59248, MSG_$CLOSEI 0xE59454; codegen-patterns \
                 5.1) is",
            )?;
            for (o, w) in large_set_units(p, bytes, &[value]) {
                let v = large_set_unit(p, value, bytes, o, w)?;
                out.push(stmt(StmtKind::Store {
                    addr: dst.clone().offset_by(o),
                    value: v,
                }));
            }
            Ok(())
        }
        _ => Err(unsupported(
            value.span,
            "this value of a set of more than a longword (codegen-patterns 5.1) is",
        )),
    }
}

/// The unit of width `w` at offset `o` of the set value `e` of `bytes`
/// bytes ([`large_set_into`]): of a variable, its load; of a constant, its
/// bits; of `+`, `*`, `-`, the operation on the operands' units.  A
/// run-time constructor is refused here (it has no units in memory).
fn large_set_unit(p: &Program, e: &SExpr, bytes: u32, o: i32, w: Width) -> Res<Expr> {
    let e = transferred_set(p, e);
    let ty = Scalar::unsigned(w);
    if let Some(v) = &e.value {
        let ConstValue::Set(members) = v else {
            return Err(unsupported(e.span, "this set value is"));
        };
        let b = large_set_bytes(members, bytes, e.span)?;
        return Ok(large_set_unit_const(&b, o, w));
    }
    if e.is_designator() {
        let n = p.types.size(e.ty);
        // A smaller set's units are the larger's last ones, its leading
        // ones 0 (ref 3.9.3; widened as [`large_set_into`] widens it); a
        // unit across the boundary is refused.
        let pad = bytes as i32 - n as i32;
        if !is_set(p, e.ty) || pad < 0 || (o < pad && o + w.bytes() as i32 > pad) {
            return Err(unsupported(
                e.span,
                "a set operation on sets of other sizes is",
            ));
        }
        if o < pad {
            return Ok(Expr::Const { value: 0, ty });
        }
        if volatile_access(p, e).is_some() && !shared_set(p, e) {
            return Err(unsupported(
                e.span,
                "a volatile set of more than a longword as an operand is",
            ));
        }
        // The larger set's byte o is the native integer's byte
        // `bytes - 1 - o` ([`native_set_operand`]).
        let at = if native_set_operand(p, e) {
            bytes as i32 - 1 - o
        } else {
            check_even(p, e)?;
            o - pad
        };
        return Ok(Expr::Load {
            addr: addr_of(p, e)?.offset_by(at),
            ty,
        });
    }
    match &e.kind {
        ExprKind::Binary {
            op: op @ (BinOp::Add | BinOp::Mul | BinOp::Sub),
            lhs,
            rhs,
        } if is_set(p, e.ty) => Ok(Expr::SetOp {
            op: match op {
                BinOp::Add => SetOp::Union,
                BinOp::Mul => SetOp::Inter,
                _ => SetOp::Diff,
            },
            lhs: Box::new(large_set_unit(p, lhs, bytes, o, w)?),
            rhs: Box::new(large_set_unit(p, rhs, bytes, o, w)?),
            ty,
        }),
        _ => Err(unsupported(
            e.span,
            "this operand of an operation on sets of more than a longword (a run-time \
             constructor: no unit in memory) is",
        )),
    }
}

/// `lhs = rhs`, `lhs <> rhs` for sets of more than a longword (ref "Set
/// Operations", p. 4-176):
///
/// - against `[]`: [`Cond::SetEmpty`] (`tst.l (An)+` per longword,
///   MSG_$OPENI 0xE5920A, MSG_$CLOSEI 0xE59490);
/// - two set variables: [`Cond::Block`], as records of that size (ref
///   Table 4-1, p. 4-2) for the sizes whose `cmpm` form is catalogued
///   (codegen-patterns 7.1, "Records"; 6, 8 and multiples of 4 from 32
///   bytes);
/// - otherwise, and against a non-empty constant: the units compared one
///   by one, `and then` (best effort, not byte-identical: no site);
/// - subset `s <= t` and superset `s >= t`: each unit of `s - t` (`t - s`)
///   against 0, `and then`, as `s - t = []` for register-sized sets
///   ([`set_inclusion`]; best effort, no site).
///
/// Refused: a constant left operand of `=`/`<>`, a computed operand
/// (other than of `<=`/`>=`).
fn large_set_compare(p: &Program, e: &SExpr, rel: Rel, lhs: &SExpr, rhs: &SExpr) -> Res<Cond> {
    let (lhs, rhs) = (transferred_set(p, lhs), transferred_set(p, rhs));
    if matches!(rel, Rel::Le | Rel::Ge) {
        best_effort(
            e.span,
            "a subset or superset comparison of sets of more than a longword (no site; \
             codegen-patterns 5.1) is",
        )?;
        let (sub, sup) = if rel == Rel::Le {
            (lhs, rhs)
        } else {
            (rhs, lhs)
        };
        let bytes = p.types.size(lhs.ty).max(p.types.size(rhs.ty));
        let mut c: Option<Cond> = None;
        for (o, w) in large_set_units(p, bytes, &[sub, sup]) {
            let ty = Scalar::unsigned(w);
            let unit = Cond::Compare {
                op: Rel::Eq,
                lhs: Expr::SetOp {
                    op: SetOp::Diff,
                    lhs: Box::new(large_set_unit(p, sub, bytes, o, w)?),
                    rhs: Box::new(large_set_unit(p, sup, bytes, o, w)?),
                    ty,
                },
                rhs: Expr::Const { value: 0, ty },
            };
            c = Some(match c {
                None => unit,
                Some(prev) => Cond::AndThen(Box::new(prev), Box::new(unit)),
            });
        }
        return Ok(c.expect("a set has units"));
    }
    if !matches!(rel, Rel::Eq | Rel::Ne) {
        return Err(unsupported(e.span, "this comparison of sets is"));
    }
    // A computed set (`s * [0..15]`) against `[]`: each unit against 0,
    // `and then` for `=`, `or else` for `<>` (Reported by ../source: db's
    // disasm format_register_list, six such tests on a `set of 0..47`).
    // Best effort: the image's form is not looked at.
    let empty = |x: &SExpr| matches!(&x.value, Some(ConstValue::Set(m)) if m.is_empty());
    if lhs.value.is_none() && !lhs.is_designator() && empty(rhs) {
        best_effort(
            e.span,
            "comparing a computed set of more than a longword with `[]` (each unit against 0; \
             the image's form not looked at) is",
        )?;
        let bytes = p.types.size(lhs.ty);
        let mut c: Option<Cond> = None;
        for (o, w) in large_set_units(p, bytes, &[lhs]) {
            let ty = Scalar::unsigned(w);
            let unit = Cond::Compare {
                op: rel,
                lhs: large_set_unit(p, lhs, bytes, o, w)?,
                rhs: Expr::Const { value: 0, ty },
            };
            c = Some(match c {
                None => unit,
                Some(prev) if rel == Rel::Eq => Cond::AndThen(Box::new(prev), Box::new(unit)),
                Some(prev) => Cond::OrElse(Box::new(prev), Box::new(unit)),
            });
        }
        return Ok(c.expect("a set has units"));
    }
    if lhs.value.is_some() || !lhs.is_designator() {
        return Err(unsupported(
            e.span,
            "comparing a set of more than a longword that is not a variable (no site known, \
             codegen-patterns 5.1) is",
        ));
    }
    // Shared memory in user code: read by plain loads, as the m68k reads
    // the longwords one after the other (bead domain-pascal-1g9ly).
    let plain = |x: &SExpr| volatile_access(p, x).is_none() || shared_set(p, x);
    if !plain(lhs) || !plain(rhs) {
        return Err(unsupported(
            e.span,
            "comparing a volatile set of more than a longword is",
        ));
    }
    check_even(p, lhs)?;
    let bytes = p.types.size(lhs.ty);
    let set = addr_of(p, lhs)?;
    let wrap = |c: Cond| {
        if rel == Rel::Ne {
            Cond::Not(Box::new(c))
        } else {
            c
        }
    };
    // A volatile one by whole longwords, not by the bytes of a loop: a
    // member put for another in one longword is not to look like none.
    let volatile = volatile_access(p, lhs).is_some() || volatile_access(p, rhs).is_some();
    if !volatile && matches!(&rhs.value, Some(ConstValue::Set(m)) if m.is_empty()) {
        return Ok(wrap(Cond::SetEmpty { set, size: bytes }));
    }
    if rhs.value.is_none() {
        if !rhs.is_designator() || !is_set(p, rhs.ty) || p.types.size(rhs.ty) != bytes {
            return Err(unsupported(
                e.span,
                "comparing a set of more than a longword with a computed set or one of another \
                 size (no site known, codegen-patterns 5.1) is",
            ));
        }
        check_even(p, rhs)?;
        if !volatile && (bytes == 6 || bytes == 8 || (bytes % 4 == 0 && (32..=512).contains(&bytes))) {
            best_effort(
                e.span,
                "comparing two sets of more than a longword (as records of that size: no set \
                 site; codegen-patterns 5.1, 7.1) is",
            )?;
            return Ok(Cond::Block {
                op: rel,
                lhs: set,
                rhs: addr_of(p, rhs)?,
                size: bytes,
            });
        }
    }
    best_effort(
        e.span,
        "comparing a set of more than a longword unit by unit (no site; codegen-patterns 5.1) is",
    )?;
    let mut c: Option<Cond> = None;
    for (o, w) in large_set_units(p, bytes, &[lhs, rhs]) {
        let unit = Cond::Compare {
            op: Rel::Eq,
            lhs: Expr::Load {
                addr: set.clone().offset_by(o),
                ty: Scalar::unsigned(w),
            },
            rhs: large_set_unit(p, rhs, bytes, o, w)?,
        };
        c = Some(match c {
            None => unit,
            Some(prev) => Cond::AndThen(Box::new(prev), Box::new(unit)),
        });
    }
    Ok(wrap(c.expect("a set has units")))
}

fn sign_name(t: Scalar) -> &'static str {
    match t.sign {
        Sign::Signed => "signed",
        Sign::Unsigned => "unsigned",
    }
}

/// Whether `v` is a value of IR type `ty`.
fn fits(v: i64, ty: Scalar) -> bool {
    let bits = ty.bytes() * 8;
    if bits >= 64 {
        return ty.sign == Sign::Signed || v >= 0;
    }
    match ty.sign {
        Sign::Signed => (-(1i64 << (bits - 1))..(1i64 << (bits - 1))).contains(&v),
        Sign::Unsigned => (0..(1i64 << bits)).contains(&v),
    }
}

/// `f := e` inside `f`, anywhere in its body.
///
/// The value goes to the result register, or to the register the result
/// variable is held in (codegen-patterns 3, "Result variable"):
///
/// - as the last statement, straight to the result register (PROC1_$TST_LOCK
///   0xE148CA..0xE148E4, `move.b D1,D0` at 0xE148E0); the frame slot
///   `dpc-sema` reserves for the result variable is never touched,
///   although the frame has room for it (`link #-4`, codegen-patterns 2);
/// - before other statements, on several paths, or before a `return`: into
///   one register that holds the variable up to the epilogue, a
///   callee-saved one when a call follows (PKT_$NEXT_ID 0xE124AC `move.w
///   (0x5c,A5),D2` ... 0xE124D0 `move.w D2,D0`).  The selector decides.
///
/// Reading the result variable is not a thing of the language: the
/// function's name in an expression calls it (ref 5.8, p. 5-26,
/// `factorial(n-1)`; `dpc-sema`).  Assigning an enclosing function's
/// result from a nested routine is refused (`Cx::seq`).
fn result_assignment(
    p: &Program,
    s: &SStmt,
    value: &SExpr,
    result: Option<ResultSpec>,
) -> Res<Stmt> {
    let res = result.expect("lower_routine skips the body when the result type failed");
    let vsize = p.types.size(value.ty);
    if let Some(ConstValue::Nil) = &value.value {
        // `nil`, the pointer 0 (ref 3.13.4, p. 3-51): the selector decides
        // its form by the shape of the body (codegen-patterns 3, "`nil`
        // results"; bead domain-pascal-bdi0): `suba.l An,An` into a
        // result variable held in a register (ROUTE_$FIND_PORTP
        // 0xE15B84), `movea.l #0,A0` as the only assignment and last
        // statement (TIME_$RTE_INT 0xE163D6); the result slot cleared
        // (NET_$FIND_HANDLER 0xE5A178) is refused there.
        return Ok(Stmt {
            kind: StmtKind::SetResult(stored_const(&ConstValue::Nil, res.ty, value.span)?),
            span: s.span,
        });
    }
    if is_set(p, value.ty) {
        // A set result of one word or one longword (codegen-patterns 3,
        // "Set results"): the value as a set of the result's width, a
        // one-byte set widened (acl_$eval_acl_entries 0xE4617A's `f :=
        // prot.owner_rights`, [`set_value`]).
        return Ok(Stmt {
            kind: StmtKind::SetResult(set_value(p, value, res.ty)?),
            span: s.span,
        });
    }
    if let Some(v) = &value.value {
        return Ok(Stmt {
            kind: StmtKind::SetResult(const_of(v, res.ty, value.span)?),
            span: s.span,
        });
    }
    let v = value_of(p, value)?;
    let v = if vsize == res.ty.bytes() {
        v
    } else {
        // Widened or narrowed as for a store (`store`, [`assign_convert`]).
        let what = format!(
            "assigning a {vsize}-byte value to a {}-byte function result is",
            res.ty.bytes()
        );
        match assign_convert(p, value, v.clone(), res.ty) {
            Some(c) => c,
            None => narrow_best_effort(p, value, v, res.ty, value.span, &what)
                .unwrap_or_else(|| Err(unsupported(value.span, &what)))?,
        }
    };
    Ok(Stmt {
        kind: StmtKind::SetResult(v),
        span: s.span,
    })
}

/// Whether `r` returns a 4- or 2-byte record ([`ResultReg::Record`]).
fn is_record_result(r: &Routine) -> bool {
    r.result
        .as_ref()
        .is_some_and(|res| res.reg == ResultReg::Record)
}

/// Whether `r` returns its result through a hidden address
/// ([`ResultReg::Hidden`]: a record of more than 4 bytes).
/// Whether `stmts` assign an element or field of routine `id`'s result
/// (an assignment target whose innermost base is its result variable).
fn assigns_result_part(stmts: &[SStmt], id: RoutineId) -> bool {
    stmts.iter().any(|s| assigns_result_as(s, id, &|target, _| !matches!(target.kind, ExprKind::Result { .. })))
}

/// Whether a pointer function's result goes through its frame slot in Rev
/// 8.89: assigned an integer variable under a type transfer (gspace_$mark
/// cc.m68k 0x7D64E, `univ_ptr(next_free)`: `move.l (4,A5),(-4,A6); movea.l
/// (-4,A6),A0`; gspace32 0x7D51C, allocate_dst_rec 0x6D892).  Pointers,
/// transferred or not, and computed values take a register
/// (spos_$region_user_name 0x727A6; bead domain-pascal-c4z5h).
fn transfers_integer_result(p: &Program, stmts: &[SStmt], id: RoutineId) -> bool {
    let transfer = |target: &SExpr, value: &SExpr| {
        let ExprKind::Transfer(x) = &value.kind else {
            return false;
        };
        matches!(target.kind, ExprKind::Result { .. })
            && p.types.ordinal_range(x.ty).is_some()
            && p.types.size(x.ty) == 4
            && matches!(
                x.kind,
                ExprKind::Var { .. } | ExprKind::Field { .. } | ExprKind::Index { .. } | ExprKind::Deref(_)
            )
    };
    rev_8_89(p) && stmts.iter().any(|s| assigns_result_as(s, id, &transfer))
}

/// Whether `s` assigns routine `id`'s result, or a part of it, where
/// `test` holds of an assignment's target and value; a `with` over the
/// result counts.
fn assigns_result_as(s: &SStmt, id: RoutineId, test: &dyn Fn(&SExpr, &SExpr) -> bool) -> bool {
    fn base_is_result(e: &SExpr, id: RoutineId) -> bool {
        match &e.kind {
            ExprKind::Result { routine, .. } => *routine == id,
            ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => base_is_result(base, id),
            _ => false,
        }
    }
    let st = |s: &SStmt, id: RoutineId| assigns_result_as(s, id, test);
    match &s.kind {
        SStmtKind::Assign { target, value } => base_is_result(target, id) && test(target, value),
        SStmtKind::Labeled { stmt, .. } => st(stmt, id),
        SStmtKind::Compound(b) => b.stmts.iter().any(|x| st(x, id)),
        SStmtKind::If { then_branch, else_branch, .. } => {
            st(then_branch, id) || else_branch.as_ref().is_some_and(|x| st(x, id))
        }
        SStmtKind::Case { arms, otherwise, .. } => {
            arms.iter().any(|a| st(&a.stmt, id)) || otherwise.iter().flatten().any(|x| st(x, id))
        }
        // `with f do ...` over the result: its fields assigned in the
        // body (db's eval find_add_symbol).
        SStmtKind::With { items, body } => {
            items.iter().any(|(_, r)| base_is_result(r, id)) || st(body, id)
        }
        SStmtKind::While { body, .. } | SStmtKind::For { body, .. } => st(body, id),
        SStmtKind::Repeat { body, .. } => body.iter().any(|x| st(x, id)),
        _ => false,
    }
}

fn is_hidden_result(r: &Routine) -> bool {
    r.result
        .as_ref()
        .is_some_and(|res| res.reg == ResultReg::Hidden)
}

/// The call in `e`, if `e` is a call of a routine whose result goes
/// through a hidden address ([`ResultReg::Hidden`]).
fn hidden_call<'e>(p: &Program, e: &'e SExpr) -> Option<&'e SCall> {
    match &e.kind {
        ExprKind::Call(c) if hidden_result_ty(p, c).is_some() => Some(c),
        _ => None,
    }
}

/// The refusal of a call of a function whose result goes through a hidden
/// address ([`ResultReg::Hidden`]) used other than in the two forms the
/// image shows (codegen-patterns 3, "Record results over 4 bytes"):
/// assigned to a variable ([`Cx::hidden_call_assignment`]) and passed by
/// address ([`Arg::Call`]).  Not seen: `discard`, a comparison, a field of
/// the result, the result as a `with` record.
const HIDDEN_CALL_USE: &str = "a call of a function whose record result goes through a hidden \
     address, other than assigned to a variable or passed by address (codegen-patterns 3, \
     \"Record results over 4 bytes\"), is";

/// The best-effort note of a nested function whose result goes through a
/// hidden address and that may take its static link.  The one such
/// routine seen takes none: SAU7 FIM_FP's quiet_nan 0x3C46D3AA (`link
/// #-16`), called `move.b D5,-(SP); pea (-16,A2); pea (-20,A6); bsr.w`,
/// the result temporary's address pushed last and read at (8,A6), the
/// parameters at 0xC and 0x10, as for a routine of the unit's top level
/// (../source finding 1033).  With a link (in A1 or the caller's frame,
/// codegen-patterns 6) no site is seen; `dpc` keeps the address at
/// (8,A6), the link on no slot.
const HIDDEN_NESTED: &str = "a nested function whose record result goes through a hidden \
     address and that reaches an enclosing frame or calls a nested routine (the address \
     beside a static link not seen; SAU7 quiet_nan 0x3C46D3AA takes none; codegen-patterns 3, \
     \"Record results over 4 bytes\") is";

/// The pseudo frame offset of the `n`th result temporary of a routine
/// ([`Cx::result_temps`]) until [`assign_temps`] places it: outside any
/// frame, below the `with` temporaries' ([`WITH_TEMP_BASE`]).
const RESULT_TEMP_BASE: i32 = -0x6000_0000;

thread_local! {
    /// The frame temporaries of the routine being lowered that receive
    /// the results of calls of functions whose result goes through a
    /// hidden address, by number: their sizes.  Until [`assign_temps`]
    /// places them, each is `Addr::Frame(result_temp(n))` ([`call`]).
    static RESULT_TEMPS: std::cell::RefCell<Vec<u32>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// The next [`call`] lowered is a call statement itself, not one in
    /// its arguments: a set expression of more than a longword passed by
    /// address may be formed before it ([`FORMED_SETS`]).
    static CALL_STATEMENT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The statements forming the set temporaries of the call statement
    /// being lowered, which go right before it.
    static FORMED_SETS: std::cell::RefCell<Vec<Stmt>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// Spaced 64 KB apart, so that a field of one (`with g(...) do`,
/// [`Cx::with_stmt`]) still names its temporary ([`result_temp_index`]).
fn result_temp(n: usize) -> i32 {
    RESULT_TEMP_BASE - (n as i32) * 0x10000
}

/// A new result temporary of `bytes` bytes ([`RESULT_TEMPS`]).
fn new_result_temp(bytes: u32) -> Addr {
    RESULT_TEMPS.with(|t| {
        let mut t = t.borrow_mut();
        t.push(bytes);
        Addr::Frame(result_temp(t.len() - 1))
    })
}

/// The number of the result temporary at pseudo offset `o`, if `o` is one
/// ([`result_temp`]).
fn result_temp_index(o: i32) -> Option<usize> {
    (o < RESULT_TEMP_BASE + 0x10000 && o > RESULT_TEMP_BASE - 0x1000_0000)
        .then(|| ((i64::from(RESULT_TEMP_BASE) - i64::from(o) + 0xFFFF) / 0x10000) as usize)
}

/// `f := r` inside `f`, for a result through a hidden address
/// ([`ResultReg::Hidden`]; codegen-patterns 3, "Record results over 4
/// bytes"): a record copy into the object the first argument slot points
/// to, as into an `out` parameter's (the module-local 0xE58C3A
/// 0xE58C62..0xE58C6A `movea.l (0x8,A6),A1; move.l (-0xc,A6),(A1); move.w
/// (-0x8,A6),(0x4,A1)`; NAME_$GET_NODE_DATA_UID 0xE58A0C..0xE58A14
/// `movea.l (0x8,A6),A1; lea (A5),A0; move.l (A0)+,(A1); move.l
/// (A0)+,(0x4,A1)`; the module-local 0xE4232A 0xE42344..0xE4234E).  The
/// store is the assignment, with nothing at the epilogue: no image
/// caller reads a register after such a call, and the callees leave D0
/// and A0 as their body left them, so an assignment may come anywhere and
/// more than once (ACL_$DEFAULT_ACL 0xE4787E assigns on three paths).
///
/// Only a record variable is accepted as the value (all the sites), or a
/// string constant; a function's result (`f := g(x)`) is
/// [`Cx::hidden_call_assignment`]'s.
fn hidden_result_assignment(p: &Program, r: &Routine, s: &SStmt, value: &SExpr) -> Res<Stmt> {
    let res = r.result.as_ref().expect("a function");
    let var = res
        .var
        .expect("a function with a body has a result variable");
    // A string constant of an array of char's length: copied from its cell
    // in the code (Reported by ../source: db's dst `yes_or_no :=
    // 'yes'`, a 3-byte `string3_t` result).  Best effort: the copy's form
    // there is not seen.
    if let (Some(ConstValue::Str(text)), ByteCopy::Chars) = (&value.value, byte_copy(p, res.ty)) {
        let bytes = p.types.size(res.ty);
        if text.len() as u32 == bytes {
            best_effort(
                value.span,
                "a string constant assigned to an array function result through the hidden \
                 address (the copy's form not seen) is",
            )?;
            return Ok(Stmt {
                kind: StmtKind::Copy {
                    dst: var_addr(p, var, s.span)?,
                    // The cell padded to a word (cells are laid out in
                    // words).
                    src: Addr::Const(PoolConst {
                        bytes: {
                            let mut b = text.clone();
                            if b.len() % 2 != 0 {
                                b.push(0);
                            }
                            b
                        },
                        key: res.ty.0,
                        symbol: None,
                        text: None,
                    }),
                    bytes,
                    chars: true,
                },
                span: s.span,
            });
        }
    }
    // A shorter one, or a character, with blanks to the array's end, as to
    // any array (Reported by ../source: /sys/dm/dm line_num_to_asc 0x2E306
    // fills its 7 characters with blanks through the result's address,
    // `moveq #6,D2; move.b D0,(A0)+; dbf`; bead domain-pascal-99xwk).
    let short = match &value.value {
        Some(ConstValue::Str(text)) => Some(text.clone()),
        Some(ConstValue::Char(c)) => Some(vec![*c]),
        _ => None,
    };
    if let (Some(text), ByteCopy::Chars) = (short, byte_copy(p, res.ty)) {
        let bytes = p.types.size(res.ty);
        if (text.len() as u32) < bytes {
            return Ok(string_copy(var_addr(p, var, s.span)?, res.ty, &text, bytes, s.span));
        }
    }
    if !value.is_designator() || value.value.is_some() {
        return Err(unsupported(
            value.span,
            "a record function result assigned other than a record variable (a function's \
             result: no site seen, codegen-patterns 3, \"Record results over 4 bytes\") is",
        ));
    }
    let bytes = p.types.size(res.ty);
    if p.types.size(value.ty) != bytes {
        return Err(unsupported(
            value.span,
            "assigning a record of another size to a record function result is",
        ));
    }
    if volatile_access(p, value).is_some() || p.types.has_volatile_part(value.ty) {
        return Err(unsupported(
            value.span,
            "a record function result assigned from a volatile or device record (ref              3.15.1-3.15.3) is",
        ));
    }
    // An array of char goes byte by byte, as an assignment of one does
    // ([`byte_copy`]): reported, not the kernel, SR10.2 /lib/dblib's
    // convert_name (0x10510 `moveq #31,D2; move.b (A1)+,(A2)+; dbf` for its
    // 32-character result; bead domain-pascal-15kt).
    let chars = byte_copy(p, res.ty) == ByteCopy::Chars && byte_copy(p, value.ty) == ByteCopy::Chars;
    if !chars {
        check_even(p, value)?;
    }
    Ok(Stmt {
        kind: StmtKind::Copy {
            dst: var_addr(p, var, s.span)?,
            src: addr_of(p, value)?,
            bytes,
            chars,
        },
        span: s.span,
    })
}

/// `f := r` inside `f`, for a 4-byte record result ([`ResultReg::Record`];
/// codegen-patterns 3, "Record results").  The result variable is a frame
/// object, as a `status_$t` local is ([`scalar_locals`]): the record is
/// copied into the result variable's slot, which is then loaded into the
/// result register, `move.l (-8,A6),(-0x10,A6); move.l (-0x10,A6),D0`
/// (PEB_$GET_STATUS 0xE5AE52, `link #-0x10`, the slot below the locals;
/// VOLX_$SHUTDOWN 0xE6B5B2 `move.l (-12,A6),(-16,A6); move.l
/// (-16,A6),D0`), where a final `f := local` of a scalar result reads the
/// local itself (`tools/resultsurvey.py list frame`: the other 16
/// functions of that class).  Both sites' C (`peb/get_status.c`,
/// `volx/shutdown.c`) returns `status_$t`; that their Pascal did is not
/// known.  So: a [`StmtKind::Store`] into the slot and a
/// [`StmtKind::SetResult`] of the slot, which [`record_result_once`]
/// keeps to the last statement of the body.
///
/// Only a record in memory is accepted: a function's result (`f :=
/// g(x)`; a pointer function's A0 is stored and left in A0, MST_$MAPS
/// 0xE439C8, but no record site is known) and a parameter passed by
/// value (the selector may hold it in a register) are refused.
fn record_result_assignment(p: &Program, r: &Routine, s: &SStmt, value: &SExpr) -> Res<Vec<Stmt>> {
    let res = r.result.as_ref().expect("a function");
    let slot = res
        .var
        .and_then(|v| match p.var(v).storage {
            dpc_sema::Storage::Frame { offset } => Some(offset),
            _ => None,
        })
        .ok_or_else(|| unsupported(r.span, "a record result without a frame slot is"))?;
    if let Some(c) = value.value.as_ref().filter(|_| p.types.size(value.ty) == 4) {
        // A constant (`f := status_$t(integer32(status_$...))`): stored
        // into the result slot as a longword, which is loaded at the end,
        // MST_$ALLOC_TABLE_PAGE 0xE43F72 `move.l #0x4000e,(-0xc,A6); bra`
        // to the epilogue.
        let ty = scalar_of_type(&p.types, res.ty, Width::Long);
        return Ok(vec![
            Stmt {
                kind: StmtKind::Store {
                    addr: Addr::Frame(slot),
                    value: const_of(c, ty, value.span)?,
                },
                span: s.span,
            },
            Stmt {
                kind: StmtKind::SetResult(Expr::Load {
                    addr: Addr::Frame(slot),
                    ty,
                }),
                span: s.span,
            },
        ]);
    }
    if !value.is_designator() || value.value.is_some() {
        if value.value.is_some() || p.types.size(value.ty) != 4 {
            return Err(unsupported(
                value.span,
                "a record function result assigned other than a record variable (a function's \
                 result: no site seen, codegen-patterns 3, \"Record results\") is",
            ));
        }
        // A type transfer of a constant (`status_$t(integer32(k))`) is
        // the constant's form above.  Best effort (not byte-identical)
        // otherwise, a function's result or a type transfer of a computed
        // longword (`f := g(x)`): no site; the value stored into the
        // result slot as a longword, as a constant is
        // (MST_$ALLOC_TABLE_PAGE 0xE43F72), and the slot loaded at the
        // end.
        let v = value_of(p, value)?;
        if !matches!(v, Expr::Const { .. }) {
            best_effort(
                value.span,
                "a record function result assigned other than a record variable or a \
                 constant (a function's result: no site seen, codegen-patterns 3, \"Record \
                 results\") is",
            )?;
        }
        let ty = v.ty();
        return Ok(vec![
            Stmt {
                kind: StmtKind::Store {
                    addr: Addr::Frame(slot),
                    value: v,
                },
                span: s.span,
            },
            Stmt {
                kind: StmtKind::SetResult(Expr::Load {
                    addr: Addr::Frame(slot),
                    ty,
                }),
                span: s.span,
            },
        ]);
    }
    if p.types.size(value.ty) != p.types.size(res.ty) {
        return Err(unsupported(
            value.span,
            "assigning a record of another size to a record function result is",
        ));
    }
    if volatile_access(p, value).is_some() || p.types.has_volatile_part(value.ty) {
        return Err(unsupported(
            value.span,
            "a record function result assigned from a volatile or device record (ref \
             3.15.1-3.15.3) is",
        ));
    }
    let v = value_of(p, value)?;
    if matches!(&v, Expr::Load { addr: Addr::Frame(o), .. } if *o > 0) {
        best_effort(
            value.span,
            "a record function result assigned from a parameter passed by value (memory to \
             memory in /lib/gprlib gpr_status, 0x13122) is",
        )?;
    }
    let ty = v.ty();
    Ok(vec![
        Stmt {
            kind: StmtKind::Store {
                addr: Addr::Frame(slot),
                value: v,
            },
            span: s.span,
        },
        Stmt {
            kind: StmtKind::SetResult(Expr::Load {
                addr: Addr::Frame(slot),
                ty,
            }),
            span: s.span,
        },
    ])
}

/// Whether a function returning a 4-byte record assigns its result once, as
/// the last statement of its body, with no `return` before it: the form of
/// the two sites of [`record_result_assignment`], which store into the
/// result slot and load it right before the epilogue.  Otherwise every
/// assignment stores the slot, which is loaded at the end and at each
/// `return` ([`lower_body`]).
fn record_result_once(body: &[Stmt]) -> bool {
    let mut sets = 0;
    let mut returns = false;
    crate::visit_stmts(body, &mut |s| match s.kind {
        StmtKind::SetResult(_) => sets += 1,
        StmtKind::Return => returns = true,
        _ => {}
    });
    let last = matches!(body.last().map(|s| &s.kind), Some(StmtKind::SetResult(_)));
    sets == 1 && last && !returns
}

/// The best-effort note of a result held in its slot ([`record_result_once`])
/// where the place of its load is not seen: at a `return`, or with a nested
/// routine assigning it.  One load after the arms is /lib/gprlib text.pas
/// gpr_status 0x13128.
fn record_result_note(body: &[Stmt], span: Span, nested: bool) -> Res<()> {
    let mut returns = false;
    crate::visit_stmts(body, &mut |s| returns |= matches!(s.kind, StmtKind::Return));
    if returns || nested {
        best_effort(
            span,
            "a record function result in a function with a `return`, or assigned by a nested \
             routine (where the result slot is loaded is not seen, codegen-patterns 3, \"Record \
             results\") is",
        )?;
    }
    Ok(())
}

/// The copy of `bytes` bytes a best-effort assignment makes where which
/// copy the original made is not seen (bead domain-pascal-5kgg): byte by
/// byte (no alignment needed; the selector's `move.b` `dbf` loop, any
/// size up to 0x8000), else by longwords (the even-address checks then
/// apply).
fn best_effort_chars(bytes: u32) -> bool {
    (1..=0x8000).contains(&bytes)
}

/// `d := e` for a scalar designator `d` (ref "Assignment", p. 4-25).
///
/// A constant value takes the designator's type (the checker has made
/// sure it fits); an integer of another size is widened or narrowed
/// ([`assign_convert`]).
fn store(p: &Program, s: &SStmt, target: &SExpr, value: &SExpr) -> Res<Stmt> {
    if let Some((array, bytes, index, lo)) = bit_element(p, target)? {
        // `true` or `false`: the bit set or cleared through a mask
        // (codegen-patterns 5.2, "Packed arrays of booleans").  A computed
        // value is merged under a mask whose bit number the image keeps
        // in a frame byte (ACL_$INHERIT_SUBSYS 0xE4914C..0xE49182,
        // ACL_$OVERRIDE_LOCAL_LOCKSMITH 0xE4928C..0xE492BC), not modelled.
        let Some(ConstValue::Bool(b)) = &value.value else {
            // Best effort (not byte-identical): `if v then a[i] := true
            // else a[i] := false`, each part the constant's `bset`/`bclr`.
            best_effort(
                value.span,
                "storing a value other than the constant `true` or `false` into an element of \
                 a packed array of booleans (the bit number kept in a frame byte, \
                 codegen-patterns 5.2) is",
            )?;
            let cond = cond_of(p, value)?;
            let part = |value: bool| Stmt {
                kind: StmtKind::StoreBitElem {
                    array: array.clone(),
                    bytes,
                    index: index.clone(),
                    lo,
                    value,
                },
                span: s.span,
            };
            return Ok(Stmt {
                kind: StmtKind::If {
                    cond,
                    then_: vec![part(true)],
                    else_: vec![part(false)],
                },
                span: s.span,
            });
        };
        return Ok(Stmt {
            kind: StmtKind::StoreBitElem {
                array,
                bytes,
                index,
                lo,
                value: *b,
            },
            span: s.span,
        });
    }
    if let Some((addr, field)) = bit_field(p, target)? {
        return store_bits(p, s, target, value, addr, field);
    }
    if is_set(p, target.ty) && p.types.size(target.ty) > 4 {
        // Sets of more than a longword are built and combined in frame
        // temporaries: `clr.l (A0)+` per longword, the member's byte
        // `bset`, `dbf` loops of `not.l`/`and.l` through `(An)+`, then a
        // copy (MSG_$CLOSEI 0xE59454..0xE5948C; MSG_$OPENI 0xE59248..
        // 0xE5926E; codegen-patterns 5.1).
        return Err(unsupported(
            s.span,
            "an assignment to a set of more than a longword (frame temporaries and `dbf` \
             loops, codegen-patterns 5.1) is",
        ));
    }
    let ty = scalar_of(p, target)?;
    let addr = access_of(p, target, false)?;
    let value = if let Some(v) = &value.value {
        stored_const(v, ty, value.span)?
    } else if is_set(p, target.ty) {
        // A set expression takes the target's size (its constructors have
        // their own, ref 3.9.3).
        if ty.width == Width::Byte
            && p.types.size(value.ty) == 2
            && !matches!(value.kind, ExprKind::SetCons(_) | ExprKind::Binary { .. })
        {
            byte_set_narrow(p, value)?
        } else {
            set_value(p, value, ty)?
        }
    } else {
        let v = value_of(p, value)?;
        if v.ty().width != ty.width {
            // Widened or narrowed as an integer (ref 4.3.1, p. 4-5;
            // [`assign_convert`]); the further narrowings of an assignment
            // ([`store_narrow`]).
            let (vb, tb) = (v.ty().bytes(), ty.bytes());
            // In a module's routines (`--program-forms`), 8.7(10)'s 32-bit
            // `x +- k` stored back into `x` stays a word operation (wbak
            // setup_block_header, next_entry `addi.w #14,(0xd58,A5)` for
            // `bkcom.used := bkcom.used + sizeof(block_hdr_t)`, against
            // allocate_entry 0xC222 `n := cont_len + 12` widened and the
            // programs' in-place sums, rwmt 0x9B52; Reported by ../source).
            let in_place = !p.is_program
                && widened_8710(p, &v)
                && matches!(&v, Expr::Binary { lhs, rhs, .. }
                    if [lhs, rhs].iter().any(|x| matches!(&***x,
                        Expr::Convert { value: l, .. }
                            if matches!(&**l, Expr::Load { addr: a, .. } if *a == addr))));
            let narrowed = if in_place {
                narrow(&v, ty)
            } else if let Some(n) = word_step(&v, ty, &addr) {
                // The kernel's widened sum ([`word_step`]).
                let wide = p.compiler_revision.as_deref() != Some("8.7.127")
                    && matches!(addr, Addr::Frame(_))
                    && through_pointer(&n);
                Some(if wide {
                    Expr::Convert {
                        value: Box::new(v.clone()),
                        ty,
                        in_place: false,
                    }
                } else {
                    n
                })
            } else {
                None
            };
            match narrowed.or_else(|| assign_convert(p, value, v.clone(), ty)) {
                Some(c) => c,
                None => match store_narrow(p, value, v.clone(), ty) {
                    Some(Ok(c)) => c,
                    Some(Err(why)) => narrow_best_effort(p, value, v, ty, value.span, &why)
                        .unwrap_or_else(|| Err(unsupported(value.span, &why)))?,
                    None => {
                        let what = format!("assigning a {vb}-byte value to a {tb}-byte object is");
                        narrow_best_effort(p, value, v, ty, value.span, &what)
                            .unwrap_or_else(|| Err(unsupported(value.span, &what)))?
                    }
                },
            }
        } else {
            v
        }
    };
    Ok(Stmt {
        kind: StmtKind::Store { addr, value },
        span: s.span,
    })
}

/// [`narrow`], and a longword variable as its low word, read in place: a
/// longword expression of variables and constants used as a word is
/// computed in words, also its products (`muls.w`, no M$ARITH call) and
/// left shifts.
///
/// Reported by domain-c: DOMAIN C 6.9 cc.a88k 0x25C114 `move.w n+2,D0;
/// lsl.w #2,D0; move.w D0,-(SP)` for `take(n * 4)`, 0x25C1AC `muls.w` for
/// `n * m * 4`, 0x25CC88 `addq.w #1; lsl.w #2`, 0x22CB1A a word plus
/// `lsl.w #5`.  The kernel: XNS_IDP_$OS_SEND 0xE18302 `add.w (54,A3),D1`,
/// RING_$SEND_OS 0xE77D5C `add.w (30,A0),D5`, DISK_IO 0xE3D8EA `and.w
/// (42,A3),D0` (codegen-patterns 8; bead domain-pascal-1uj8).  With a
/// right shift in it the whole stays a longword (DBUF_$INIT 0xE3ABE8
/// `lsr.l #8; lsr.l #2; lsl.l #4; move.w D0`): [`narrow`]'s `None`.  So
/// does one with a mask no `moveq` loads: 0xE4F25E `move.l (10,A0),D1;
/// andi.l #1023,D1; move.w D1,-(SP)`, /lib/gprlib gpr_dn600_clear `andi.l
/// #255; addi.l #16#F100`, against AREA_$FREE_SLOT_SEGMENTS 0xE0833C
/// `and.w (12,A4),D6` with a small one.
fn narrow_low(e: &Expr, ty: Scalar) -> Option<Expr> {
    match e {
        Expr::Binary {
            op: IrBinOp::And,
            lhs,
            rhs,
            ..
        } if [lhs, rhs].iter().any(|x| {
            matches!(***x, Expr::Const { value, .. } if !(-128..=127).contains(&value))
        }) =>
        {
            narrow(e, ty)
        }
        Expr::Binary {
            op:
                op @ (IrBinOp::Add
                | IrBinOp::Sub
                | IrBinOp::Mul
                | IrBinOp::And
                | IrBinOp::Or
                | IrBinOp::Xor),
            lhs,
            rhs,
            ..
        } if ty.width == Width::Word => narrow(e, ty).or_else(|| {
            Some(Expr::Binary {
                op: *op,
                lhs: Box::new(narrow_low(lhs, ty)?),
                rhs: Box::new(narrow_low(rhs, ty)?),
                ty,
            })
        }),
        Expr::Binary {
            op: IrBinOp::Shl,
            lhs,
            rhs,
            ..
        } if ty.width == Width::Word
            && !matches!(**rhs, Expr::Const { value, .. } if value > 15) =>
        {
            Some(Expr::Binary {
                op: IrBinOp::Shl,
                lhs: Box::new(narrow_low(lhs, ty)?),
                rhs: rhs.clone(),
                ty,
            })
        }
        Expr::Unary {
            op: op @ (IrUnOp::Neg | IrUnOp::Not),
            operand,
            ..
        } if ty.width == Width::Word => Some(Expr::Unary {
            op: *op,
            operand: Box::new(narrow_low(operand, ty)?),
            ty,
        }),
        // The same bits read with another sign.
        Expr::Convert { value, ty: t, .. }
            if value.ty().width == t.width
                && t.width == Width::Long
                && matches!(&**value, Expr::Binary { .. } | Expr::Load { .. }) =>
        {
            narrow_low(value, ty)
        }
        Expr::Load { addr, ty: t }
            if t.width == Width::Long
                && !t.pointer
                && ty.width == Width::Word
                && !matches!(addr, Addr::Volatile { .. }) =>
        {
            Some(Expr::Convert {
                value: Box::new(e.clone()),
                ty,
                in_place: true,
            })
        }
        _ => narrow(e, ty),
    }
}

/// Whether a sum of [`word_step`] reads its longword through a pointer.
fn through_pointer(e: &Expr) -> bool {
    matches!(e, Expr::Binary { lhs, rhs, .. }
        if [lhs, rhs].iter().any(|x| matches!(&***x, Expr::Convert { value, .. }
            if matches!(&**value, Expr::Load { addr: Addr::Indirect { .. }, .. }))))
}

/// `w := w + l` and `w := w - l`, `w` the word at `at` and `l` a longword
/// variable: the word itself updated by `l`'s low word (Reported by
/// ../source: /lib/gprlib draw gpr_$$wide_line 0xA99E `move.w (-30,A6),D6;
/// add.w D6,(54,A0)` for `vector_error := vector_error + major`; gap 141,
/// bead domain-pascal-qx0e; /com/wbak next_entry, restore_object_data).  Not a
/// local with a longword read through a pointer in the kernel: MAC_OS_$SEND
/// 0xE0B650 `move.w (-62,A6),D0; ext.l D0; add.l (A1),D0; move.w
/// D0,(-62,A6)`, the only widened sum of this kind in the SAU2, SAU3 and SAU7
/// kernels and /lib; /lib/gprlib clear_rect has the low word there too.
/// What divides the two is not known.
fn word_step(v: &Expr, ty: Scalar, at: &Addr) -> Option<Expr> {
    let Expr::Binary {
        op: op @ (IrBinOp::Add | IrBinOp::Sub),
        lhs,
        rhs,
        ..
    } = v
    else {
        return None;
    };
    let word = |e: &Expr| {
        matches!(e, Expr::Convert { value, .. }
            if matches!(&**value, Expr::Load { addr, ty: t }
                if addr == at && t.width == ty.width))
    };
    let long = |e: &Expr| {
        matches!(e, Expr::Load { addr, ty: t }
            if t.width == Width::Long && !matches!(addr, Addr::Volatile { .. }))
    };
    let low = |e: &Expr| Expr::Convert {
        value: Box::new(e.clone()),
        ty,
        in_place: true,
    };
    let (lhs, rhs) = match (&**lhs, &**rhs) {
        _ if ty.width != Width::Word => return None,
        (w, l) if word(w) && long(l) => (narrow(w, ty)?, low(l)),
        (l, w) if *op == IrBinOp::Add && word(w) && long(l) => (low(l), narrow(w, ty)?),
        _ => return None,
    };
    Some(Expr::Binary {
        op: *op,
        lhs: Box::new(lhs),
        rhs: Box::new(rhs),
        ty,
    })
}

/// The argument of `chr` when it is a sum or a difference: formed in the
/// byte `ty`, each operand by its low byte (DIR_$ 0xE4E126 `addi.b #32,D0`,
/// TTY_$I_ECHO_CHAR 0xE1B422 `moveq #64,D0; add.b D2,D0`, 0xE54012
/// `addi.b #48,D0` on a shifted word, VFMT_ 0xE6A8C4 `jsr
/// M$OIU$WLW; addq.w #8,SP; addi.b #48,D0`).  Rev 8.89 forms a sum with a `div` or `mod` in
/// words (cc.m68k 0x053298 `addi.w #48,D0`, 0x0734E6 after the call); the
/// 8.7(10) programs in longwords ([`binary`]; rwmt rw_prompt 0x8B86).
fn chr_sum(p: &Program, v: &Expr, ty: Scalar) -> Option<Expr> {
    fn divides(e: &Expr) -> bool {
        match e {
            Expr::Binary { op: IrBinOp::Div | IrBinOp::Mod, .. } => true,
            Expr::Binary { op: IrBinOp::Add | IrBinOp::Sub, lhs, rhs, .. } => divides(lhs) || divides(rhs),
            Expr::Convert { value, .. } => divides(value),
            _ => false,
        }
    }
    fn low(e: &Expr, ty: Scalar) -> Expr {
        match e {
            Expr::Binary {
                op: op @ (IrBinOp::Add | IrBinOp::Sub),
                lhs,
                rhs,
                ..
            } => Expr::Binary {
                op: *op,
                lhs: Box::new(low(lhs, ty)),
                rhs: Box::new(low(rhs, ty)),
                ty,
            },
            Expr::Convert { value, ty: t, .. } if value.ty().bytes() <= t.bytes() => low(value, ty),
            _ if e.ty().bytes() == 1 => convert(e.clone(), ty),
            _ => narrow(e, ty).unwrap_or_else(|| convert(e.clone(), ty)),
        }
    }
    if !matches!(v, Expr::Binary { op: IrBinOp::Add | IrBinOp::Sub, .. }) {
        return None;
    }
    match p.compiler_revision.as_deref() {
        Some("8.89") if divides(v) => {
            let word = narrow(v, Scalar::signed(Width::Word))?;
            Some(convert(word, ty))
        }
        Some("8.7.10") if p.is_program => None,
        _ => Some(low(v, ty)),
    }
}

/// `e`, wider than `ty`, computed at `ty`'s width when that gives the
/// same low bytes: integer `+`, `-`, `*`, `&`, `!`, `xor`, `lshft`, `-x`,
/// `~x` (arithmetic modulo 2^bits), operands narrowed in turn, widening
/// conversions of operands already of `ty`'s width dropped, constants
/// truncated.  Ref 4.3.1, p. 4-5: "the compiler tries to avoid the extra
/// code produced by data expansion".  Image: LOG_$READ's worker 0xE177C4
/// `move.w #0x400,D3; sub.w D0,D3; move.w D3,(A0)` stores `16#400 -
/// offset`, `offset` a `0..65535` word whose expression is integer32, as
/// a word subtraction.  A longword `div`/`mod` is kept as it is, inside a
/// narrowing [`Expr::Convert`] (to a word only), for the selector.  `None`
/// when a part cannot be narrowed (a load of a wider object, a right
/// shift, a call).
fn narrow(e: &Expr, ty: Scalar) -> Option<Expr> {
    match e {
        // A mask written as a positive 16#FF80..16#FFFF keeps that value,
        // as an unsigned word: `moveq` loads a written `~16#40`, not
        // 16#FF9F (the selector's `and`; gprlib gap 98, bead
        // domain-pascal-l3c2).
        Expr::Binary {
            op: IrBinOp::And,
            lhs,
            rhs,
            ty: t,
        } if ty.width == Width::Word
            && ty.is_signed()
            && t.width == Width::Long
            && matches!(**rhs, Expr::Const { value, .. } if (0xff80..=0xffff).contains(&value)) =>
        {
            Some(Expr::Binary {
                op: IrBinOp::And,
                lhs: Box::new(narrow(lhs, ty)?),
                rhs: Box::new(narrow(rhs, Scalar::unsigned(Width::Word))?),
                ty,
            })
        }
        Expr::Const { value, .. } if ty.bytes() >= 8 => Some(Expr::Const { value: *value, ty }),
        Expr::Const { value, .. } => {
            let bits = ty.bytes() * 8;
            let mask = (1i64 << bits) - 1;
            let mut v = value & mask;
            if ty.is_signed() && v >= 1i64 << (bits - 1) {
                v -= 1i64 << bits;
            }
            Some(Expr::Const { value: v, ty })
        }
        // `abs` is not arithmetic modulo 2^bits (the low word of `abs` of a
        // longword in 32768..65535 is not `abs` of its low word): only the
        // `abs` of a word sum, difference or product that [`convert`]
        // widened (its same-type mark) is taken back to the word (the
        // only width [`convert`] widens it from), where the operation's
        // Pascal type was (TPAD_$DATA 0xE69624..0xE69638,
        // SMD_$BLT 0xE6EDA2: word `muls.w`/`sub.w` under a word `abs`).
        // Any other `abs` is computed at its width and its low bytes
        // used ([`assign_convert`]).
        Expr::Convert { value, ty: t, .. }
            if value.ty() == *t
                && ty.width == Width::Word
                && matches!(
                    &**value,
                    Expr::Unary {
                        op: IrUnOp::Abs,
                        ..
                    }
                ) =>
        {
            let Expr::Unary { operand, .. } = &**value else {
                unreachable!()
            };
            Some(Expr::Unary {
                op: IrUnOp::Abs,
                operand: Box::new(narrow(operand, ty)?),
                ty,
            })
        }
        // A value read with another sign ([`reinterpret`], as a shift's
        // result): the same bits.
        Expr::Convert { value, ty: t, .. } if value.ty().width == t.width => narrow(value, ty),
        Expr::Convert { value, .. } if value.ty().width == ty.width => Some(convert(
            (**value).clone(),
            Scalar {
                width: ty.width,
                ..value.ty()
            },
        )),
        // A byte widened to a longword, used as a word: the byte widened
        // to a word (the same low word).
        Expr::Convert { value, ty: t, .. }
            if value.ty().bytes() < ty.bytes() && ty.bytes() < t.bytes() =>
        {
            Some(convert((**value).clone(), ty))
        }
        // A one-byte integer's `lshft` (shifted as a word, [`builtin_value`]),
        // widened to a longword and used as a byte: shifted at the byte's
        // width, the same low byte (swtlib's deslib cipher_function
        // 0x1ED24..0x1ED2E `move.b (-13,A6),D1; lsl.b #5,D1; or.b D1,D0;
        // move.b D0,(A1)+` for `b[1] := rshft(x.b[1], 3) ! lshft(x.b[4],
        // 5)`, packed arrays of `0..255`).
        Expr::Convert { value, ty: t, .. }
            if ty.width == Width::Byte
                && t.width == Width::Long
                && matches!(&**value, Expr::Binary { op: IrBinOp::Shl, ty: w, .. }
                    if w.width == Width::Word) =>
        {
            narrow(value, ty)
        }
        // A word variable widened to a longword, used as a byte: its low
        // byte, read as [`store_narrow`] reads a narrowed variable
        // (AST_$TOUCH_AREA SAU4 0xF803D74 `add.b D6,D0` for `seg_offset :=
        // i + page - 1` of `integer`/`0..65535` words into a byte; ../source
        // finding 760).
        Expr::Convert { value, ty: t, .. }
            if matches!(**value, Expr::Load { .. })
                && value.ty().bytes() == 2 * ty.bytes()
                && t.bytes() > value.ty().bytes() =>
        {
            Some(Expr::Convert {
                value: value.clone(),
                ty,
                in_place: true,
            })
        }
        // A product used as a byte: by a power of two it is shifted at the
        // byte's width (the selector's `lsl.b`; SAU4 FLP_ 0xF845D06 for
        // `vol.sec_per_track * 4 - 1` into a byte); otherwise, as the
        // 68000 multiplies words only, computed at the word's width and
        // its low byte taken, the same low byte (no site).
        Expr::Binary {
            op: IrBinOp::Mul,
            lhs,
            rhs,
            ..
        } if ty.width == Width::Byte
            && ![lhs, rhs].iter().any(|x| {
                matches!(***x, Expr::Const { value, .. }
                    if value > 0 && (value as u64).is_power_of_two())
            }) =>
        {
            Some(Expr::Convert {
                value: Box::new(narrow(
                    e,
                    Scalar {
                        width: Width::Word,
                        ..ty
                    },
                )?),
                ty,
                in_place: false,
            })
        }
        Expr::Binary {
            op: op @ (IrBinOp::Add | IrBinOp::Sub | IrBinOp::Mul | IrBinOp::And | IrBinOp::Or),
            lhs,
            rhs,
            ..
        }
        | Expr::Binary {
            op: op @ IrBinOp::Xor,
            lhs,
            rhs,
            ..
        } => Some(Expr::Binary {
            op: *op,
            lhs: Box::new(narrow(lhs, ty)?),
            rhs: Box::new(narrow(rhs, ty)?),
            ty,
        }),
        Expr::Binary {
            op: IrBinOp::Shl,
            lhs,
            rhs,
            ..
        } => Some(Expr::Binary {
            op: IrBinOp::Shl,
            lhs: Box::new(narrow(lhs, ty)?),
            rhs: rhs.clone(),
            ty,
        }),
        // A logical right shift of an unsigned word (or byte) widened with
        // zeros (`rshft` of a `0..65535` value, [`builtin_value`]) stored
        // as a word: the same low word as the word shifted, so shifted at
        // the word's width: module-local 0xE07386 `move.w D0w,D4w; lsr.w
        // #3,D4w` (`seg_group := rshft(seg_idx, 3)`, both `0..65535`);
        // module-local 0xE085E8..0xE085F2 `move.w (-0xa6,A6),D3w; lsr.w
        // #3,D3w; move.w (-0xa4,A6),D4w; lsr.w #3,D4w` (into `integer`s);
        // VTOC_$GET_UID 0xE3922A and module-local 0xE3845A `lsr.w
        // #2` (bead domain-pascal-4rfc).  Only that operand: a wider
        // value's high bits would be shifted in.
        Expr::Binary {
            op: IrBinOp::Shr,
            lhs,
            rhs,
            ..
        } if matches!(&**lhs, Expr::Convert { value, ty: t, .. }
            if value.ty().bytes() <= ty.bytes()
                && value.ty().sign == Sign::Unsigned
                && !value.ty().pointer
                && t.width == Width::Long) =>
        {
            Some(Expr::Binary {
                op: IrBinOp::Shr,
                lhs: Box::new(narrow(lhs, ty)?),
                rhs: rhs.clone(),
                ty,
            })
        }
        Expr::Unary {
            op: IrUnOp::Abs, ..
        } => None,
        Expr::Unary { op, operand, .. } => Some(Expr::Unary {
            op: *op,
            operand: Box::new(narrow(operand, ty)?),
            ty,
        }),
        // A longword `div`/`mod` stored into a word: divided in 32 bits and
        // the low word used (codegen-patterns 8: 0xE10CAE `divs.w #250` on a
        // longword difference passed as a word; PMAP_$PURIFIER_L 0xE13AFC
        // `divu.w #50` stored with `move.w`; 0xE39C2E `move.w D0,D1` after
        // `M$DIS$LLL`).  The selector decides the instructions.
        Expr::Binary {
            op: IrBinOp::Div | IrBinOp::Mod,
            ..
        } if ty.width == Width::Word => Some(Expr::Convert {
            value: Box::new(e.clone()),
            ty,
            in_place: false,
        }),
        _ => None,
    }
}

/// `v`, the value of the integer expression `e`, converted to the integer
/// type `ty` of an assignment's target, a value parameter or a function
/// result (bead domain-pascal-8td; codegen-patterns 8, "Narrowing and
/// widening").  The reference sets no range check: "Currently, Domain
/// Pascal does not support subrange checking" (3.8, p. 3-14) and "Domain
/// Pascal does not detect an overflow or underflow on integer arithmetic"
/// (Appendix D, ISO 6.7.2.2, p. D-4); "you may pass an integer argument
/// that is outside the corresponding parameter's declared subrange"
/// (ISO 6.4.6, p. D-3).  The target keeps the low bytes (not stated by
/// the reference: reference-clarifications 41).
///
/// - Wider: widened by the value's sign ([`convert`]).
/// - Narrower, computable at the narrow width ([`narrow`]): so computed.
/// - Narrower, otherwise, by one step (a longword to a word, a word to a
///   byte; `None` for a longword to a byte, not catalogued):
///   - a variable, a parameter or a field of one: its low bytes read in
///     place, a [`Expr::Convert`] of the load that the selector reads at
///     the narrow width, in memory at the higher address (big-endian;
///     APP_$DEMUX 0xE00AF6 `move.w (0x1a,A0),(-0x14,A6)` for a longword
///     field at 0x18; MMAP_$FREE_PAGES 0xE0CF2C `move.w (-0x12,A6),...`
///     for a longword local at -0x14; PACCT_$LOG 0xE5AB26 `move.b
///     (1,A0),(-0x18e,A6)` for a word `in` parameter) or in its register
///     (LOG_$ADD 0xE1775E `move.w D5,-(SP)`, a longword held in D5; SOCK
///     0xE15ECE `move.b D4,(0x1b,A2)`, a word held in D4).  An array
///     element, a pointer's target or a `with` record (AST_$TOUCH 0xE0350E
///     and AST_$TOUCH_AREA 0xE039FC load an element's longword through a
///     pointer, `move.l (An),Dn; move.w Dn,-(SP)`, both pushed) and a
///     volatile object (ref 3.15.1-3.15.3: an access of another size) are
///     refused here; an assignment's are [`store_narrow`]'s;
///   - a computed value of variables, without a right shift: computed in
///     words from their low words ([`narrow_low`]);
///   - another computed value (a right shift): computed at its own width,
///     the low bytes used, a [`Expr::Convert`]
///     (DBUF_$GET_BLOCK 0xE3A5F2 `move.l D3,D1; lsr.l #5,D1; move.w
///     D1,-(SP)`; DBUF_$INIT 0xE3ABE8..0xE3ABF4 `lsr.l #8; lsr.l #2;
///     lsl.l #4; move.w D0,(0x91a,A5)`).  A call in it is refused (no site catalogued; a
///     call alone, in an assignment, is [`store_narrow`]'s).
fn assign_convert(p: &Program, e: &SExpr, v: Expr, ty: Scalar) -> Option<Expr> {
    let (from, to) = (v.ty().bytes(), ty.bytes());
    if from == to {
        return Some(v);
    }
    if !p.types.is_integer(e.ty) {
        return None;
    }
    // `v := -w`, w a word: negated as a word, then extended, `neg.w;
    // ext.l` (/lib/streams 0x305C8, /lib/kslib 0xC052, /sys/dm/dm 0x2660A;
    // Reported by ../source; bead domain-pascal-y1pv3): -32768 stays
    // -32768.  Inside a longword sum the word is widened first ([`convert`];
    // the DM 0x2F86A `ext.l; neg.l`, then the addition).
    // A negated sum or product keeps its 32 bits (ref 4.3.1, p. 4-5).
    if matches!(&v, Expr::Unary { op: IrUnOp::Neg, operand, ty: t }
        if *t == Scalar::signed(Width::Word) && matches!(**operand, Expr::Load { .. }))
        && matches!(e.kind, ExprKind::Unary { op: UnOp::Neg, .. })
        && to == 4
    {
        return Some(Expr::Convert {
            value: Box::new(v),
            ty,
            in_place: false,
        });
    }
    if from < to {
        return Some(widen(p, e, v, ty));
    }
    // 8.7(10): an unsigned word plus or minus a constant stays in 32 bits
    // and is narrowed only by the store (`clr.l D0; move.w; addq.l #1,D0;
    // move.w D0,...`, /com/rwmt 0x9B52; [`binary`]).
    if widened_8710(p, &v)
        && matches!(&e.kind, ExprKind::Binary { lhs, rhs, .. }
            if [lhs, rhs].iter().any(|x| x.value.is_some() && matches!(x.kind, ExprKind::Const)))
    {
        return Some(Expr::Convert {
            value: Box::new(v),
            ty,
            in_place: false,
        });
    }
    if let Some(n) = narrow(&v, ty) {
        return Some(n);
    }
    if from != 2 * to {
        return None;
    }
    if !matches!(v, Expr::Load { .. }) {
        if let Some(n) = narrow_low(&v, ty) {
            return Some(n);
        }
    }
    let ok = match &v {
        Expr::Load { addr, .. } => !matches!(addr, Addr::Volatile { .. }) && plain_designator(e),
        Expr::Binary { .. } | Expr::Unary { .. } | Expr::Convert { .. } => {
            let mut calls = Vec::new();
            expr_calls(&v, &mut calls);
            calls.is_empty()
        }
        _ => false,
    };
    ok.then(|| Expr::Convert {
        value: Box::new(v),
        ty,
        in_place: false,
    })
}

/// The narrowings of an assignment `d := e` beyond [`assign_convert`]'s
/// (bead domain-pascal-d59a; codegen-patterns 8, "Narrowing and
/// widening"), for a store only: `Some(Ok(v))` the value to store,
/// `Some(Err(why))` a refusal naming the class, `None` when the value is
/// none of these (the caller's general refusal).
///
/// - An element (a constant or a run-time index), a pointer's target, a
///   `with` record, a packed record's whole field (or a field of these),
///   one step narrower (a longword into a word, a word into a byte): its
///   low bytes read in place, as a variable's.  4 to 2: MMAP's
///   module-local 0xE0C5AE at 0xE0C602 `move.w (0x6,A0),(-0x1ffa,A2)`
///   (`vpn_array[2]`, an `in` parameter's element), 0xE0C636 and 0xE0C640
///   `move.w (0x2,A1),..`, `move.w (-0x6,A1),..` (elements through the
///   loop's stepped pointer), 0xE0C664 `move.w (-0x6,A0,D0.w),..` (a
///   run-time index); NETBUF_$ADD_PAGES 0xE0EAA8 `move.w (-0x20e,A2),..`
///   (a frame array's element); BAT_$ALLOC_FM 0xE3AD9C `move.w
///   (-0x206,A0),D4` (into a local held in D4); MMAP_$FREE_PAGES 0xE0CFCC
///   `move.w (0xe,A0),(-0x1ffa,A2)` (a `with` record's longword).  2 to
///   1: RINGLOG_$LOGIT 0xE1A3A0, 0xE1A3A6, 0xE1A3E6 `move.b
///   (0x39,A3),(0x3,A2)` (fields of an `in` record, the first two of a
///   packed one) and 0xE1A3F4 `move.b (0x1f,A3,D1.w),(0x3,A2)` (an
///   element at a run-time index); RING's module-local 0xE76048 at
///   0xE760F4 `move.b (0x33,A3),(0x4,A0)` (a pointer's target).  A
///   [`Expr::Convert`] of the load marked `in_place` (bead
///   domain-pascal-dkik): the target reads the low-order bytes where
///   they are (`chr` reads a computed-index element and a longword
///   whole).  **Against** (unexplained, one site): AST_$TOUCH_AREA
///   0xE03974 `move.l (-0x4,A4),D0; move.w D0,(0x2,A2)`.
/// - A function's result one step narrower: its result register at the
///   narrow width.  2 to 1: RIP_$TABLE_D 0xE68F24 `move.b D0,(0xe,A4)`
///   and RIP_$TABLE 0xE68FEC `move.b D0,(0xc,A4)` after
///   ROUTE_$FIND_PORT; RING_$SENDP 0xE75A12 `move.b D0,(0xd,A0)` after
///   HDR_CHKSUM.  4 to 2: NETWORK 0xE0F526, 0xE115BC, 0xE1194E
///   `move.w D0,(0x344,A5)` after MMAP_$REMOTE_POOL (0xE59110 `move.l
///   (0x8,A6),D0`, a longword result).
/// - A longword value parameter's frame slot (a field of one) into a
///   byte: its low byte in place, DISK_IO 0xE3D630 `move.b
///   (0x13,A6),(0x6,A3)` (a longword by value at 0x10), marked `in_place`
///   as above (one site; the other nine frame slots read as a longword at
///   d and a byte at d+3 are packed fields: VTOC_$ALLOCATE 0xE38C72,
///   VTOCE_$READ 0xE39654, FM_$READ 0xE3A33E, SMD_$BLT 0xE6ED52).
///
/// Refused: a volatile object (an access of another size, ref
/// 3.15.1-3.15.3); a longword element, pointer's target, parameter
/// passed by address, local, unit or enclosing routine's variable or
/// function result into a byte (not catalogued).
fn store_narrow(p: &Program, e: &SExpr, v: Expr, ty: Scalar) -> Option<Result<Expr, String>> {
    let (from, to) = (v.ty().bytes(), ty.bytes());
    if from <= to || !p.types.is_integer(e.ty) {
        return None;
    }
    let narrowed = |v: Expr, in_place: bool| Expr::Convert {
        value: Box::new(v),
        ty,
        in_place,
    };
    match &v {
        Expr::Load {
            addr: Addr::Volatile { .. },
            ..
        } => Some(Err(format!(
            "narrowing a volatile or device object ({from} bytes into {to}: an access of \
             another size, ref 3.15.1-3.15.3) is"
        ))),
        Expr::Load { .. } if from == 2 * to => Some(Ok(narrowed(v, true))),
        Expr::Load { addr, .. } if from == 4 && to == 1 => {
            if !plain_designator(e) || matches!(addr, Addr::Index { .. }) {
                Some(Err(
                    "narrowing a longword element, pointer's target or `with` record to a byte \
                     (not catalogued; a variable's is DISK_IO 0xE3D630, codegen-patterns 8) is"
                        .to_string(),
                ))
            } else if matches!(addr, Addr::Indirect { .. }) {
                Some(Err(
                    "narrowing a longword parameter passed by address (or a field of one) to a \
                     byte (not catalogued; a value parameter's slot is DISK_IO 0xE3D630, \
                     codegen-patterns 8) is"
                        .to_string(),
                ))
            } else if !matches!(addr, Addr::Frame(o) if *o > 0) {
                Some(Err(
                    "narrowing a longword local, unit or enclosing routine's variable to a byte \
                     (not catalogued; the one site is a value parameter's slot, DISK_IO \
                     0xE3D630, codegen-patterns 8) is"
                        .to_string(),
                ))
            } else {
                Some(Ok(narrowed(v, true)))
            }
        }
        Expr::Call { .. } if from == 2 * to => Some(Ok(narrowed(v, false))),
        Expr::Call { .. } => Some(Err(
            "narrowing a longword function result to a byte (not catalogued, codegen-patterns \
             8) is"
                .to_string(),
        )),
        _ => None,
    }
}

/// Whether `if cond then target := value` (no `else`) is a select of the
/// shape `if a < b then a := b` whose assignment narrows `value` by
/// [`store_narrow`]: `cond` compares `target` with `value` (either way
/// round, widened).  The image computes such a select at the wider width
/// in the target's own register and stores the whole longword into it:
/// XNS_ERROR_$SEND's nested routine 0xE17960 at 0xE179F6..0xE17A04
/// `move.w (-0x36,A2),D5; ext.l D5; cmp.l (A3),D5; ble.b; move.l (A3),D5`
/// (`chunk := remaining; if chunk > node^.length then chunk :=
/// node^.length`, chunk a word held in D5), 0xE179B2..0xE179C2 the same
/// through A0; MMAP_$ALLOC_FREE 0xE0D8A6's `min` widens its register in
/// place too (bead domain-pascal-dzad).  A narrowing assignment with
/// another statement in the `then` part is the plain one: BAT_$ALLOC_FM
/// 0xE3AD92..0xE3AD9C `move.w D4,D0; ext.l D0; cmp.l (-0x208,A0),D0;
/// bge.b; move.w (-0x206,A0),D4`.
fn narrowing_select(p: &Program, cond: &SExpr, target: &SExpr, value: &SExpr) -> bool {
    if value.value.is_some() || !p.types.is_integer(value.ty) || !p.types.is_integer(target.ty) {
        return false;
    }
    if p.types.size(value.ty) <= p.types.size(target.ty) {
        return false;
    }
    let (Ok(tv), Ok(vv), Ok(c)) = (value_of(p, target), value_of(p, value), cond_of(p, cond))
    else {
        return false;
    };
    let Ok(ty) = scalar_of(p, target) else {
        return false;
    };
    if assign_convert(p, value, vv.clone(), ty).is_some()
        || !matches!(store_narrow(p, value, vv.clone(), ty), Some(Ok(_)))
    {
        return false;
    }
    let Cond::Compare { lhs, rhs, .. } = c else {
        return false;
    };
    let strip = |e: &Expr| match e {
        Expr::Convert { value, .. } => (**value).clone(),
        e => e.clone(),
    };
    let (l, r) = (strip(&lhs), strip(&rhs));
    (l == tv && r == vv) || (l == vv && r == tv)
}

/// `s` itself, or the one statement of a compound `s` (nested, with
/// empty statements around it, `begin x := y; end`); `None` for a
/// compound of none or several ([`narrowing_select`]).
fn sole_stmt(s: &SStmt) -> Option<&SStmt> {
    match &s.kind {
        SStmtKind::Compound(b) => {
            let mut it = b
                .stmts
                .iter()
                .filter(|t| !matches!(t.kind, SStmtKind::Empty));
            match (it.next(), it.next()) {
                (Some(t), None) => sole_stmt(t),
                _ => None,
            }
        }
        _ => Some(s),
    }
}

/// A variable or parameter, or a field of one (through any number of
/// fields): not an element, a pointer's target or a `with` record.
fn plain_designator(e: &SExpr) -> bool {
    match &e.kind {
        ExprKind::Var { .. } => true,
        ExprKind::Field {
            base, bits: None, ..
        } => plain_designator(base),
        _ => false,
    }
}

/// Whether an assignment to `target` copies a block: a record or an array
/// whose size is not a scalar width.  A record or array of 1, 2 or 4
/// bytes is moved like a scalar of that size.  **Uncertain:** no such
/// assignment has been catalogued.
fn is_block(p: &Program, target: &SExpr) -> bool {
    matches!(
        p.types.kind(target.ty),
        TypeKind::Record(_) | TypeKind::Array { .. }
    ) && width_of_type(&p.types, target.ty).is_none()
}

/// Whether `d := s` copies an array of one-byte elements from a variable
/// as a block copy ([`copy`], [`byte_copy`]) whatever its size, where the
/// caller's [`is_block`] would make one of 1, 2 or 4 bytes a single move:
/// the image copies a 4-byte `cal_$tz_name_t` with four `move.b
/// (A0)+,(A1)+` (CAL_$READ_TIMEZONE 0xE3E592..0xE3E5A0,
/// CAL_$WRITE_TIMEZONE 0xE3E68C..0xE3E69A), not one `move.l`.
fn byte_array_copy(p: &Program, target: &SExpr, value: &SExpr) -> bool {
    byte_copy(p, target.ty) != ByteCopy::No
        && value.is_designator()
        && value.value.is_none()
        && !byte_pair_copy(p, target, value)
}

/// Whether `d := s` copies an array of two one-byte elements other than
/// char, both sides known to be even ([`even`]; an array of bytes may lie
/// anywhere): one word (win_$ecc_correct, SAU5
/// 0xE19898, `move.w (0x28,An),(d,A6)`, the controller's ECC pattern, a
/// `packed array[1..2] of 0..255` in a `[device]` record; SAU6 the same).
/// Other sizes have no site ([`byte_copy`]).
fn byte_pair_copy(p: &Program, target: &SExpr, value: &SExpr) -> bool {
    p.types.size(target.ty) == 2
        && plain_byte_array(p, target.ty)
        && plain_byte_array(p, value.ty)
        && even(p, target) == Some(true)
        && even(p, value) == Some(true)
}

/// Whether `d := s` assigns a string constant to an array of `char` that
/// [`is_block`] takes for a scalar (2 or 4 bytes; ref p. 4-204): a string
/// assignment, not a store of one number ([`string_assign`]).  An array of
/// 1 byte is its `char`'s `move.b`.
fn string_to_chars(p: &Program, target: &SExpr, value: &SExpr) -> bool {
    matches!(value.value, Some(ConstValue::Str(_) | ConstValue::Char(_)))
        && matches!(
            byte_copy(p, target.ty),
            ByteCopy::Chars | ByteCopy::Unsettled("a packed array of char")
        )
        && p.types.size(target.ty) > 1
}

/// `d := s` for a record or array `d` that is not scalar-sized (ref
/// "Assignment", p. 4-25): a block copy of the type's size.  The value
/// must be a designator; how the original assigned a constant or a
/// function result to a record has not been catalogued.  The selector
/// decides the instructions (codegen-patterns 5.2).
fn copy(p: &Program, s: &SStmt, target: &SExpr, value: &SExpr) -> Res<Stmt> {
    // A record function result whose convention is not known: said so.
    if let ExprKind::Call(c) = &value.kind {
        refuse_unknown_result(p, c, value.span)?;
    }
    let bytes = p.types.size(target.ty);
    let text = match &value.value {
        Some(ConstValue::Str(text)) => Some(text.clone()),
        Some(ConstValue::Char(c)) => Some(vec![*c]),
        _ => None,
    };
    if let (Some(text), TypeKind::Varying { max, .. }) = (&text, p.types.kind(target.ty)) {
        // A string or character constant assigned to a varying string
        // ("Variable-Length String Operations", pp. 4-204..4-205): the
        // length word, the characters and a trailing null, the rest of
        // the body left as it was.  Best effort (not byte-identical; bead
        // domain-pascal-338r, domain-c's gap 17; no kernel site): copied
        // from a cell laid out so ([`varying_image`]), its size rounded up
        // to a word.  Reported, not checked here: the DOMAIN C compiler's
        // preprocess (cc.m68k 0x05AB2A) `lea (lit,PC),A0; move.l
        // (A0)+,(A1)+ ...`.
        if text.len() as u32 <= *max && volatile_access(p, target).is_none() {
            best_effort(
                s.span,
                "a string constant assigned to a varying string (its length word, characters \
                 and trailing null copied from a cell; no site) is",
            )?;
            let cell = varying_image(text, *max);
            let n = cell.len() as u32;
            if n <= 4 {
                // A cell of a word or a longword: stored as a constant.
                let value = image_value(&cell) as i64;
                let width = if n == 4 { Width::Long } else { Width::Word };
                return Ok(Stmt {
                    kind: StmtKind::Store {
                        addr: addr_of(p, target)?,
                        value: Expr::Const {
                            value,
                            ty: Scalar::unsigned(width),
                        },
                    },
                    span: s.span,
                });
            }
            return Ok(Stmt {
                kind: StmtKind::Copy {
                    dst: addr_of(p, target)?,
                    src: Addr::Const(PoolConst {
                        bytes: cell,
                        key: target.ty.0,
                        symbol: None,
                        text: None,
                    }),
                    bytes: n,
                    chars: false,
                },
                span: s.span,
            });
        }
    }
    if let (Some(text), ByteCopy::Unsettled("a packed array of char")) =
        (&text, byte_copy(p, target.ty))
    {
        // A string constant assigned to a packed array of char: blank-
        // padded to its size (ref p. 4-204), copied by longwords from a
        // cell, a word or longword stored as a constant.  Best effort (not
        // byte-identical; bead domain-pascal-338r, domain-c's gap 34; no
        // kernel site).  Reported, not checked here: the DOMAIN C
        // compiler's dmp.pas copies 9 characters `move.l (A1)+; move.w
        // (A1)+; move.b (A1)+` and stores 'JBP ' as `move.l
        // #0x4A425020,(-36,A6)`.
        if text.len() as u32 <= bytes
            && volatile_access(p, target).is_none()
            && !p.types.has_volatile_part(target.ty)
        {
            best_effort(
                s.span,
                "a string constant assigned to a packed array of char (blank-padded, copied by \
                 longwords; no kernel site) is",
            )?;
            let mut cell = text.clone();
            cell.resize(bytes as usize, b' ');
            if matches!(bytes, 2 | 4) {
                let value = image_value(&cell) as i64;
                let width = if bytes == 4 { Width::Long } else { Width::Word };
                return Ok(Stmt {
                    kind: StmtKind::Store {
                        addr: addr_of(p, target)?,
                        value: Expr::Const {
                            value,
                            ty: Scalar::unsigned(width),
                        },
                    },
                    span: s.span,
                });
            }
            if cell.len() % 2 == 1 {
                cell.push(0);
            }
            return Ok(Stmt {
                kind: StmtKind::Copy {
                    dst: addr_of(p, target)?,
                    src: Addr::Const(PoolConst {
                        bytes: cell,
                        key: target.ty.0,
                        symbol: None,
                        text: None,
                    }),
                    bytes,
                    // The copy of an array of char (longwords, then the
                    // tail); the cell is already padded to the size.
                    chars: true,
                },
                span: s.span,
            });
        }
    }
    if let (Some(text), ByteCopy::Chars) = (text, byte_copy(p, target.ty)) {
        if text.len() as u32 <= bytes
            && volatile_access(p, target).is_none()
            && !p.types.has_volatile_part(target.ty)
        {
            return string_assign(p, s, target, &text, bytes);
        }
    }
    if !value.is_designator() || value.value.is_some() {
        if value.value.is_none() && in_place(value) {
            // A record or array selected from a type transfer of a
            // variable (`T(v).f`, ref p. 4-197): its bytes in place, as
            // a scalar field of one is read ([`transfer_view`],
            // codegen-patterns 5.2, "Fields of a type-transferred
            // variable"), copied as a block.  Best effort (not
            // byte-identical; bead domain-pascal-uaq7): no such copy is
            // catalogued (REM_FILE_$CREATE_TYPE's `rem_file_$loc_view_t(
            // loc).addr`, RING_$OPEN_OS's `ring_$pkt_range_t(...)`).
            best_effort(
                value.span,
                "assigning a record or array that is not a variable is",
            )?;
        } else {
            return Err(unsupported(
                value.span,
                "assigning a record or array that is not a variable is",
            ));
        }
    }
    let bytes = if p.types.size(value.ty) == bytes {
        bytes
    } else if p.types.canon(value.ty) == p.types.canon(target.ty)
        && p.types.size(value.ty).min(bytes) == 1
    {
        // The same packed record with and without a `[byte]` size
        // attribute (ref 3.15.5; `dpc-sema` `sized`, bead
        // domain-pascal-7kpw): the one byte is copied, the 2-byte side's
        // other byte left alone (SAU9 SCSI_$C90_INT 0x3C4A57A4 `move.b
        // (16,A0),(-72,A6)` and 0x3C4A57AA `move.b (20,A0),(-68,A6)`, the
        // 53C90's status and interrupt registers into locals the code
        // then tests as words, 0x3C4A57B0 `move.w (-68,A6),D1; btst
        // #8,D1`; Verified at those sites under ../source's reading of
        // the declarations).
        1
    } else {
        return Err(unsupported(
            value.span,
            "assigning a record or array of another size is",
        ));
    };
    // A side with volatile or device parts (ref 3.15.1-3.15.3) is copied
    // with the ordinary block copy's moves, its address wrapped in
    // [`Addr::Volatile`] so that the selector marks each move as a
    // volatile reference ([`copy_side`]).  The sau5 image copies the
    // `[device]` WIN_ window's 12-byte descriptor as three `move.l
    // (An)+,(Am)+` each way (RESTORE 0xE19A1E..0xE19A2A and
    // 0xE19A50..0xE19A5C, SEEK 0xE19B14..0xE19B20 and 0xE19B50..0xE19B5C),
    // its 2-byte ECC pattern with one `move.w` (win_$ecc_correct
    // 0xE19898), as any record (codegen-patterns 5.5).  A part that denies
    // the access (`device(read)` for the destination, `device(write)` for
    // the source) is an error ([`check_device_access`]).
    check_device_access(p, target, false)?;
    check_device_access(p, value, true)?;
    let chars = match (byte_copy(p, target.ty), byte_copy(p, value.ty)) {
        // Rev 8.89: by longwords where both are known to be even.
        (ByteCopy::Chars, ByteCopy::Chars)
            if p.compiler_revision.as_deref() == Some("8.89") =>
        {
            !(bytes % 2 == 0 && even_chars(p, target) && even_chars(p, value))
        }
        (ByteCopy::Chars, ByteCopy::Chars) => true,
        (ByteCopy::Unsettled(what), _) | (_, ByteCopy::Unsettled(what)) => {
            best_effort(
                s.span,
                format!(
                    "assigning {what} (the original copies an array of char byte by byte, a \
                     record by longwords; how it copies this is not seen, codegen-patterns 5.2 \
                     \"Arrays of char\", bead domain-pascal-4lf1) is"
                ),
            )?;
            best_effort_chars(bytes)
        }
        (ByteCopy::Chars, ByteCopy::No) | (ByteCopy::No, ByteCopy::Chars) => {
            best_effort(
                s.span,
                "assigning between an array of char and a record or array of another kind (which \
                 copy the original makes, by bytes or by longwords, is not seen; bead \
                 domain-pascal-4lf1) is",
            )?;
            best_effort_chars(bytes)
        }
        (ByteCopy::No, ByteCopy::No) => false,
    };
    // A byte-aligned record or array may lie at an odd address; the block
    // copy moves words and longwords.  An array of char is moved byte by
    // byte, and so is one of these (SR10.2 /sys/ns/ns_helper read_rep_list
    // 0x99A6 `lea (34,A1),A3; lea (2,A0),A4; moveq #17,D1; move.b
    // (A3)+,(A4)+; dbf`, 12 bytes at 0xAE00; bead domain-pascal-9f1vc).
    // One with volatile parts has no site.
    let chars = chars || {
        let even = check_even(p, target).and_then(|()| check_even(p, value));
        let volatile = |e: &SExpr| {
            volatile_access(p, e).is_some() || p.types.has_volatile_part(e.ty)
        };
        if volatile(target) || volatile(value) {
            even?;
            false
        } else {
            even.is_err()
        }
    };
    Ok(Stmt {
        kind: StmtKind::Copy {
            dst: copy_side(p, target)?,
            src: copy_side(p, value)?,
            bytes,
            chars,
        },
        span: s.span,
    })
}

/// The address of one side `e` of a record or array copy ([`copy`]),
/// wrapped in [`Addr::Volatile`] when `e` is volatile or has a volatile
/// or device part ([`wrap_volatile`]).
fn copy_side(p: &Program, e: &SExpr) -> Res<Addr> {
    Ok(wrap_volatile(p, e, addr_of(p, e)?))
}

/// `d := 'text'` for an unpacked array of char `d` of `bytes` bytes that
/// is not scalar-sized ([`copy`]): the characters, then blanks to the
/// array's end (ref "Variable-Length String Operations", p. 4-204: for
/// arrays of char "unassigned chars are padded with spaces").  A
/// [`StmtKind::Copy`] of `chars` from a code-section cell of the text alone,
/// as a string's own cell; the target forms the store (codegen-patterns 5.2,
/// "String constants").  A text ending in a NUL is copied as any text, the
/// NUL one of its characters, its length in the cell ([`PoolConst::text`]):
/// SR10.2 /com/dmtvol copies a 16-byte cell by four `move.l` and fills the
/// other 252 longwords of an `array [1..1024] of char` with blanks
/// (Reported by ../source, evidence/com/dmtvol/dmtvol.codegen.md).
fn string_assign(p: &Program, s: &SStmt, target: &SExpr, text: &[u8], bytes: u32) -> Res<Stmt> {
    let dst = addr_of(p, target)?;
    if bytes <= 4 && !matches!(dst, Addr::Frame(o) | Addr::Static(o) if o % 2 == 0) {
        // Seen in the frame and the data only (`string_store`).
        best_effort(
            s.span,
            "a string constant assigned to an array of 2 or 4 bytes not known even, or not in \
             this routine's frame or the data, is",
        )?;
    }
    Ok(string_copy(dst, target.ty, text, bytes, s.span))
}

/// The copy of [`string_assign`] to the array of type `ty` at `dst`.
fn string_copy(dst: Addr, ty: TypeId, text: &[u8], bytes: u32, span: Span) -> Stmt {
    let mut cell = text.to_vec();
    let nul = (text.last() == Some(&0)).then_some(text.len() as u32);
    if cell.len() % 2 == 1 {
        cell.push(0);
    }
    Stmt {
        kind: StmtKind::Copy {
            dst,
            src: Addr::Const(PoolConst {
                bytes: cell,
                key: ty.0,
                symbol: None,
                text: nul,
            }),
            bytes,
            chars: true,
        },
        span,
    }
}

/// How the original copies an object of a type, as far as its element
/// type decides ([`byte_copy`]; codegen-patterns 5.2, "Arrays of char").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ByteCopy {
    /// Not an array of one-byte elements: a record (whatever its fields:
    /// CAL_$WRITE_TIMEZONE 0xE3E626 copies a `cal_$timezone_rec_t`, a
    /// packed record with a `cal_$tz_name_t` field, by longwords) or an
    /// array of larger elements.
    No,
    /// An unpacked array of `char`, one dimension: copied byte by byte
    /// ([`StmtKind::Copy`]'s `chars`; CAL_$WRITE_TIMEZONE 0xE3E694 four
    /// `move.b (A0)+,(A1)+` for a `cal_$tz_name_t`, Apollo's
    /// /sys/ins/cal.ins.pas `array [1..4] of char`).
    Chars,
    /// An array whose copy is not seen: what it is.
    Unsettled(&'static str),
}

/// [`ByteCopy`] of type `ty`.  The kinds with one-byte elements other
/// than an unpacked array of `char` are not seen in the image with a
/// known type (no Apollo interface declares one that a kernel routine
/// copies), so how the original copies them, by bytes as for char or by
/// longwords as for a record, is not settled.
fn byte_copy(p: &Program, ty: TypeId) -> ByteCopy {
    let TypeKind::Array { elem, packed, .. } = p.types.kind(ty) else {
        return ByteCopy::No;
    };
    match p.types.kind(*elem) {
        TypeKind::Char if *packed => ByteCopy::Unsettled("a packed array of char"),
        TypeKind::Char => ByteCopy::Chars,
        _ if p.types.is_char(*elem) => ByteCopy::Unsettled("an array of a subrange of char"),
        TypeKind::Array { .. } if byte_copy(p, *elem) != ByteCopy::No => {
            ByteCopy::Unsettled("an array of arrays of char or of one-byte elements")
        }
        _ if p.types.size(*elem) == 1 => ByteCopy::Unsettled(
            "an array of one-byte elements other than char (boolean, a `[byte]` subrange)",
        ),
        _ => ByteCopy::No,
    }
}

/// Whether `ty` is an array of one-byte elements that are neither char nor
/// arrays (boolean, a byte-sized subrange).
fn plain_byte_array(p: &Program, ty: TypeId) -> bool {
    matches!(p.types.kind(ty), TypeKind::Array { elem, .. }
        if p.types.size(*elem) == 1
            && !p.types.is_char(*elem)
            && !matches!(p.types.kind(*elem), TypeKind::Array { .. }))
}

/// A string or character constant assigned to a varying string whose
/// value ([`varying_image`]) is 5..32 bytes: its longwords (and a last
/// word) stored as constants (best effort, bead domain-pascal-338r; the
/// block copy from a cell takes the longer ones, [`copy`], a word or a
/// longword one store there too).  `None` otherwise.
fn varying_stores(p: &Program, s: &SStmt, target: &SExpr, value: &SExpr) -> Res<Option<Vec<Stmt>>> {
    let TypeKind::Varying { max, .. } = p.types.kind(target.ty) else {
        return Ok(None);
    };
    let text = match &value.value {
        Some(ConstValue::Str(t)) => t.clone(),
        Some(ConstValue::Char(c)) => vec![*c],
        _ => return Ok(None),
    };
    if text.len() as u32 > *max || volatile_access(p, target).is_some() {
        return Ok(None);
    }
    let cell = varying_image(&text, *max);
    if cell.len() <= 4 || cell.len() > 32 {
        return Ok(None);
    }
    best_effort(
        s.span,
        "a string constant assigned to a varying string (its length word, characters and \
         trailing null stored; no site) is",
    )?;
    let dst = addr_of(p, target)?;
    Ok(Some(
        cell.chunks(4)
            .enumerate()
            .map(|(k, chunk)| {
                let value = image_value(chunk) as i64;
                let width = if chunk.len() == 4 { Width::Long } else { Width::Word };
                Stmt {
                    kind: StmtKind::Store {
                        addr: dst.clone().offset_by(4 * k as i32),
                        value: Expr::Const {
                            value,
                            ty: Scalar::unsigned(width),
                        },
                    },
                    span: s.span,
                }
            })
            .collect(),
    ))
}

/// The bytes of a run-time temporary holding a varying string of up to
/// `n` characters: `n + 8` (Reported by ../source: SR10.2 /lib/swtlib
/// login, `substr` of a 140-character array, the two temporaries 148
/// bytes apart, login_$full_login 0x21336..0x2134C; of a 256-character
/// one, 264 apart, login_$chk_login 0x22410..0x2242C).  The rule behind
/// it is not seen.
fn varying_temp_bytes(n: u32) -> u32 {
    n + 8
}

/// `s` passed to an `in` varying-string parameter of the run time
/// (`append`'s strings, `substr`'s source): a varying string by its
/// address; a string or character constant as a varying-string cell of
/// its own (the length word, characters and trailing null, keyed as
/// `key`; login_$full_login 0x214FC `pea (0x2209e,PC)`, the cell `00 1a
/// " - Unable to read password" 00 00`); a character array made one by
/// the run time's `pas_$ctov(in c, len): vstring` into a temporary,
/// called among the outer call's pushes ([`Arg::Call`]; login_$full_login
/// 0x21330..0x21344 `move.l #$008C0001,-(SP); pea (-4748,A6); pea
/// (-5892,A6); jsr pas_$ctov; lea (10,SP),SP`; bead domain-pascal-gttw).
///
/// A `substr` among them: its own call there, its result's address
/// passed on ([`substr_call`]; the DOMAIN C compiler's
/// assert_is_an_fpx_command_instr, cc.m68k 0x0BBE9E..0x0BBECC).
fn varying_source(p: &Program, s: &SExpr, key: TypeId) -> Res<Arg> {
    if let ExprKind::Builtin {
        builtin: Builtin::Substr,
        ..
    } = &s.kind
    {
        let (call, _, _) = substr_call(p, s)?;
        return Ok(Arg::Call {
            call: Box::new(call),
            slot: 4,
            value: None,
        });
    }
    let text = match &s.value {
        Some(ConstValue::Str(t)) => Some(t.clone()),
        Some(ConstValue::Char(c)) => Some(vec![*c]),
        _ => None,
    };
    if let Some(text) = text {
        let max = match p.types.kind(p.types.canon(key)) {
            TypeKind::Varying { max, .. } => *max,
            _ => text.len() as u32,
        };
        return Ok(Arg::Address {
            addr: Addr::Const(PoolConst {
                bytes: varying_image(&text, max),
                key: key.0,
                symbol: None,
                text: None,
            }),
            slot: 4,
            writable: false,
            held: crate::HeldArg::default(),
        });
    }
    if volatile_access(p, s).is_some() || p.types.has_volatile_part(s.ty) {
        return Err(unsupported(
            s.span,
            "a volatile or device string passed to the run time's string routines (no site) is",
        ));
    }
    if matches!(p.types.kind(p.types.canon(s.ty)), TypeKind::Varying { .. }) {
        return Ok(Arg::Address {
            addr: addr_of(p, s)?,
            slot: 4,
            writable: false,
            held: crate::HeldArg::default(),
        });
    }
    let Some(n) = p.types.char_array_len(s.ty).filter(|_| s.is_designator()) else {
        return Err(unsupported(s.span, "this string passed to the run time's string routines is"));
    };
    Ok(Arg::Call {
        call: Box::new(Call {
            callee: runtime_callee(p, "PAS_$CTOV"),
            args: vec![
                Arg::Address {
                    addr: new_result_temp(varying_temp_bytes(n)),
                    slot: 4,
                    writable: true,
                    held: crate::HeldArg::default(),
                },
                Arg::Address {
                    addr: addr_of(p, s)?,
                    slot: 4,
                    writable: false,
                    held: crate::HeldArg::default(),
                },
                Arg::Value {
                    value: Expr::Const {
                        value: n as i64,
                        ty: Scalar::unsigned(Width::Word),
                    },
                    slot: 2,
                },
            ],
            pad: 0,
            link: None,
            abi: None,
            nosave: false,
        }),
        slot: 4,
        value: None,
    })
}

/// `v := a`, `a` an array of char ("varying := array of char", p. 4-206):
/// made a varying string by the run time's `pas_$ctov` in a temporary
/// ([`varying_source`]), then copied into `v` by longwords (Reported by
/// domain-fortran: ftn.m68k, Rev 8.89, main's preprocess 0x5CD64..0x5CD8A
/// `move.w #1024,-(SP); pea (A5); pea (-4164,A6); jsr pas_$ctov; lea
/// (10,SP),SP; lea (-4164,A6),A1; lea (-2064,A6),A0; move.w (A1),D0;
/// addq.w #2,D0; lsr.w #2,D0; move.l (A1)+,(A0)+; dbf`; cc.m68k's c_main
/// alike; bead domain-pascal-8aokt).
fn array_to_varying(p: &Program, s: &SStmt, target: &SExpr, value: &SExpr) -> Res<Vec<Stmt>> {
    best_effort(
        s.span,
        "a character array assigned to a variable-length string (made one by the run time's \
         PAS_$CTOV, then copied; no kernel site) is",
    )?;
    if volatile_access(p, target).is_some() {
        return Err(unsupported(
            s.span,
            "a character array assigned to a volatile or device variable-length string (no site) is",
        ));
    }
    let Arg::Call { call, .. } = varying_source(p, value, target.ty)? else {
        unreachable!("a character array's PAS_$CTOV")
    };
    let Some(Arg::Address { addr: src, .. }) = call.args.first() else {
        unreachable!("PAS_$CTOV's result")
    };
    let src = src.clone();
    let n = p.types.char_array_len(value.ty).expect("a character array");
    Ok(vec![
        Stmt {
            kind: StmtKind::Call(*call),
            span: s.span,
        },
        Stmt {
            kind: StmtKind::VaryingCopy {
                dst: addr_of(p, target)?,
                src,
                dst_bytes: p.types.size(target.ty),
                src_bytes: varying_temp_bytes(n),
            },
            span: s.span,
        },
    ])
}

/// `v := substr(s, start, length)` ("Substr", p. 4-189): the run time's
/// `pas_$substr(in s, start, len): vstring` into a temporary, `s` as
/// [`varying_source`] passes it and `start` and `len` as words, pushed
/// first; then the temporary copied into `v` ([`StmtKind::VaryingCopy`])
/// (Reported by ../source: SR10.2 /lib/swtlib login_$full_login
/// 0x2132C..0x2136A `move.w (-4606,A6),-(SP); move.l #$008C0001,-(SP);
/// ... jsr pas_$ctov; lea (10,SP),SP; pea (-5892,A6); pea (-6040,A6); jsr
/// pas_$substr; lea (12,SP),SP`, then the copy; bead domain-pascal-gttw).
fn substr_assignment(p: &Program, s: &SStmt, target: &SExpr, value: &SExpr) -> Res<Vec<Stmt>> {
    best_effort(
        s.span,
        "`substr` (a call of the run time's PAS_$SUBSTR, a character array made a varying \
         string by PAS_$CTOV first; login_$full_login 0x2132C) is",
    )?;
    if !matches!(p.types.kind(p.types.canon(target.ty)), TypeKind::Varying { .. }) {
        return Err(unsupported(
            value.span,
            "`substr` other than assigned to a variable-length string is",
        ));
    }
    if volatile_access(p, target).is_some() {
        return Err(unsupported(
            s.span,
            "a `substr` assigned to a volatile or device variable-length string (no site) is",
        ));
    }
    let (call, result, bytes) = substr_call(p, value)?;
    Ok(vec![
        Stmt {
            kind: StmtKind::Call(call),
            span: s.span,
        },
        Stmt {
            kind: StmtKind::VaryingCopy {
                dst: addr_of(p, target)?,
                src: result,
                dst_bytes: p.types.size(target.ty),
                src_bytes: bytes,
            },
            span: s.span,
        },
    ])
}

/// The call of `pas_$substr` for `value`, a `substr`, with its result's
/// temporary (the call's first argument) and that temporary's size
/// ([`substr_assignment`]).
fn substr_call(p: &Program, value: &SExpr) -> Res<(Call, Addr, u32)> {
    let ExprKind::Builtin { args, .. } = &value.kind else {
        unreachable!("a substr call")
    };
    let TypeKind::Varying { max: n, .. } = *p.types.kind(p.types.canon(value.ty)) else {
        unreachable!("substr's varying result (dpc-sema)")
    };
    let word = |e: &SExpr| -> Res<Arg> {
        Ok(Arg::Value {
            value: convert(value_of(p, e)?, Scalar::signed(Width::Word)),
            slot: 2,
        })
    };
    let bytes = varying_temp_bytes(n);
    let result = new_result_temp(bytes);
    let call = Call {
        callee: runtime_callee(p, "PAS_$SUBSTR"),
        args: vec![
            Arg::Address {
                addr: result.clone(),
                slot: 4,
                writable: true,
                held: crate::HeldArg::default(),
            },
            varying_source(p, &args[0], value.ty)?,
            word(&args[1])?,
            word(&args[2])?,
        ],
        pad: 0,
        link: None,
        abi: None,
        nosave: false,
    };
    Ok((call, result, bytes))
}

/// `lhs rel rhs` of variable-length strings ("Comparing Variable-Length
/// Strings", p. 4-207: by their current lengths, the shorter as if padded
/// with spaces): the run time's `pas_$str_compare(in s1, s2; rel):
/// boolean`, `val_param`, the relation 0..5 for `=`, `<>`, `<=`, `>=`,
/// `<`, `>` (../source lib/ftnlib/strings.pas, /lib/ftnlib 0x15E74); each
/// string as [`varying_source`] passes it.  Reported by domain-c: DOMAIN C
/// 6.9's assert_is_an_fpx_command_instr, `substr(chars, 1, len) =
/// 'CommandCIR'`, cc.m68k 0x0BBE96..0x0BBED0 `subq.l #2,SP; clr.w -(SP);
/// pea (lit,PC); <pas_$substr's call>; pea (-520,A6); jsr
/// pas_$str_compare`, the result in D0.b; by ../source: /lib/ftnlib
/// fio_$open `... = 'fort'` (its gap 26, bead domain-pascal-u51r).
fn varying_compare(p: &Program, e: &SExpr, rel: Rel, lhs: &SExpr, rhs: &SExpr) -> Res<Cond> {
    best_effort(
        e.span,
        "a comparison of variable-length strings (a call of the run time's PAS_$STR_COMPARE; the \
         DOMAIN C compiler's 0x0BBE96, no kernel site) is",
    )?;
    let relation = match rel {
        Rel::Eq => 0,
        Rel::Ne => 1,
        Rel::Le => 2,
        Rel::Ge => 3,
        Rel::Lt => 4,
        Rel::Gt => 5,
    };
    Ok(Cond::Test(Expr::Call {
        call: Call {
            callee: runtime_callee(p, "PAS_$STR_COMPARE"),
            args: vec![
                varying_source(p, lhs, rhs.ty)?,
                varying_source(p, rhs, lhs.ty)?,
                Arg::Value {
                    value: Expr::Const {
                        value: relation,
                        ty: Scalar::signed(Width::Word),
                    },
                    slot: 2,
                },
            ],
            pad: 2,
            link: None,
            abi: None,
            nosave: false,
        },
        ty: scalar_of(p, e)?,
        reg: ResultClass::Data,
    }))
}

/// A varying string's value of `text` (ref pp. 4-204..4-205): the length
/// word, the characters, and a trailing null when the body has room for
/// it, rounded up to an even size.
fn varying_image(text: &[u8], max: u32) -> Vec<u8> {
    let n = text.len();
    let mut cell = word_bytes(n as u16).to_vec();
    cell.extend_from_slice(text);
    if (n as u32) < max {
        cell.push(0);
    }
    if cell.len() % 2 == 1 {
        cell.push(0);
    }
    cell
}

/// The code-section cell of constant `v` passed by address as type `ty`
/// (codegen-patterns 1.5): the value big-endian in the type's size, a
/// byte in the high byte of a word (`ff00` for `true`: 17 sites name an
/// earlier `ff00` cell, e.g. PROC2_$COMPLETE_VFORK's 0xE735F0; ref 3.5.3
/// p. 3-11).  Scalars of 1, 2 or 4 bytes, and a string constant as its
/// own type (only for a `univ` parameter, [`univ_const_type`]): its
/// characters, an odd count followed by one zero byte (codegen-patterns
/// 1.5, "To a `univ` parameter": 43 of the 101 string cells
/// `tools/pcsurvey.py` finds end in a single `00`, the other 58 in a
/// character, none in `00 00`; 0xE2FFD4, 37 characters and `00`); a
/// string constant as an unpacked array of char, padded with blanks to
/// its size (below).  Sets other than of a word or a longword, records,
/// strings as another type are not supported yet.  `nil` is a longword 0
/// cell keyed as an integer32 0 (below).
fn pool_const(p: &Program, v: &ConstValue, ty: TypeId, span: Span) -> Res<PoolConst> {
    // A one-character literal for a character array: the string of that
    // character, padded as any string constant is (Reported by ../source:
    // SR10.2 /com/prf, `list_printers_main(msg_strm, ' ', 0)` to a
    // `name_$pname_t`, the image's 256-blank cell).
    if let ConstValue::Char(c) = v {
        if p.types.char_array_len(ty).is_some_and(|n| n > 1) {
            return pool_const(p, &ConstValue::Str(vec![*c]), ty, span);
        }
    }
    if let (ConstValue::Str(s), TypeKind::Varying { max, .. }) = (v, p.types.kind(ty)) {
        // A string constant passed by address to a varying parameter:
        // its value as a varying string (ref "Passing Variable-Length
        // Parameters", p. 4-207: "the same as if the argument were being
        // assigned to a variable of the parameter's type"), the cell only
        // as long as that value.  Best effort (bead domain-pascal-338r,
        // domain-c's gap 18; no kernel site).  Reported, not checked here:
        // the DOMAIN C compiler's commit_top_node (cc.m68k 0x0760B8)
        // passes the word 43, then the text (0x07613A).
        if s.len() as u32 <= *max {
            best_effort(
                span,
                "a string constant passed by address to a varying parameter (a cell of its \
                 length word, characters and trailing null; no site) is",
            )?;
            return Ok(PoolConst {
                bytes: varying_image(s, *max),
                key: ty.0,
                symbol: None,
                text: None,
            });
        }
    }
    if let (ConstValue::Str(s), TypeKind::StringLit { .. }) = (v, p.types.kind(ty)) {
        let mut bytes = s.clone();
        if bytes.len() % 2 == 1 {
            bytes.push(0);
        }
        return Ok(PoolConst {
            bytes,
            key: ty.0,
            symbol: None,
            text: None,
        });
    }
    let size = p.types.size(ty);
    if let (ConstValue::Str(_), ByteCopy::Unsettled("a packed array of char")) =
        (v, byte_copy(p, ty))
    {
        // A packed array of char takes the same cell (below), best effort
        // (not byte-identical; bead domain-pascal-338r, domain-c's gap 41;
        // no kernel site): the DOMAIN C compiler's lir.pas passes 'AP  '
        // by address to an `in packed array [1..4] of char` (reported).
        best_effort(
            span,
            "a string constant passed by address to a packed array of char (its characters \
             and blanks in a cell; no kernel site) is",
        )?;
    }
    if let (ConstValue::Str(s), ByteCopy::Chars | ByteCopy::Unsettled("a packed array of char")) =
        (v, byte_copy(p, ty))
    {
        // A string constant as an unpacked array of char that is not
        // `univ` (bead domain-pascal-jgtd): the value an assignment to a
        // variable of the parameter's type gives (ref "Passing
        // Variable-Length Parameters", p. 4-207: "the same as if the
        // argument were being assigned to a variable of the parameter's
        // type", said of varying formals and applied here by analogy: the
        // image settles it, below; for an array of char "unassigned chars are padded with
        // spaces", "Variable-Length String Operations", p. 4-204), so the
        // characters and blanks to the type's size, an odd size followed
        // by one zero byte as a string's own cell (above).  SAU5
        // TAPE_$BOOT's tape_$check_block 0xE33F12 `pea (0x8c,PC)` names
        // 0xE33FA0..0xE34068, 80 characters and 120 blanks for an `in
        // vfmt_$string_t` (200 bytes); one of the formal's own size is
        // its characters, the cell 0xE346DE that TAPE_$BOOT names for the
        // three calls with a 16-character `in` array of char (0xE344C0,
        // 0xE344D4, 0xE344E4: one cell, shared as any equal constant).
        // Keyed by the parameter's type (Uncertain whether a cell of
        // equal bytes for a `univ` parameter, keyed by the string's own
        // type, would be shared: no site).
        if s.len() as u32 <= size {
            let mut bytes = s.clone();
            bytes.resize(size as usize, b' ');
            if bytes.len() % 2 == 1 {
                bytes.push(0);
            }
            return Ok(PoolConst {
                bytes,
                key: ty.0,
                symbol: None,
                text: None,
            });
        }
    }
    if let (ConstValue::Set(_), TypeKind::Set { .. }) = (v, p.types.kind(ty)) {
        // A set constant: its bit mask big-endian in the set's size (ref
        // 3.9.3 p. 3-16, Figure 3-6), in the size group of a scalar cell
        // of that size (codegen-patterns 1.5, "Set constants"; bead
        // domain-pascal-2i6f).  Word sets: TERM_$READ 0xE66864/0xE66870
        // `pea (d,PC)` of 0xE66896 `0001` ([0]) and 0xE66898 `0000` ([]),
        // TTY_$K_GET's options; ROUTE_$SHUTDOWN 0xE6A61A/0xE6A63A, 0xE6A65A
        // `0008` ([3]) and 0xE6A65C `0002` ([1]); NET_IO_$CLEANUP_NIL
        // 0xE74F0A, 0xE74F1C `0008`.  Longword sets: TERM_$INQUIRE's twelve
        // one-member masks for SIO_$K_INQ_PARAM, 0xE671AC `0000 0001` ([0])
        // .. 0xE671D8 `0000 0010` ([4]), first named at 0xE66FAE (../source's
        // reading of the types).  A one-byte set (`[byte] set of 0..7`)
        // and sets of more than a longword: no site known.
        let width = match Width::of_size(size) {
            Some(w @ (Width::Word | Width::Long)) => w,
            // A set of more than a longword: its byte image (Reported by
            // ../source: /lib/smdlib init_input rows 545, 557..559,
            // 0x1C716..0x1C77A, `pea (pc,0x1C804)` of 32 bytes of 16#FF for
            // [0..255] and `pea (pc,0x1C7E4)` of 31 zero bytes and 16#12
            // for [1, 4]; gprlib gap 43, bead domain-pascal-0vv1).
            _ if size > 4 && size % 2 == 0 => {
                let ConstValue::Set(members) = v else { unreachable!() };
                let mut bytes = vec![0u8; size as usize];
                for &k in members {
                    let (b, bit) = p.types.set_bit_location(ty, k as u32);
                    bytes[b as usize] |= 1 << bit;
                }
                return Ok(PoolConst {
                    bytes,
                    key: ty.0,
                    symbol: None,
                    text: None,
                });
            }
            _ => {
                return Err(unsupported(
                    span,
                    format!("a {size}-byte set constant passed by address (no site known) is"),
                ))
            }
        };
        let Expr::Const { value, .. } = const_of(v, Scalar::unsigned(width), span)? else {
            unreachable!("const_of gives a constant")
        };
        return Ok(PoolConst {
            bytes: int_cell(p, value, width),
            key: size_key(p, ty, size),
            symbol: None,
            text: None,
        });
    }
    if let (ConstValue::Real(r), 8) = (v, size) {
        // A double: its eight bytes, a cell of its own type (Reported by
        // domain-fortran: ftn.m68k expr_syn 0x5263C and 0x52A04 `pea
        // (d,PC)` of one cell of zeros at 0x542E4 for `r8_conv(r, rlen_r4,
        // 0.0)`; bead domain-pascal-cb5z7).
        return Ok(PoolConst {
            bytes: int_cell(p, *r as i64, Width::Quad),
            key: ty.0,
            symbol: None,
            text: None,
        });
    }
    if *v == ConstValue::Nil && size == 8 && p.pointer_size == 8 {
        // `nil` by address on a target with 8-byte pointers: a cell of 8
        // zeros (docs/aarch64.md).
        return Ok(PoolConst {
            bytes: vec![0; 8],
            key: ty.0,
            symbol: None,
            text: None,
        });
    }
    if *v == ConstValue::Nil && size == 4 {
        // `nil` by address (bead domain-pascal-dtbg): a longword 0 cell.
        // SAU5 PBU: PBU_$RELEASE_INT 0xE59498, PBU_$SHUTDOWN 0xE59BE0
        // and PBU_$FREE_ASID 0xE5A77A pass `nil` to PBU_$SETDOWN with
        // `pea (d,PC)` of one cell, 0xE594B0 `0000 0000`, placed after
        // PBU_$RELEASE_INT (its first user) behind a `0x2048` filler.
        // Keyed as integer32 0, as a pointer constant is keyed as its
        // integer32 (below, Verified at OS_$INIT), so a module's `nil` and
        // integer32 0 by address share one cell (Uncertain for `nil`: no
        // module is known to pass it and another longword 0 by address;
        // codegen-patterns 1.5).
        return Ok(PoolConst {
            bytes: vec![0; 4],
            key: p.types.builtins.integer32.0,
            symbol: None,
            text: None,
        });
    }
    let width = match width_of_type(&p.types, ty).filter(|_| !p.types.is_pointer(ty) || size <= 4) {
        Some(w) if v.ordinal().is_some() => w,
        _ => {
            return Err(unsupported(
                span,
                match v {
                    ConstValue::Set(_) => {
                        format!("a {size}-byte set constant passed by address is")
                    }
                    ConstValue::Str(_) => {
                        format!("a string constant passed by address (as a {size}-byte object) is")
                    }
                    _ => format!("a {size}-byte constant passed by address is"),
                },
            ))
        }
    };
    let Expr::Const { value, .. } = const_of(v, Scalar::signed(width), span)? else {
        unreachable!("const_of gives a constant")
    };
    let bytes = int_cell(p, value, width);
    Ok(PoolConst {
        bytes,
        key: size_key(p, ty, size),
        symbol: None,
        text: None,
    })
}

/// The key of the cell of a scalar or set constant of type `ty`: its size,
/// so constants of equal bytes and size share a cell whatever their types
/// (codegen-patterns 1.5, "Sharing"; bead domain-pascal-r9sv).
///
/// - An integer and a set or an enumeration: TERM_$CONTROL 0xE6698E,
///   0xE66A0C name TERM_$READ's cells 0xE66896, 0xE66898 of `[0]`, `[]`;
///   DIR_$DROPU 0xE516D2 its `[]` as the `0000` of an integer option word,
///   0xE50C5A.
/// - Two integer types: 0xE2FF7C's 0 for VFMT_$WRITE2's `a2` (an
///   `[aligned(0)]` integer32), 0xE2FFFC, named by LOG_$INIT 0xE30214;
///   /lib/gprlib gpr_$$rm_notify_proc 0x1A786, a subrange's 1 (Reported by
///   ../source; gap 142, bead domain-pascal-4pgw).
/// - A pointer constant and an integer32: SAU2 OS_$INIT 0xE34130
///   `univ_ptr(16#FC0000)`, 0xE3414E the integer, one cell 0xE34AA0 (bead
///   domain-pascal-dtbg).
/// - Not a byte and a word whose cells have the same bytes: LOG_$INIT's
///   0xE30238 and 0xE3023C (0 and `false`), TONE_$TIME's 0xE1735C (`false`)
///   and 0xE1735E (`time_$relative`).
fn size_key(p: &Program, ty: TypeId, size: u32) -> u32 {
    match size {
        1 => p.types.builtins.boolean.0,
        2 => p.types.builtins.integer16.0,
        4 => p.types.builtins.integer32.0,
        _ => ty.0,
    }
}

/// Whether a constant of type `cty` for a `univ` parameter of type `fty`
/// has a cell apart from the typed ones of its size ([`size_key`]), shared
/// with others of its kind only: one that keeps its own type for a
/// parameter of another kind, in a size an integer is not extended to
/// (bead domain-pascal-4pgw):
///
/// - a character for a larger parameter: DIR_$DO_OP_DIR_READU's `chr(0)`
///   for `in name: univ name_$long_name_t`, 0xE4DFFC, which
///   DO_OP_FIND_UID's shares, though a `false` is at 0xE4CFF4;
/// - an integer for a non-integer parameter of 1 or 2 bytes:
///   NETWORK_$REQUEST_SERVER 0xE11D2E, RING_$SENDP's `in flags: univ
///   ring_$send_flags_t`, 0xE11E70, though 0xE11B58 names a word 0 at
///   0xE0F744; PROC2 0xE41A7C, `integer32(0)` for XPD_$WRITE's one-byte
///   `univ` buffer, 0xE41ABC, though a longword 0 is at 0xE3E95C.
///
/// Every other `univ` constant shares: PEB_$LOAD_WCS 0xE3211A names for
/// MST_$MAP's integer32 the 0 of VFMT_$WRITE2's `univ` arguments,
/// 0xE31F58; ASKNODE_$SERVER 0xE65CEA an integer32's 0, 0xE658CC, for a
/// `univ` record; SMD_$DISABLE_TRACKING 0xE6E492 the `true` at 0xE6E458.
fn univ_cell_apart(p: &Program, cty: TypeId, fty: TypeId) -> bool {
    let size = p.types.size(fty);
    if p.types.is_char(cty) {
        size > 1 && !p.types.is_integer(fty)
    } else {
        p.types.is_integer(cty) && !p.types.is_integer(fty) && size <= 2
    }
}

/// Whether `e` is `addr(x)` of a part of an `extern` variable (another
/// unit's object) or `addr(r)` of a routine, also through a type transfer
/// (`integer32(addr(x))`): the candidates for an address cell
/// ([`symbol_address`]; not an overlay section's variable, whose address
/// is a symbol too).
fn extern_address(p: &Program, e: &SExpr) -> bool {
    match &e.kind {
        ExprKind::RoutineAddr(_) => true,
        ExprKind::Transfer(x) => extern_address(p, x),
        ExprKind::Builtin {
            builtin: Builtin::Addr,
            args,
        } => root_var(&args[0]).is_some_and(|v| matches!(p.var(v).storage, Storage::Extern { .. })),
        _ => false,
    }
}

/// The symbol and offset whose address `e` is: `addr(x)` of another
/// unit's object or of a routine ([`Addr::Symbol`]), also through a type
/// transfer of the same width (`integer32(addr(x))`).  A link-time
/// constant, passed by address as a cell ([`PoolConst::address`]).
fn symbol_address(e: &Expr) -> Option<(String, i32)> {
    match e {
        Expr::AddrOf(Addr::Symbol { name, offset }) => Some((name.clone(), *offset)),
        Expr::Convert { value, ty, .. } if value.ty().width == ty.width => symbol_address(value),
        _ => None,
    }
}

/// The type of the cell of a constant of type `cty` passed by address to
/// a `univ` parameter of type `fty` (beads domain-pascal-4be, -9286,
/// -c5u).  Ref 5.3.3 p. 5-11 (checked in the PDF): "When you pass an
/// expression argument (as opposed to a variable argument) to a univ
/// parameter, Domain Pascal extends the expression to be the same size as
/// the univ parameter", with the message "Expression passed to UNIV
/// formal NAME was converted to NEWTYPE" (also diagnostic 246, Appendix
/// B).  The image does not extend a constant's *cell* to the formal's
/// size, nor cut it (codegen-patterns 1.5, "To a `univ` parameter"):
///
/// - Equal sizes: the constant's own type (the bytes are the same either
///   way; the cell's key stays the constant's type).
/// - An integer constant for a larger integer parameter: the value as the
///   parameter's type, i.e. sign-extended to its size (VFMT_$WRITE2's
///   `a2` and `a1`, Apollo's `univ` `[aligned(0)]` integer32, get a
///   4-byte cell for 0 at the module-local 0xE2FF7C, cell 0xE2FFFC, first
///   named for `a2` at 0xE2FF8A).  A 4-byte integer cell is keyed as
///   integer32 ([`pool_const`]).
/// - An integer constant 0 for a non-integer parameter of 4 bytes or more:
///   an integer32 cell, the constant's 32-bit representation (ref 3.2.3
///   p. 3-5: "Domain Pascal internally represents the value as a 32-bit
///   integer").  Verified: the 0 for a 1024-byte `univ pkt_$bytes_t`
///   (PKT_$SEND_INTERNET, PKT_$SAR_INTERNET, NET_IO_$SEND,
///   PKT_$BLD_INTERNET_HDR: cells 0xE12BB4, 0xE2FDEC, 0xE61D18, 0xE658CC,
///   0xE68E28, 0xE4A584, 0xE1050C, 0xE870D8, each `0000 0000`; three
///   after a `0x2048` filler, so in the longword group), LOG_$ADD's data
///   (0xE17608, 0xE2FFFC), XPD_$POST_EVENT's 4-byte `univ status_$t`
///   (0xE7508C, after the word cell `0003`).
/// - Any other integer constant for a 4-byte non-integer parameter: the
///   same integer32 cell, the value sign-extended to 32 bits, big-endian
///   (bead domain-pascal-45yc); likewise for a larger parameter, below.  Ref 5.3.3 p. 5-11 extends the constant
///   to the parameter's 4 bytes, and 3.2.3 p. 3-5 makes it a 32-bit
///   integer: both give the integer32 value.  Verified in SAU5:
///   MBUS_$UNDEF_INT 0xE0AA10 `pea (0xe,PC); jsr CRASH_SYSTEM` (a `univ
///   status_$t` in ../source's reading), cell 0xE0AA20 `0000 002a`.  For
///   a larger parameter the cell is 4 bytes too, not the parameter's size
///   as 5.3.3 would have it: 0 for a 1024-byte buffer in the kernel; -1
///   and 32 in SR10.2 /lib's dblib (cells 0x109B8 `ffff ffff`, 0xA268
///   `0000 0020`; bead domain-pascal-15kt).
/// - A string constant: its own type, whatever the parameter's size
///   (0xE2FF7C's 37 and 32 characters for VFMT_$WRITE2's 200-character
///   format, cells 0xE2FFD4 and 0xE30000; its 36 characters for the
///   4-byte `a1`, 0xE30020; PCHIST's `'..'` for TERM_$WRITE, 0xE5CA56).
/// - A character constant for a larger non-integer parameter: its own
///   type, a word cell with the character in the high byte (Reported:
///   KBD_$INIT 0xE3338E, cell 0xE333DA `3200`, an array formal in
///   ../source's reading).
/// - A 4-byte integer constant for a non-integer parameter of 1 to 3
///   bytes: its own type, a 4-byte cell (PROC2's 0xE419E8 and 0xE41A7C,
///   cells 0xE41A1C and 0xE41ABC, for XPD_$WRITE's one-byte buffer).
/// - A 4-byte integer constant for a 2-byte integer parameter: a word
///   cell of its low half (/com/db 0x22930, cell 0x229A0 `A987`).
/// - Anything else is not supported yet (no site known): an integer
///   constant for a 1-byte integer parameter, a 1- or 2-byte integer
///   constant for a non-integer parameter of 1 to 3 bytes other than its
///   own size, a character for a larger integer parameter, a
///   boolean, enumeration or set constant of another size than the
///   parameter.
fn univ_const_type(
    p: &Program,
    v: &ConstValue,
    cty: TypeId,
    fty: TypeId,
    span: Span,
) -> Res<TypeId> {
    let (cs, fs) = (p.types.size(cty), p.types.size(fty));
    let int = p.types.is_integer(cty);
    let fint = p.types.is_integer(fty);
    if cs == 0 {
        // `''`, a cell of no bytes: DIR_$DO_OP 0xE4C310 `pea (0x6d2,PC)`
        // for dir_$do_op_add_entry's link text, the cell 0xE4C9E4 after
        // the routine's `rts`, where the next routine's `link` follows.
        return Ok(cty);
    }
    if cs == fs || matches!(p.types.kind(cty), TypeKind::StringLit { .. }) {
        Ok(cty)
    } else if cs < fs && int && fint {
        Ok(fty)
    } else if cs <= 4
        && v.ordinal() != Some(0)
        && matches!(p.types.kind(fty), TypeKind::Real { .. })
        && int
        && fs > 4
    {
        // A real formal of 4 bytes takes the integer's bits, as below
        // (Reported by ../source for a `univ real` heading: SR10.2
        // /sys/hardcopy/prsvr 0x9AC6 `pea (0xA218,PC)`, the cell
        // `0000 0001` read in the image; bead domain-pascal-lp42h).  One
        // of 8 would be read past a 4-byte cell: no site.
        Err(unsupported(
            span,
            "a nonzero integer constant for a double `univ` parameter (no site) is"
                .to_string(),
        ))
    } else if cs <= 4 && fs >= 4 && int {
        // The integer32 value (ref 5.3.3 p. 5-11; 3.2.3 p. 3-5): SAU5
        // MBUS_$UNDEF_INT's `0000 002a` for CRASH_SYSTEM's 4-byte status;
        // for a larger parameter a 4-byte cell too, 0 for a 1024-byte
        // buffer in the kernel, other values reported from SR10.2 /lib
        // (not the kernel; bead domain-pascal-15kt): dblib's xpstk passes
        // `mutex_$wait_forever` (integer32(-1)) to mutex_$lock's 6-byte
        // timeout as the cell 0x109B8 `ffff ffff`, its errlog the
        // command 32 to error_$print_format as 0xA268 `0000 0020`.
        Ok(p.types.builtins.integer32)
    } else if cs < fs && p.types.is_char(cty) {
        // A character for a larger parameter: its own cell, the byte and a
        // pad, for an integer parameter too (Reported by ../source:
        // SR10.2 /sys/boot_shell command_loop 0x8086BC, 0x8086E2 `pea` of
        // `')'` at 0x808778 for vfmt_$write5's and vfmt_$write2's 4-byte
        // `univ` argument, its length 1; bead domain-pascal-30q28).
        Ok(cty)
    } else if cs == 1 && fs == 2 && p.types.is_boolean(cty) {
        // A boolean for a 2-byte parameter: the word, `true` as -1
        // (Reported by ../source: SR10.2 /com/tctl passes `true` and
        // `false` to sio_$control's 2-byte `in val: univ sio_$value_t` as
        // the cells 0xA722 `ffff` and 0xA724 `0000`).
        Ok(p.types.builtins.integer16)
    } else if matches!(v, ConstValue::Nil) && cs < fs {
        // `nil` for a larger parameter: a cell of the pointer's own bytes,
        // zeros, as the integer 0 is (Reported by ../source: SR10.2
        // /com/help passes it to pgm_$invoke's 512-byte `in argv: univ
        // pgm_$argv` as a 4-byte zero cell, which the image shares with
        // cl_$init's `[]`).
        Ok(cty)
    } else if cs == 4 && fs == 2 && int && fint {
        // A 4-byte integer constant for a 2-byte integer parameter: a word
        // cell of its low half (Reported by ../source: SR10.2 /com/db
        // vol_$validate_lvl 0x22930 `pea (0x229A0,PC)`, the cell `A987`
        // for the cookie FEDCA987; bead domain-pascal-x9srt).
        Ok(fty)
    } else if matches!(v, ConstValue::Nil) && !fint {
        // And for a smaller one, as the integer below (Reported by
        // ../source: Apollo's example /usr/X11/examples/pascal/xhw1.pas
        // passes `nil` to xopendisplay's `in display: univ x_string`, a
        // packed array[0..0] of char; its code is in no image).
        Ok(cty)
    } else if cs == 4 && cs > fs && int && !fint {
        // A 4-byte integer constant for a smaller non-integer parameter: its
        // own type, not cut (PROC2's debug_setup_internal 0xE419E8 passes
        // `integer32(-1)` to XPD_$WRITE's one-byte `univ xpd_$bytes_t`
        // buffer as the 4-byte cell 0xE41A1C `ffff ffff`, its
        // debug_clear_internal 0xE41A7C `integer32(0)` as 0xE41ABC `0000
        // 0000`).
        Ok(cty)
    } else {
        Err(unsupported(
            span,
            format!(
                "passing a {cs}-byte constant of this type to a {fs}-byte `univ` parameter \
                 (ref 5.3.3 p. 5-11) is"
            ),
        ))
    }
}

/// The constant `v` stored into an object of type `ty` (`store`, the
/// `Fill` of a `for` loop): as [`const_of`], and `nil` too, the pointer 0
/// (ref 3.13.4 p. 3-51), which the selector stores as any longword 0,
/// `clr.l <ea>` (codegen-patterns 13, "Constants stored": no `move.l
/// #0,<mem>` in compiled code; `nil` stored at BAT_$ALLOC_VTOCE 0xE3AEDA
/// `clr.l (-0x14,A6)`, BAT_$ALLOCATE 0xE3B2EE `clr.l (0xd38,A5)`, HINT_$INIT
/// 0xE3139A `clr.l abs.l`, PKT_$SEND_INTERNET 0xE12670 `clr.l (-0x10,A6)`).
fn stored_const(v: &ConstValue, ty: Scalar, span: Span) -> Res<Expr> {
    match v {
        ConstValue::Nil if ty.pointer => Ok(Expr::Const { value: 0, ty }),
        _ => const_of(v, ty, span),
    }
}

/// The constant `v` as a value of IR type `ty`.  A boolean is its byte:
/// 0xFF for true, read as the signed byte -1 (ref 3.5.3, p. 3-11: "The
/// system sets all eight bits to 1 for true and sets all eight bits to 0
/// for false").
/// `nil` and strings are refused here; [`stored_const`] takes `nil`
/// stored into a pointer.
fn const_of(v: &ConstValue, ty: Scalar, span: Span) -> Res<Expr> {
    let value = match v {
        ConstValue::Bool(b) => -(*b as i64),
        // A register-sized set (ref 3.9.3, p. 3-16, Figure 3-6): member k
        // is bit k of the word or longword, so the constant is its bit
        // mask (`[]` is 0).  TTY_$I_INIT 0xE33290 `move.l #0x1ffef,(0x20,A0)`
        // stores [0..3, 5..16]; TTY_$K_SET_DELAY 0xE67A1A `moveq #0x1f,D1`
        // is [0..4] (codegen-patterns 5.1).
        ConstValue::Set(members) => {
            let bits = ty.bytes() as i64 * 8;
            if members.iter().any(|&k| !(0..bits).contains(&k)) {
                return Err(unsupported(
                    span,
                    format!("a set constant with a member outside the {bits} bits of its set is"),
                ));
            }
            let mask = members.iter().fold(0u64, |m, &k| m | (1u64 << k));
            imm_value(mask, ty)
        }
        ConstValue::Nil => {
            return Err(unsupported(
                span,
                format!("`nil` as a {}-byte scalar value is", ty.bytes()),
            ))
        }
        ConstValue::Str(s) => {
            return Err(unsupported(
                span,
                format!(
                    "a {}-character string constant as a {}-byte scalar value is",
                    s.len(),
                    ty.bytes()
                ),
            ))
        }
        // A real constant as a value (a real value parameter on a target
        // that passes reals by value, aarch64): its bits, a single's in 4
        // bytes, a double's in 8 (bead domain-pascal-s6tc).
        ConstValue::Real(r) => match ty.bytes() {
            4 => (f64::from_bits(*r) as f32).to_bits() as i64,
            8 => *r as i64,
            n => {
                return Err(unsupported(
                    span,
                    format!("a real constant as a {n}-byte scalar value is"),
                ))
            }
        },
        _ => v.ordinal().expect("an ordinal constant"),
    };
    Ok(Expr::Const { value, ty })
}

/// The bytes of a constant cell holding integer `value` in `width`, in the
/// target's byte order ([`Program::big_endian`]): a byte takes the first
/// byte of a 2-byte cell (big-endian, the high byte of a word: `ff00` for
/// `true`, codegen-patterns 1.5), so the cell's size stays even.
fn int_cell(p: &Program, value: i64, width: Width) -> Vec<u8> {
    let n = width.bytes() as usize;
    let mut bytes = if p.big_endian {
        value.to_be_bytes()[8 - n..].to_vec()
    } else {
        value.to_le_bytes()[..n].to_vec()
    };
    if width == Width::Byte {
        bytes.push(0);
    }
    bytes
}

/// The number a bit pattern of `ty`'s width stands for under `ty`'s sign
/// (an [`Expr::Const`] holds the value, not the bits).
fn imm_value(bits: u64, ty: Scalar) -> i64 {
    match (ty.width, ty.sign) {
        (Width::Quad, _) => bits as i64,
        (Width::Byte, Sign::Signed) => bits as u8 as i8 as i64,
        (Width::Word, Sign::Signed) => bits as u16 as i16 as i64,
        (Width::Long, Sign::Signed) => bits as u32 as i32 as i64,
        (Width::Byte, Sign::Unsigned) => bits as u8 as i64,
        (Width::Word, Sign::Unsigned) => bits as u16 as i64,
        (Width::Long, Sign::Unsigned) => bits as u32 as i64,
    }
}

/// Whether `ty` is a set type.
fn is_set(p: &Program, ty: TypeId) -> bool {
    matches!(p.types.kind(ty), TypeKind::Set { .. })
}

/// A set expression `e` of register size (ref 3.9.3: one word or one
/// longword) as a value of the set type `ty`: a constant (its bit mask,
/// [`const_of`]), a variable, `[x]` with one run-time member
/// ([`Expr::SetOf`]), or `+`, `*`, `-` of such ([`Expr::SetOp`]; ref "Set
/// Operations", pp. 4-173..4-175).  A constructor's own type is narrower
/// or wider than the set it is used with (`[7]` is a `set of 0..7`, ref
/// 3.9.3 sizes it by its high end), so constants and constructors take
/// the type of the operation; variables must have it.
///
/// Refused: a constructor of several run-time members or of a run-time
/// range (`[a..b]`: the image has the routine PAS_$SET_BUILD 0xE11FA8,
/// which adds a range to a set in memory, but no compiled call of it, so
/// the compiler's code for one is not catalogued, codegen-patterns 5.1).
fn set_value(p: &Program, e: &SExpr, ty: Scalar) -> Res<Expr> {
    if let Some(v) = &e.value {
        return const_of(v, ty, e.span);
    }
    match &e.kind {
        ExprKind::SetCons(items) => match items.as_slice() {
            [(x, None)] => Ok(Expr::SetOf {
                elem: Box::new(set_element(p, x)?),
                ty,
                built: set_built(p, x, ty),
            }),
            // Several members or a run-time range, in a register: each
            // member's bit (`[x]`) or range's mask `(~0 << lo) & ~(~0 <<
            // (hi + 1))` (an empty mask when `lo > hi`; a shift by the
            // set's width or more gives 0 on the 68000, so `hi` at the
            // top bit gives every bit from `lo`), `or`ed.  Best effort
            // (not byte-identical; bead domain-pascal-338r, domain-c's gap
            // 38; no site: the image's PAS_$SET_BUILD 0xE11FA8 is never
            // called from compiled code, codegen-patterns 5.1).
            items => {
                best_effort(
                    e.span,
                    "a set constructor with a run-time range or several run-time members (a mask \
                     formed by shifts; codegen-patterns 5.1: PAS_$SET_BUILD 0xE11FA8 is never \
                     called from compiled code) is",
                )?;
                let ones = Expr::Const {
                    value: imm_value(u64::MAX, ty),
                    ty,
                };
                let count = |x: &SExpr| -> Res<Expr> {
                    Ok(convert(set_element(p, x)?, Scalar::unsigned(ty.width)))
                };
                let mut acc: Option<Expr> = None;
                for (x, hi) in items {
                    let bits = (ty.bytes() * 8) as i64;
                    let part = match hi {
                        // A constant member: its bit.
                        None => match x.value.as_ref().and_then(|v| v.ordinal()) {
                            Some(k) if (0..bits).contains(&k) => Expr::Const {
                                value: imm_value(1u64 << k, ty),
                                ty,
                            },
                            Some(_) => {
                                return Err(unsupported(
                                    x.span,
                                    "a constant member outside the set's bits is",
                                ))
                            }
                            None => Expr::SetOf {
                                elem: Box::new(set_element(p, x)?),
                                ty,
                                built: set_built(p, x, ty),
                            },
                        },
                        Some(h) => {
                            let lo_mask = Expr::Binary {
                                op: IrBinOp::Shl,
                                lhs: Box::new(ones.clone()),
                                rhs: Box::new(count(x)?),
                                ty,
                            };
                            let above = Expr::Binary {
                                op: IrBinOp::Add,
                                lhs: Box::new(count(h)?),
                                rhs: Box::new(Expr::Const { value: 1, ty: Scalar::unsigned(ty.width) }),
                                ty: Scalar::unsigned(ty.width),
                            };
                            let hi_mask = Expr::Unary {
                                op: IrUnOp::Not,
                                operand: Box::new(Expr::Binary {
                                    op: IrBinOp::Shl,
                                    lhs: Box::new(ones.clone()),
                                    rhs: Box::new(above),
                                    ty,
                                }),
                                ty,
                            };
                            Expr::Binary {
                                op: IrBinOp::And,
                                lhs: Box::new(lo_mask),
                                rhs: Box::new(hi_mask),
                                ty,
                            }
                        }
                    };
                    acc = Some(match acc {
                        None => part,
                        Some(a) => Expr::Binary {
                            op: IrBinOp::Or,
                            lhs: Box::new(a),
                            rhs: Box::new(part),
                            ty,
                        },
                    });
                }
                acc.ok_or_else(|| unsupported(e.span, "an empty set constructor here is"))
            }
        },
        ExprKind::Binary {
            op: op @ (BinOp::Add | BinOp::Mul | BinOp::Sub),
            lhs,
            rhs,
        } if is_set(p, e.ty) => {
            let op = match op {
                BinOp::Add => SetOp::Union,
                BinOp::Mul => SetOp::Inter,
                _ => SetOp::Diff,
            };
            // `[x]` of a type 16..31 values wide is a longword set
            // whatever the set it is used with: a word set with it is
            // widened and the operation is of longwords (Reported by
            // ../source: /lib/gprlib gpr_dn600_line 0x5B400 `clr.l D3;
            // andi.l #65535,D5; bset D0,D3; not.l D3; and.l D3,D5`,
            // `planes - [plane]`, and 0x5B410 `clr.l D3; clr.l D2; move.w
            // (-112,A6),D3; bset D0,D2; or.l D2,D3; move.w D3,(-112,A6)`,
            // plane a 0..31 and the sets of 0..15; gap 139, bead
            // domain-pascal-fqr7).
            let long_member = |e: &SExpr| match &e.kind {
                ExprKind::SetCons(items) if e.value.is_none() => match items.as_slice() {
                    [(x, None)] => p
                        .types
                        .ordinal_range(x.ty)
                        .is_some_and(|(lo, hi)| lo >= 0 && (16..32).contains(&hi)),
                    _ => false,
                },
                _ => false,
            };
            if ty.width == Width::Word && (long_member(rhs) || long_member(lhs)) {
                let long = Scalar::unsigned(Width::Long);
                let side = |e: &SExpr| -> Res<Expr> {
                    if long_member(e) {
                        set_value(p, e, long)
                    } else {
                        Ok(convert(set_value(p, e, ty)?, long))
                    }
                };
                return Ok(Expr::Convert {
                    value: Box::new(Expr::SetOp {
                        op,
                        lhs: Box::new(side(lhs)?),
                        rhs: Box::new(side(rhs)?),
                        ty: long,
                    }),
                    ty,
                    in_place: false,
                });
            }
            Ok(Expr::SetOp {
                op,
                lhs: Box::new(set_value(p, lhs, ty)?),
                rhs: Box::new(set_value(p, rhs, ty)?),
                ty,
            })
        }
        _ => {
            let v = value_of(p, e)?;
            if v.ty().width == Width::Byte && ty.width == Width::Word {
                // A one-byte set (`[byte] set of 0..7`) used as a word
                // set: zero-extended, `clr.w Dn; move.b <ea>,Dn` (member
                // k stays bit k; codegen-patterns 5.1, "One-byte sets"):
                // assigned, ACL_$MIN_RIGHTS 0xE4691C (`rights :=
                // world_rights`, held in D2) and acl_$prim_create_
                // internal 0xE45850 (D3); a `-` operand, 0xE4692A `clr.w
                // D3; move.b (-0x14,A6),D3; not.w D3; and.w D3,D2`; a `+`
                // operand, acl_$eval_acl_entries 0xE462C0 `...; or.w
                // D5,D1`; a `*` operand, 0xE46222 `clr.w D0; move.b
                // (0x1c,A2),D0; and.w (0x1a,A0),D0`; compared with `[]`,
                // 0xE45270 `clr.w D1; move.b (27,A4),D1; tst.w D1`; a
                // word value argument, 0xE45360 `clr.w D0; move.b
                // (0x18,A4),D0; move.w D0,-(SP)`.
                return Ok(convert(v, ty));
            }
            // A longword set used as a byte or word set: its low byte or
            // word (members 0..7 or 0..15), read in place from memory at
            // the higher address (big-endian) or from its register; a
            // byte or word set used as a longword set: zero-extended.
            // Reported by ../source, SR10.2 /lib/kslib acl (an entry's
            // rights a `set of 0..31`, the protection record's bytes):
            // `move.b (27,A0),(135,A2)` for `world_rights :=
            // entry.rights` (rights at +24), `move.b D2,(132,A2)` from a
            // register, `clr.l D0; move.b (132,A3),D0; move.l D0,(24,A2)`
            // for `entry.rights := prot.owner_rights`, `clr.w D5; move.b
            // (28,A3),D5; and.w (26,A1),D5` (find_rights, a byte set `*`
            // a longword's low word), `move.b (199,A3),D3; or.b
            // D3,(136,A2)` (a union into a byte set).
            // A word set used as a byte set: its low byte the same way
            // (Reported by domain-c, gap 64; checked in cc.a88k: 0x22A5D4
            // `moveq #3,D0; and.b (1,A0),D0; or.b D0,(33,A2)`; bead
            // domain-pascal-gme0).
            if v.ty().width != ty.width {
                let unsigned = |t: Scalar| Scalar { sign: Sign::Unsigned, ..t };
                if ty.bytes() > v.ty().bytes() {
                    let from = unsigned(v.ty());
                    let v = match v {
                        Expr::Load { addr, .. } => Expr::Load { addr, ty: from },
                        v => v,
                    };
                    return Ok(convert(v, unsigned(ty)));
                }
                let in_place = matches!(v, Expr::Load { ref addr, .. } if !matches!(addr, Addr::Volatile { .. }));
                return Ok(Expr::Convert { value: Box::new(v), ty, in_place });
            }
            Ok(v)
        }
    }
}

/// `lhs in rhs` for a set of one word or one longword (`set_width`),
/// tested in a register ([`Expr::SetMember`]; codegen-patterns 5.1).
///
/// A set variable, or a constant set of a longword: the element as it is
/// (TTY_$K_SET_DELAY 0xE67A18 `move.w (A2),D0; moveq #0x1f,D1; btst
/// D0,D1`; PROC1_$TST_LOCK 0xE148D4), a `0..65535` one too (no site
/// shows one widened for a longword set).
///
/// A constant set of one word with a run-time element (codegen-patterns
/// 5.1, "`x in c`, a constant register-sized set"; `tools/setsurvey.py
/// summary`, kind `vtest`):
/// - a `0..65535` element (a word whose type's host is `integer32`,
///   Apollo's `pinteger`) of an integer constructor: zero-extended, the
///   constant a longword.  Image: the 10 `vol_idx in [1..10]` tests of
///   DISK_, AS_IO_SETUP 0xE6B75C..0xE6B76A `clr.l D0; move.l #0x7fe,D1;
///   move.w (A0),D0; btst D0,D1; bne.b` (`dpc-sema` types `[1..10]` `set
///   of 0..10`, one word), the only zero-extended elements of a register
///   `btst` in compiled code; their volume index is compared unsigned in
///   DISK_IO 0xE3D528 and DISK_$READ_MULTI 0xE3CFF4.  **Uncertain:** the
///   element's Pascal type is not visible.  Refused for a constant of a
///   declared set type (`ws([1..10])`: not seen);
/// - any other word element: the constant stays a word; the selector
///   takes it only when `moveq` loads it (`move.w #0xfff` with an
///   `integer` element at FILE_$PRIV_LOCK 0xE5F110..0xE5F11A, against
///   the DISK_ `move.l #0x7fe`: not settled);
/// - a byte element (boolean, char, `[byte]`): refused (no site; a
///   boolean's true is 0xFF, ref 3.5.3, which `btst` would take as bit
///   31); a longword element: refused (no site).
fn set_member(p: &Program, lhs: &SExpr, rhs: &SExpr, set_width: Width) -> Res<Expr> {
    let set = value_of(p, rhs)?;
    let mut elem = member_value(p, lhs)?;
    let Expr::Const { value, .. } = set else {
        let guard = lhs.value.is_none() && leaves_set(p, lhs, last_member(p, rhs, set_width));
        return Ok(Expr::SetMember {
            elem: Box::new(elem),
            set: Box::new(set),
            set_width,
            guard,
        });
    };
    let runtime = lhs.value.is_none();
    // `abs` of a word (`0..32767`, unsigned in the IR): tested as a signed
    // word, an `integer`'s form; best effort, not checked against the
    // image (no `abs` set member seen; codegen-patterns 8, "abs").
    let abs = matches!(elem, Expr::Unary { op: IrUnOp::Abs, ty, .. } if ty.width == Width::Word);
    if abs {
        elem = reinterpret(elem, Scalar::signed(Width::Word));
    }
    // Only on a one-word constant: a longword constant keeps the element
    // as it is (no site shows a `0..65535` element widened for one).  A
    // variable of a subrange within the set is widened with zeros as well,
    // and not guarded ([`leaves_set`]): the DISK_ sites, if the volume
    // index is a `0..10`, where `[1..10]` has no guard and /com/db's
    // 0x233DC, /lib/swtlib's 0x292F8 have one (`moveq #31; cmp.l; bcs`).
    // Not for a constant `moveq` loads (MAC_$OPEN 0xE0B8FC `moveq #3,D3;
    // move.w (44,A3,D1.w),D2; btst D2,D3`, a port's state).
    let subrange = runtime
        && !(-128..128).contains(&i64::from(value as i32))
        && matches!(elem, Expr::Load { .. })
        && unsigned_subrange(&p.types, lhs.ty);
    if subrange {
        elem = reinterpret(elem, Scalar::unsigned(Width::Word));
    }
    let wide = runtime
        && !abs
        && set_width == Width::Word
        && elem.ty().width == Width::Word
        && (long_host_word(&p.types, lhs.ty) || subrange);
    // A char or `[byte]` element is widened to a longword (Rev 8.7: /lib/swtlib
    // fu 0x293BE..0x293CE `clr.l D4; moveq #31,D5; move.b (-2551,A6),D4;
    // cmp.l D4,D5; bcs; moveq #55,D6; btst D4,D6`, /lib/tfp 0x1788C; the
    // DISK_ words of the kernel likewise), to a word by Rev 8.89 (DOMAIN C
    // 6.9, 245 of the 247 sites that widen by clearing: cc.m68k
    // alias_ptr_node 0x073BC8 `clr.w D0; move.l #0xC000,D1; move.b
    // (18,A3),D0; btst D0,D1`, cc.a88k 0x2534E6; bead
    // domain-pascal-w7kr).
    let byte = runtime && elem.ty().width == Width::Byte && !p.types.is_boolean(lhs.ty);
    if byte {
        let to = if rev_8_89(p) { Width::Word } else { Width::Long };
        elem = convert(elem, Scalar::unsigned(to));
    }
    if set_width == Width::Word && runtime {
        match elem.ty().width {
            // A 4-byte element as it is, the constant a longword, `btst
            // Dk,Dn`: best effort (not byte-identical; bead
            // domain-pascal-338r, domain-c's gap 23; no kernel site).
            Width::Long => {
                if !byte {
                    best_effort(
                        lhs.span,
                        "`in` on a one-word constant set with a 4-byte element (the constant a \
                         longword; no site, codegen-patterns 5.1) is",
                    )?;
                }
                let guard = leaves_set(p, lhs, 31);
                return Ok(Expr::SetMember {
                    elem: Box::new(elem),
                    set: Box::new(Expr::Const {
                        value,
                        ty: Scalar::unsigned(Width::Long),
                    }),
                    set_width: Width::Long,
                    guard,
                });
            }
            Width::Byte => {}
            Width::Word => {}
            Width::Quad => return Err(unsupported(lhs.span, "a pointer as a set member is")),
        }
        if wide && !integer_constructor(p, rhs) {
            best_effort(
                lhs.span,
                "`in` on a one-word constant set of a declared type with a `0..65535` element \
                 (`move.l #c` seen for integer constructors only, DISK_ 0xE6B75E; \
                 codegen-patterns 5.1) is",
            )?;
        }
    }
    // A constant set is tested as a longword, its element against 31.
    let guard = runtime && leaves_set(p, lhs, 31);
    // A one-word constant of an element that reaches beyond 0..15 is a
    // longword (Reported by domain-c, Rev 8.89, and all 15 kernel sites:
    // [`within_word`]).
    let (set, set_width) = if wide
        || runtime
            && set_width == Width::Word
            && !(0..128).contains(&(value & 0xffff))
            && !within_word(p, lhs)
    {
        if wide {
            elem = convert(elem, Scalar::unsigned(Width::Long));
        }
        (
            Expr::Const {
                value: value & 0xffff,
                ty: Scalar::unsigned(Width::Long),
            },
            Width::Long,
        )
    } else {
        (set, set_width)
    };
    Ok(Expr::SetMember {
        elem: Box::new(elem),
        set: Box::new(set),
        set_width,
        guard,
    })
}

/// The last member a set's type declares, at most its storage's last bit.
fn last_member(p: &Program, set: &SExpr, width: Width) -> i64 {
    let top = 8 * i64::from(width.bytes()) - 1;
    match p.types.kind(set.ty) {
        TypeKind::Set { elem } if !integer_constructor(p, set) => p
            .types
            .ordinal_range(*elem)
            .map_or(top, |(_, hi)| hi.min(top)),
        _ => top,
    }
}

/// The operand and the constant of a run-time `x & c`, c not negative.
fn masked(e: &SExpr) -> Option<(&SExpr, i64)> {
    let ExprKind::Binary {
        op: BinOp::BitAnd,
        lhs,
        rhs,
    } = &e.kind
    else {
        return None;
    };
    let mask = |c: &SExpr| c.value.as_ref()?.ordinal().filter(|&c| c >= 0);
    match (mask(lhs), mask(rhs)) {
        (None, Some(c)) => Some((lhs, c)),
        (Some(c), None) => Some((rhs, c)),
        _ => None,
    }
}

/// Whether the values of the element `e` lie within 0..15, by its type or
/// its mask: a constant set of such an element is a word, `move.w #c`
/// where `moveq` does not load it, any other a longword, `move.l #c`
/// (Reported by domain-c, DOMAIN C 6.9, Rev 8.89: elements masked to five
/// bits `move.l`, 277 of 277 sites, cc.m68k 0xDA620 `#10240`; to four bits
/// `move.w`, 15 of 15, 0xD3D42 `#280`; an enumeration of 12, 0xD3CC4
/// `#410`.  The kernel: `move.l` for AST's attribute types 0..16#1B,
/// 0xE04B3A, 0xE052D4; `move.w #0xfff` at FILE_$PRIV_LOCK 0xE5F114, a lock
/// mode; bead domain-pascal-wdgb).  Not explained: DISK_'s volume index,
/// within 0..15 too (its tests of word set variables are unguarded), yet
/// widened and tested in a longword ([`set_member`]'s `subrange`, which a
/// `0..15` lock mode takes as well).
/// `smd_$display_type_t`, 16 members in Apollo's customer smdu.ins.pas,
/// takes the longword at its three sites (SMD_$BORROW_DISPLAY 0xE6F6C8
/// `move.l #0xa86`, SMD_$DISPLAY_LOGO 0xE70280, /lib/gprlib
/// smd_$return_display_u 0x1C2AA), where `gpr_$display_config_t`, of 16
/// too, takes the word: inferred, Apollo's own list was longer.
fn within_word(p: &Program, e: &SExpr) -> bool {
    let typed = p
        .types
        .ordinal_range(e.ty)
        .is_some_and(|(lo, hi)| lo >= 0 && hi <= 15);
    masked(e).is_some_and(|(_, c)| c <= 15) || typed
}

/// The member a boolean value names, 0 or 1, as a word: `true` is 16#FF in
/// memory (ref 3.5.3, p. 3-11) and member 1 of a set of boolean, by its top
/// bit as an index of an array ([`boolean_ordinal`]).  Best effort: no site
/// known (bead domain-pascal-45v).
fn boolean_member(v: Expr, span: Span) -> Res<Expr> {
    best_effort(
        span,
        "a set with a boolean element (its ordinal by `lsr.b #7`, as an array index: no site, \
         codegen-patterns 5.1) is",
    )?;
    let word = Scalar::signed(Width::Word);
    Ok(match v {
        Expr::Const { value, .. } => Expr::Const {
            value: i64::from(value != 0),
            ty: word,
        },
        v => convert(boolean_ordinal(v), word),
    })
}

/// The run-time element `e` of an `in` on a set of at most a longword: one
/// masked by a word's constant is a word whatever its type (Reported by
/// domain-c: a longword's low word, cc.a88k lir_main_$entry 0x249772
/// `and.w D3,D4; cmp.w D4,D5; bcs`; a byte, at 0x26FF5E, `moveq #15,D0;
/// move.w #8288,D3; and.b (10,A1),D0; btst D0,D3`; bead
/// domain-pascal-r15z).
fn member_value(p: &Program, e: &SExpr) -> Res<Expr> {
    let v = value_of(p, e)?;
    let word = Scalar::signed(Width::Word);
    if p.types.is_boolean(e.ty) {
        return boolean_member(v, e.span);
    }
    if !masked(e).is_some_and(|(_, c)| c <= 0x7fff) {
        return Ok(v);
    }
    if v.ty().width == Width::Byte {
        return Ok(convert(v, Scalar::unsigned(Width::Word)));
    }
    if v.ty().width != Width::Long {
        return Ok(v);
    }
    if let Some(w) = narrow(&v, word) {
        return Ok(w);
    }
    let low = |x: &Expr| match narrow(x, word) {
        Some(w) => w,
        None => Expr::Convert {
            in_place: matches!(x, Expr::Load { addr, .. }
                if !matches!(addr, Addr::Volatile { .. } | Addr::Frame(_))),
            value: Box::new(x.clone()),
            ty: word,
        },
    };
    match &v {
        Expr::Binary {
            op: IrBinOp::And,
            lhs,
            rhs,
            ..
        } => Ok(Expr::Binary {
            op: IrBinOp::And,
            lhs: Box::new(low(lhs)),
            rhs: Box::new(low(rhs)),
            ty: word,
        }),
        _ => Ok(v),
    }
}

/// Whether the run-time element `e` of an `in` has values
/// outside 0..`top`, `top` the last member the set's type declares, which
/// are no members (ref 3.9.3, p. 3-16) and which the register `btst` would
/// take modulo 32: its type's range reaches beyond them.  A value of one or
/// two bytes masked by a constant within them does not leave them, a
/// masked longword is checked all the same (Reported by domain-c, DOMAIN C
/// 6.9: `(x & 31) in` a longword set, 18 word sites bare, cc.a88k
/// bv_$test 0x224D26 `moveq #31,D1; and.w (4,A1),D1; btst D1,D0; sne`,
/// 353 masked bytes bare, 49 longwords checked, lir_main_$entry 0x249772
/// `and.w D3,D4; cmp.w D4,D5; bcs`, cc.m68k 0xDE078; bead
/// domain-pascal-r15z).  A `0..15` unit in a `set of 0..7` is checked
/// (PBU_$DELETE_PPN, SAU4 0xF862694; against the storage's 15), in a `set
/// of 0..15` it is not (SAU7 0x3C4B66E4).
/// The image checks such elements, `moveq #31,Dx; cmp.w Dk,Dx; bcs`
/// (/lib/gprlib 0x107EE, `i in pl_mask`, i an integer; about 85 sites in
/// the kernel, /lib and /com), computed ones too (SAU4 0xF8821C4
/// `rshft(asid, 3)`), and tests others unchecked.  **Uncertain:**
/// the elements' types are not visible in the image; bead
/// domain-pascal-h7ex.
fn leaves_set(p: &Program, e: &SExpr, top: i64) -> bool {
    let within = |lo: i64, hi: i64| lo >= 0 && hi <= top;
    if let Some((x, mask)) = masked(e) {
        if p.types.size(x.ty) <= 2 && within(0, mask) {
            return false;
        }
    }
    !p.types
        .ordinal_range(e.ty)
        .is_some_and(|(lo, hi)| within(lo, hi))
}

/// A one-word set value `e` assigned to a one-byte set (codegen-patterns
/// 5.1, "One-byte sets"): its low byte, members 8..15 dropped (a `set of
/// 0..15` value with such members is outside the target's type; the
/// image does not check).  A function result, `move.b D0,<ea>`
/// (acl_$convert_image 0xE44F56 and acl_$expand_default_acl 0xE45A50,
/// `acl_$rights_t(acl_$convert_rights(...))` in ../source's reading); a
/// word in memory, its low byte read in place (acl_$find_acl_slot
/// 0xE45F24 `move.b (2061,A2),(27,A1)`, a unit array element's word field
/// at 0x80C, through a type transfer).  Refused: any other value (a
/// computed word set: no site), a volatile word, and a local or value
/// parameter of the routine (`Addr::Frame`: which of them the selector
/// holds in a register is decided later, and neither a held one nor one
/// in the frame has a site).
fn byte_set_narrow(p: &Program, e: &SExpr) -> Res<Expr> {
    let v = set_value(p, e, scalar_of(p, e)?)?;
    let byte = Scalar::unsigned(Width::Byte);
    let call = |x: &Expr| matches!(x, Expr::Call { .. });
    match &v {
        // Best effort (bead domain-pascal-5kgg): the word's low byte,
        // members 0..7, read whole (not in place: the local may be held in
        // a register).
        Expr::Load {
            addr: Addr::Frame(_),
            ..
        } => best_effort(
            e.span,
            "assigning a one-word set local or value parameter to a one-byte set (held in a \
             register or in the frame: no site; codegen-patterns 5.1, \"One-byte sets\") is",
        )
        .map(|()| Expr::Convert {
            value: Box::new(v.clone()),
            ty: byte,
            in_place: false,
        }),
        Expr::Load { addr, .. } if !matches!(addr, Addr::Volatile { .. }) => Ok(Expr::Convert {
            value: Box::new(v),
            ty: byte,
            in_place: true,
        }),
        x if call(x) || matches!(x, Expr::Convert { value, .. } if call(value)) => {
            Ok(Expr::Convert {
                value: Box::new(v),
                ty: byte,
                in_place: false,
            })
        }
        _ => best_effort(
            e.span,
            "assigning a one-word set that is not a function result or a word in memory to a \
             one-byte set (no site; codegen-patterns 5.1, \"One-byte sets\") is",
        )
        .map(|()| Expr::Convert {
            value: Box::new(v.clone()),
            ty: byte,
            in_place: false,
        }),
    }
}

/// `lhs in rhs` for a one-byte set (`[byte] set of 0..7`, ref 3.15.5
/// p. 3-61 and the owner's ruling, reference-clarifications "A size
/// attribute on a set type": member k is bit k of the byte): a constant
/// member, [`Expr::SetMember`] of byte width, which the selector tests
/// on the byte in memory (`btst #k,(d,An)`, the rule of codegen-patterns
/// 5.1 "`in` on sets in memory, constant member", whose last byte is here
/// the whole set).  Image: acl_$setids 0xE46B90 `btst.b #0,(-0x5d,A6)`
/// (`0 in attrs.obj_flags`), ACL_$MIN_RIGHTS 0xE46922 `btst.b
/// #4,(-0x14,A6)` (`4 in owner_rights`), APP_$RECEIVE's `btst.b
/// #3,(7,A3); sne` (`3 in hdr^.rh_flags_07`; ../source app/receive.pas).
/// A run-time member: the same node, which the selector tests with the
/// byte widened into a register (AREA's area_$free_slot_segments
/// 0xE08328..0xE0832E `clr.w D6; ...; move.b (A2),D6; btst.l D5,D6`), a
/// word element there.  Best effort (not byte-identical): a one-byte
/// element (char, `[byte]` subrange) is zero-extended to a word first, so
/// the register `btst` (bit mod 32) reads its value and not the bits
/// above it (no byte element of a byte set seen).
fn byte_set_member(p: &Program, lhs: &SExpr, rhs: &SExpr) -> Res<Expr> {
    if lhs.value.is_none() {
        best_effort(
            lhs.span,
            "`in` on a one-byte set with a run-time element (`clr.w; move.b; btst Dk,Dn` at \
             AREA's area_$free_slot_segments 0xE08328: not reproduced; codegen-patterns 5.1, \
             \"One-byte sets\") is",
        )?;
        if rhs.value.is_some() {
            return Err(unsupported(
                rhs.span,
                "`in` on a one-byte constant set (no site; codegen-patterns 5.1, \"One-byte \
                 sets\") is",
            ));
        }
        if p.types.is_boolean(lhs.ty) {
            // A boolean's true is 0xFF (ref 3.5.3), not its ordinal 1.
            return Err(unsupported(
                lhs.span,
                "`in` on a one-byte set with a boolean element is",
            ));
        }
        let mut elem = member_value(p, lhs)?;
        if elem.ty().width == Width::Byte {
            elem = convert(elem, Scalar::unsigned(Width::Word));
        }
        let guard = lhs.value.is_none()
            && leaves_set(p, lhs, last_member(p, rhs, Width::Byte));
        return Ok(Expr::SetMember {
            elem: Box::new(elem),
            set: Box::new(value_of(p, rhs)?),
            set_width: Width::Byte,
            guard,
        });
    }
    if rhs.value.is_some() {
        return Err(unsupported(
            rhs.span,
            "`in` on a one-byte constant set (no site; codegen-patterns 5.1, \"One-byte \
             sets\") is",
        ));
    }
    let elem = value_of(p, lhs)?;
    let guard =
        lhs.value.is_none() && leaves_set(p, lhs, last_member(p, rhs, Width::Byte));
    Ok(Expr::SetMember {
        elem: Box::new(elem),
        set: Box::new(value_of(p, rhs)?),
        set_width: Width::Byte,
        guard,
    })
}

/// `lhs in rhs` for a set field `rhs` of a packed record that is a bit
/// field ([`bit_field`]; ref 3.10.7 Table 3-3, p. 3-36: one bit per
/// element, member k at bit k of the field's value).  Best effort (not
/// byte-identical; bead domain-pascal-eoc6; no site seen):
/// - a constant member k: the member's bit read as a one-bit boolean
///   field, `btst #b` on the byte that holds it (the boolean field's form,
///   0xE16F0C `btst #4,(19,A2); sne D0`; bit 7 `tst.b`, 0xE066B2); a
///   member outside the field's bits is false;
/// - a run-time member: the field's value extracted into a register
///   ([`Expr::Bits`]) and `btst Dk,Dn` on it, as a one-byte set's
///   (AREA's area_$free_slot_segments 0xE0832E `btst D5,D6`); a byte
///   element zero-extended to a word first.
fn bit_field_member(p: &Program, lhs: &SExpr, rhs: &SExpr) -> Res<Expr> {
    let (addr, field) = bit_field(p, rhs)?.expect("a bit field");
    check_device_access(p, rhs, true)?;
    let ty = bit_field_type(p, rhs)?;
    if let Some(k) = lhs.value.as_ref().and_then(|v| v.ordinal()) {
        if k < 0 || k >= i64::from(field.width) {
            return Ok(Expr::Const {
                value: 0,
                ty: Scalar::BOOLEAN,
            });
        }
        let u = field.shift + k as u32;
        let byte = field.unit.bytes() - 1 - u / 8;
        return Ok(Expr::Bits {
            addr: addr.offset_by(byte as i32),
            field: BitField {
                unit: Width::Byte,
                shift: u % 8,
                width: 1,
            },
            ty: Scalar::BOOLEAN,
        });
    }
    if p.types.is_boolean(lhs.ty) {
        // A boolean's true is 0xFF (ref 3.5.3), not its ordinal 1.
        return Err(unsupported(
            lhs.span,
            "`in` on a packed set field with a boolean element is",
        ));
    }
    let mut elem = member_value(p, lhs)?;
    if elem.ty().width == Width::Byte {
        elem = convert(elem, Scalar::unsigned(Width::Word));
    }
    let guard = leaves_set(p, lhs, i64::from(field.width) - 1);
    Ok(Expr::SetMember {
        elem: Box::new(elem),
        set: Box::new(Expr::Bits { addr, field, ty }),
        set_width: ty.width,
        guard,
    })
}

/// Whether `e` is a set constructor of integers as `dpc-sema` types it
/// (`set_cons`: `set of 0..hi`, `hi` its largest member), not a constant
/// of a declared set type (`ws([1..10])`, a named constant of one).
/// **Limit:** a declared `set of 0..hi` constant whose largest member is
/// `hi` cannot be told from a constructor.
fn integer_constructor(p: &Program, e: &SExpr) -> bool {
    if matches!(e.kind, ExprKind::Transfer(_)) {
        return false;
    }
    let (TypeKind::Set { elem }, Some(ConstValue::Set(members))) = (p.types.kind(e.ty), &e.value)
    else {
        return false;
    };
    match p.types.kind(*elem) {
        TypeKind::Subrange { base, lo: 0, hi } => {
            matches!(p.types.kind(*base), TypeKind::Integer16) && members.iter().max() == Some(hi)
        }
        _ => false,
    }
}

/// A word subrange of integers from 0 or above (`0..10`).
fn unsigned_subrange(types: &TypeTable, ty: TypeId) -> bool {
    types.size(ty) == 2
        && types.is_integer(ty)
        && matches!(types.kind(ty), TypeKind::Subrange { lo, .. } if *lo >= 0)
}

/// A 2-byte subrange whose host is `integer32` (`0..65535`).
fn long_host_word(types: &TypeTable, ty: TypeId) -> bool {
    types.size(ty) == 2
        && matches!(types.kind(ty), TypeKind::Subrange { base, .. }
            if matches!(types.kind(*base), TypeKind::Integer32))
}

/// The frame temporary Rev 8.89 builds the register-sized set `[x]` of
/// type `ty` in ([`Expr::SetOf`]): where `x`'s type has values beyond the
/// set's bits, an `integer32` masked to them among them, `clr.l (-56,A6);
/// moveq #31,D5; sub.w D2,D5; bcs; lsr.w #3,D5; lea (-56,A6),A4; bset
/// D2,(0,A4,D5.w)` (lir_$reinitialize cc.a88k 0x248780; cc.m68k 0xBC6D8, a
/// set of 16; 8 sites in cc.m68k, 45 in cc.a88k).  A member within the set
/// by its type, or by a mask of a word or of a longword that is never
/// negative, is set in a register (bv_$set cc.a88k 0x224DCE `y & 31`, y
/// unsigned; opt_reachdef's `bset` and `bclr`, `i: 0..16#7FFFFFFF`).
/// Reported by domain-c, its gaps 105 and 110; beads domain-pascal-p7au5,
/// domain-pascal-h1p3a.  SR10.2's compiler builds both in a
/// register, with no check.
fn set_built(p: &Program, x: &SExpr, ty: Scalar) -> Option<Box<Addr>> {
    let top = ty.bytes() as i64 * 8 - 1;
    let within = |r: Option<(i64, i64)>| r.is_some_and(|(lo, hi)| lo >= 0 && hi <= top);
    let masked = masked(x).is_some_and(|(y, m)| {
        let positive = p.types.ordinal_range(y.ty).is_some_and(|(lo, _)| lo >= 0);
        m <= top && (p.types.size(y.ty) <= 2 || positive)
    });
    if !rev_8_89(p) || ty.width == Width::Byte || within(p.types.ordinal_range(x.ty)) || masked {
        return None;
    }
    Some(Box::new(real::pool_temp(ty.bytes())))
}

/// A run-time set member as a word (ref 3.9.3: ordinals 0..1023): an
/// enumeration or integer16 value as it is, a char byte zero-extended, a
/// boolean its ordinal ([`boolean_member`]).
fn set_element(p: &Program, x: &SExpr) -> Res<Expr> {
    let v = value_of(p, x)?;
    if p.types.is_boolean(x.ty) {
        return boolean_member(v, x.span);
    }
    match v.ty().width {
        // `abs` of a word (unsigned, codegen-patterns 8, "abs"): as a
        // signed word, an `integer`'s form (its values 0..32767 are the
        // same); best effort, not checked against the image (no `abs` set
        // member seen).
        Width::Word
            if matches!(
                v,
                Expr::Unary {
                    op: IrUnOp::Abs,
                    ..
                }
            ) =>
        {
            Ok(reinterpret(v, Scalar::signed(Width::Word)))
        }
        Width::Word => Ok(v),
        Width::Byte => Ok(convert(v, Scalar::unsigned(Width::Word))),
        // A longword expression whose low word [`narrow`] computes at the
        // word's width (ref 4.3.1, p. 4-5), the ordinal of a member
        // 0..1023: the bounds of SAU8 MST_$INIT's ranges, `pinteger`
        // sums, `move.w; add.w; subq.w #1` (0x3C33F0E..0x3C33F20,
        // 0x3C33F54..0x3C33F60; `region_$global_b + region_$global_b_size
        // - 1`, ../source mst/init.pas).
        Width::Long if narrow(&v, Scalar::signed(Width::Word)).is_some() => {
            Ok(narrow(&v, Scalar::signed(Width::Word)).expect("checked"))
        }
        // Best effort: the low word, the ordinal of a member 0..1023 (bead
        // domain-pascal-5kgg).
        Width::Long => best_effort(
            x.span,
            "a set member of a 4-byte type (narrowed to a word: not catalogued) is",
        )
        .map(|()| Expr::Convert {
            value: Box::new(v),
            ty: Scalar::unsigned(Width::Word),
            in_place: false,
        }),
        Width::Quad => Err(unsupported(x.span, "a pointer as a set member is")),
    }
}

/// `lhs in rhs` for a set of `bytes` bytes, more than a register holds,
/// in memory ([`Expr::SetMemberAt`]; codegen-patterns 5.1: the byte
/// `(bits-1 - k) >> 3` and `btst k` on it, MST_$ALLOC_ASID 0xE42D5C for 64
/// bits, the TTY module-local 0xE1B740..0xE1B750 for a `set of char`).
///
/// The image tests unguarded the elements whose every value is a member
/// of the set's bits (ref 3.9.3, p. 3-16: one bit per ordinal
/// 0..bits-1; a `char` in a 256-bit set at 0xE1B750, an ASID in a 64-bit
/// one at 0xE42D64), and an `integer` element of a set variable too
/// (MSG_$FORK 0xE73F2E..0xE73F40 `movea.l D4,A2; moveq #63,D1; move.w
/// (A2),D5; sub.w D5,D1; lsr.w #3,D1; lea (0x1d8,A0),A3; btst
/// D5,(0,A3,D1.w)`, its `in parent_asid: integer`, ../source
/// msg/fork.pas), but guards the elements of constant sets with `bcs` on
/// the subtraction and branches with `ble`/`bgt` after the `btst`
/// (NAME_$INIT 0xE31836..0xE3184A on a 96-bit set; UNMAP_CASE
/// 0xE54166..0xE54178): a constant set of more than a longword (a cell
/// in the code, UNMAP_CASE's `lea (d,PC)`) is refused.  Refused also: an
/// element of another type that reaches beyond the set's bits (no
/// site).
fn set_member_at(p: &Program, e: &SExpr, lhs: &SExpr, rhs: &SExpr, bytes: u32) -> Res<Expr> {
    let small = |p: &Program| p.types.ordinal_range(lhs.ty).is_some_and(|(lo, hi)| lo >= 0 && hi < 0x8000);
    if let (Some(ConstValue::Set(members)), None) = (&rhs.value, &lhs.value) {
        // A constant set: a cell in the code of the constructor's own size
        // (its high end, ref 3.9.3 p. 3-16), the test guarded by `bcs` on
        // the subtraction and the branch `ble`/`bgt` ([`Expr::SetMemberAt`]
        // on an [`Addr::Const`]): UNMAP_CASE 0xE54164..0xE54178 `clr.w D2;
        // moveq #95,D3; move.b D0,D2; sub.w D2,D3; bcs.s; lsr.w #3,D3; lea
        // (0xe543e0,PC),A3; btst D2,(0,A3,D3.w); ble.s` (a char in a
        // 96-bit constant), NAME_$INIT 0xE31836..0xE3184A.  The element's
        // size is the backend's concern: the MC68010 form takes only a
        // one-byte element (all the sites: chars), as the `ble`/`bgt`
        // after the borrow reads N, which is the borrow only while the
        // subtraction cannot overflow (codegen-patterns 5.1; `dpc-m68k`
        // `set_member_at`); the MC68020 form guards with `cmpi.l`/`bcs`
        // on the complemented element, any size (bead domain-pascal-bkjm).
        let Some(&hi) = members.iter().max() else {
            return Err(unsupported(e.span, "`in` on the constant `[]` is"));
        };
        let mut size = 2 * ((hi as u32 + 1).div_ceil(16));
        // The compilers up to mid-1988 size a constant set of chars by the char type,
        // 256 bits, whatever its members (Reported by ../source: SR9's
        // /com/lbr FIX_ONAME, pas 7.3808 dated 1987-10-21, `['a'..'z']` and
        // `['A'..'Z']` tables 32 bytes apart tested `move.w #255,D3; sub.w
        // D1,D3; lsr.w #3,D3; lea (tbl,PC),A1; btst D1,(0,A1,D3.w)`;
        // bind_sr9.7 binder.pas namechk, pas 7.3234 1987-10, six tests, tables
        // at 0x3D8, 0x3F8, 0x418, 0x438).
        if dates::char_sets_whole(p.compiler_date)
            && matches!(p.types.kind(lhs.ty), TypeKind::Char)
        {
            size = 32;
        }
        if size <= 4 {
            // Members 0..31 only, of a set type larger than a longword: a
            // longword constant, the element checked against 31, as of any
            // type that reaches beyond the set (Reported by domain-c,
            // DOMAIN C 6.9, an enumeration of 38 members, opt_livevar
            // assign_elim, cc.m68k 0xD744E `move.w (76,A3),D1; moveq
            // #31,D2; cmp.w D1,D2; bcs.s; move.l #2013265920,D2; btst
            // D1,D2`, and five more; the longword `clr.l D2; move.w
            // (8,A1),D2; moveq #31,D3; cmp.l D2,D3` of add_node 0xA2FA0 is
            // not reproduced; no kernel site; beads domain-pascal-nzrh,
            // -338r).
            let mask = members.iter().fold(0i64, |m, &k| m | (1i64 << k));
            let long = Scalar::unsigned(Width::Long);
            return Ok(Expr::SetMember {
                elem: Box::new(reinterpret(
                    set_element(p, lhs)?,
                    Scalar::unsigned(Width::Word),
                )),
                set: Box::new(Expr::Const {
                    value: imm_value(mask as u64, long),
                    ty: long,
                }),
                set_width: Width::Long,
                guard: leaves_set(p, lhs, 31),
            });
        }
        return Ok(Expr::SetMemberAt {
            elem: Box::new(set_element(p, lhs)?),
            small: small(p),
            set: Addr::Const(PoolConst {
                bytes: large_set_bytes(members, size, rhs.span)?,
                key: rhs.ty.0,
                symbol: None,
                text: None,
            }),
            bytes: size,
            // A constant that reaches the type's last value, rounded up to
            // words, has no range check in Rev 8.89 (Reported by domain-c,
            // DOMAIN C 6.9, its gap 70: an enumeration of 237 members is
            // tested unchecked against 239 in 31 of 31 tests, checked
            // against every smaller bound, over 500; one of 90 members 9 of
            // 9 at 95; bead domain-pascal-jrmql).
            covers: rev_8_89(p)
                && p.types
                    .ordinal_range(lhs.ty)
                    .is_some_and(|(l, h)| l >= 0 && h < i64::from(size) * 8),
        });
    }
    if rhs.value.is_some()
        || !matches!(
            rhs.kind,
            ExprKind::Var { .. }
                | ExprKind::Field { .. }
                | ExprKind::Deref(_)
                | ExprKind::Index { .. }
        )
    {
        return Err(unsupported(
            e.span,
            format!("`in` on a {bytes}-byte set that is not a variable is"),
        ));
    }
    if volatile_access(p, rhs).is_some() && !shared_set(p, rhs) {
        return Err(unsupported(
            e.span,
            format!("`in` on a volatile {bytes}-byte set in memory is"),
        ));
    }
    let bits = bytes as i64 * 8;
    let integer = matches!(p.types.kind(lhs.ty), TypeKind::Integer16)
        || matches!(p.types.kind(lhs.ty), TypeKind::Subrange { base, .. }
            if matches!(p.types.kind(*base), TypeKind::Integer16));
    match p.types.ordinal_range(lhs.ty) {
        Some((lo, hi)) if lo >= 0 && hi < bits => {}
        // Unguarded, as MSG_$FORK 0xE73F2E: an element outside the set's
        // bits reads a byte outside the set, as the original does.  The
        // image does not show the element's Pascal type, so the form stays
        // tracked under `--strict`.
        // 8.7(127) and 8.89 check it (`covers` below).
        _ if integer && checks_large_sets(p) => {}
        _ if integer => best_effort(
            e.span,
            format!(
                "`in` on a {bytes}-byte set with an `integer` element that may lie beyond its \
                 {bits} bits (unguarded, MSG_$FORK 0xE73F2E; an element outside reads outside \
                 the set; codegen-patterns 5.1) is"
            ),
        )?,
        // An element that can be read twice, not constant: guarded by a
        // range test first, `k <= bits-1` unsigned (negative values above
        // it), then the unguarded test on its low word, as `and then`.
        // Best effort (not byte-identical; bead domain-pascal-338r,
        // domain-c's gap 29; the image's guard on a set variable is not
        // catalogued, NAME_$INIT 0xE3183E guards a constant set; the
        // DOMAIN C compiler's sched.pas, reported: `cmpi #95` then the bit
        // test).
        _ if lhs.value.is_none() && plain_element(lhs) => {
            best_effort(
                e.span,
                format!(
                    "`in` on a {bytes}-byte set with an element whose type reaches beyond the \
                     set's {bits} bits (a range test, then the test; no site, codegen-patterns \
                     5.1) is"
                ),
            )?;
            let v = value_of(p, lhs)?;
            let range = Cond::Compare {
                op: Rel::Le,
                lhs: convert(v.clone(), Scalar::unsigned(Width::Long)),
                rhs: Expr::Const {
                    value: bits - 1,
                    ty: Scalar::unsigned(Width::Long),
                },
            };
            let member = Expr::SetMemberAt {
                elem: Box::new(convert(v, Scalar::unsigned(Width::Word))),
                set: addr_of(p, rhs)?,
                bytes,
                small: false,
                covers: true,
            };
            return Ok(Expr::Test(Box::new(Cond::AndThen(
                Box::new(range),
                Box::new(Cond::Test(member)),
            ))));
        }
        _ => {
            return Err(unsupported(
                e.span,
                format!(
                    "`in` on a {bytes}-byte set with an element whose type reaches beyond the \
                     set's {bits} bits (the guarded test, NAME_$INIT 0xE3183E, codegen-patterns \
                     5.1) is"
                ),
            ))
        }
    }
    if let Some(k) = lhs.value.as_ref().and_then(|v| v.ordinal()) {
        // A constant member: its bit on the byte that holds it, as a
        // boolean field (`btst #k mod 8`, `tst.b` for bit 7), the rule of
        // a constant member of a set in memory (codegen-patterns 5.1, "`in`
        // on sets in memory, constant member": the byte that holds bit k,
        // never renumbered; tty_$i_kill_line 0xE1B6B6 `btst
        // #2,(0x1f,A2)`).  Best effort (not byte-identical): no site on a
        // set of more than a longword.
        if !(0..bits).contains(&k) {
            return Err(unsupported(
                e.span,
                format!("`in` of a constant outside a {bytes}-byte set's {bits} bits is"),
            ));
        }
        best_effort(
            e.span,
            "`in` of a constant member of a set of more than a longword (no site; \
             codegen-patterns 5.1) is",
        )?;
        return Ok(Expr::Bits {
            addr: addr_of(p, rhs)?.offset_by(((bits - 1 - k) / 8) as i32),
            field: BitField {
                unit: Width::Byte,
                shift: (k % 8) as u32,
                width: 1,
            },
            ty: Scalar::BOOLEAN,
        });
    }
    Ok(Expr::SetMemberAt {
        elem: Box::new(set_element(p, lhs)?),
        set: addr_of(p, rhs)?,
        bytes,
        small: small(p),
        covers: !(checks_large_sets(p) && leaves_set(p, lhs, bits - 1)),
    })
}

/// The value of `e`.
/// Refuse a call (callee `c`) of a function whose result convention is
/// not known (`ResultReg::Unknown`: sets, reals, records other than
/// 4-byte ones; codegen-patterns 3), whether its value is used or
/// discarded (`discard`): such a result may need caller-provided storage,
/// so even a bare call could be wrong code.  Through a routine pointer the
/// template's result type decides, as `dpc_sema::conv::result_reg` does
/// for a routine (pointers, ordinals and sets of 2 or 4 bytes are known; a 4-byte record, known
/// for a routine, is refused through a pointer: no site).
/// A 4-byte array result, in D0 as a 4-byte record (`dpc_sema::conv::
/// result_reg`): best effort (not byte-identical; bead domain-pascal-338r,
/// domain-c's gap 33; no kernel site), at its definition and its calls.
fn array_result(p: &Program, ty: TypeId, span: Span) -> Res<()> {
    if matches!(p.types.kind(ty), TypeKind::Array { .. }) {
        best_effort(
            span,
            "a function returning a 4-byte array (in D0, as a 4-byte record; no kernel site, \
             codegen-patterns 3) is",
        )?;
    }
    Ok(())
}

fn refuse_unknown_result(p: &Program, c: &SCall, span: Span) -> Res<()> {
    if let SCallee::Routine(id) = &c.callee {
        if let Some(r) = &p.routine(*id).result {
            if r.reg == ResultReg::Record {
                array_result(p, r.ty, span)?;
            }
        }
    }
    let unknown = match &c.callee {
        SCallee::Routine(id) => p
            .routine(*id)
            .result
            .as_ref()
            .filter(|r| r.reg == ResultReg::Unknown)
            .map(|r| r.ty),
        SCallee::Pointer(x) => match p.types.kind(x.ty) {
            // On a target whose record results follow the platform's C
            // convention a call through a pointer returns a record as a
            // routine does (`dpc_sema::types::Signature::result_reg`),
            // and a real in a floating point register (aarch64, Apple's
            // arm64 ABI; owner, 2026-11-27).
            TypeKind::RoutinePointer(sig)
                if matches!(sig.result_reg, Some(ResultReg::Record | ResultReg::Hidden))
                    || (p.fp_args
                        && sig.result.is_some_and(|t| {
                            matches!(p.types.kind(p.types.canon(t)), TypeKind::Real { .. })
                        })) =>
            {
                None
            }
            TypeKind::RoutinePointer(sig) => {
                // A 4-byte record: in D0, as from a routine
                // (codegen-patterns 3, "Record results"; Verified:
                // /sys/hardcopy/prsvr 0xA014 `jsr (A2); addq.w #8,SP;
                // movea.l (28,A6),A0; move.l D0,(A0)`, a `status_$t`
                // through pr_$render^; bead domain-pascal-2vncs).
                let rec = |t: TypeId| {
                    matches!(p.types.kind(t), TypeKind::Record(_))
                        && matches!(p.types.size(t), 2 | 4)
                        && !sig.options.a0_return
                };
                // A set of one word or one longword: in D0, as from a
                // routine (`dpc_sema::conv::result_reg`; Reported by
                // ../source: SR10.2 /lib/streams ios_$inq_flags, the
                // manager's inq_obj_flags through its vector, `jsr (A4);
                // addq.w #8,SP; move.l D0,D2`).
                let reg_set = |t: TypeId| {
                    matches!(p.types.kind(t), TypeKind::Set { .. })
                        && matches!(p.types.size(t), 2 | 4)
                        && !sig.options.a0_return
                };
                sig.result.filter(|&t| {
                    !p.types.is_pointer(t)
                        && !p.types.is_ordinal(t)
                        && !p.types.is_error(t)
                        && !reg_set(t)
                        && !rec(t)
                })
            }
            _ => None,
        },
    };
    match unknown {
        Some(ty) => Err(Diagnostic::error(
            span,
            dpc_sema::conv::unknown_result_message(ty, &p.types),
        )),
        None => Ok(()),
    }
}

fn value_of(p: &Program, e: &SExpr) -> Res<Expr> {
    if let Some(v) = &e.value {
        return const_of(v, scalar_of(p, e)?, e.span);
    }
    if let ExprKind::Var { var, uplevel: 0 } = e.kind {
        let tmp = WITH_POINTERS.with(|ws| {
            let ws = ws.borrow();
            ws.iter().rev().find(|(v, _)| *v == var).map(|(_, a)| a.clone())
        });
        if let Some(addr) = tmp {
            return Ok(Expr::Load { addr, ty: ptr_ty() });
        }
    }
    if let Some(f) = with_field(e).filter(|_| p.types.is_pointer(e.ty)) {
        let tmp = WITH_FIELDS.with(|ws| {
            let ws = ws.borrow();
            ws.iter().rev().find(|(g, _)| *g == f).map(|(_, a)| a.clone())
        });
        if let Some(addr) = tmp {
            return Ok(Expr::Load { addr, ty: ptr_ty() });
        }
    }
    // A field of a function's record result that is the whole result (a
    // `status_$t`'s `all`): the result in its register, read as the field
    // (Reported by ../source: SR10.2 /com/send_alarm's send.pas,
    // `pfm_$cleanup(crec).all`).  Best effort: no image form compared.
    if let ExprKind::Field {
        base,
        offset: 0,
        bits,
        ..
    } = &e.kind
    {
        // A packed record's whole-bytes field too (status_$t's `all`, ref
        // 3.10.7 Table 3-3).
        let whole = bits.is_none_or(|b| b.whole_bytes() == Some(p.types.size(e.ty)));
        if whole
            && matches!(base.kind, ExprKind::Call { .. })
            && p.types.size(base.ty) == p.types.size(e.ty)
            && matches!(p.types.size(e.ty), 1 | 2 | 4)
        {
            best_effort(
                e.span,
                "a field of a function's record result that is the whole result (read from \
                 the result's register; no image form compared) is",
            )?;
            let ty = scalar_of(p, e)?;
            let v = value_of(p, base)?;
            return Ok(reinterpret(v, ty));
        }
    }
    if is_set(p, e.ty) && matches!(e.kind, ExprKind::SetCons(_) | ExprKind::Binary { .. }) {
        let ty = scalar_of(p, e)?;
        return set_value(p, e, ty);
    }
    if let Some((array, bytes, index, lo)) = bit_element(p, e)? {
        return Ok(Expr::BitElem {
            array,
            bytes,
            index: Box::new(index),
            lo,
        });
    }
    if let Some((addr, field)) = bit_field(p, e)? {
        check_device_access(p, e, true)?;
        let ty = bit_field_type(p, e)?;
        let (addr, field) = match device_word_field(p, e, &addr, field, ty) {
            Some(x) => x,
            None => {
                let f = word_sign_field(p, e, &addr, field, ty);
                (addr, f)
            }
        };
        let bits = Expr::Bits { addr, field, ty };
        if p.types.ordinal_range(e.ty).is_some_and(|(lo, _)| lo < 0) {
            let Expr::Bits { addr, field: f, .. } = &bits else { unreachable!() };
            let field = *f;
            if rev_8_89(p) && field.unit == Width::Byte && field.width < 8 {
                // Within a byte (Rev 8.89; Reported by domain-c): the byte,
                // the field shifted to its top unless it is there and
                // arithmetically back, then widened: `move.b (-12,A2),D0;
                // asr.b #3,D0; ext.w D0` (cc.m68k 0x045B3E, 0x04AFA2, 7
                // sites, cc.a88k the same), `lsl.b #4; asr.b #4; ext.w;
                // ext.l` (cc.a88k 0x230A8C), `asr.b #5; ext.w; ext.l`
                // (0x231140); bead domain-pascal-usjca.
                let byte = Scalar::signed(Width::Byte);
                let by = |op, lhs, n: u32| Expr::Binary {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(Expr::Const {
                        value: i64::from(n),
                        ty: Scalar::signed(Width::Word),
                    }),
                    ty: byte,
                };
                let mut v = Expr::Load { addr: addr.clone(), ty: byte };
                let up = 8 - field.shift - field.width;
                if up > 0 {
                    v = by(IrBinOp::Shl, v, up);
                }
                return Ok(convert(by(IrBinOp::Ashr, v, 8 - field.width), ty));
            }
            if rev_8_89(p) {
                best_effort(e.span, SIGNED_FIELD)?;
            }
            // Best effort (not byte-identical; bead domain-pascal-eoc6): a
            // field of a subrange with negative values (ref Figure 3-17,
            // p. 3-37: two's complement, `-100..40`) has no site.  Its
            // bits zero-extended, then shifted to the top of the value
            // and arithmetically back, `lsl` then `asr` (ref p. 4-29
            // `arshft`), which extends the field's sign bit.
            let n = 8 * ty.bytes() - field.width;
            if n == 0 {
                return Ok(bits);
            }
            let count = Expr::Const {
                value: i64::from(n),
                ty: Scalar::signed(Width::Word),
            };
            return Ok(Expr::Binary {
                op: IrBinOp::Ashr,
                lhs: Box::new(Expr::Binary {
                    op: IrBinOp::Shl,
                    lhs: Box::new(bits),
                    rhs: Box::new(count.clone()),
                    ty,
                }),
                rhs: Box::new(count),
                ty,
            });
        }
        return Ok(bits);
    }
    match &e.kind {
        ExprKind::Var { .. }
        | ExprKind::Field { .. }
        | ExprKind::Deref(_)
        | ExprKind::WithRecord(_) => Ok(Expr::Load {
            addr: access_of(p, e, true)?,
            ty: scalar_of(p, e)?,
        }),
        // `addr(x)` (ref p. 4-13): the address of the variable as a value.
        ExprKind::Builtin {
            builtin: Builtin::Addr,
            args,
        } => Ok(Expr::AddrOf(addr_of(p, &args[0])?)),
        ExprKind::Builtin {
            builtin: Builtin::Eof,
            args,
        } => write::eof(p, e, "PAS_$EOF", args.first()),
        ExprKind::Builtin {
            builtin: Builtin::Eoln,
            args,
        } => write::eof(p, e, "PAS_$EOLN", args.first()),
        ExprKind::Index { .. } => Ok(Expr::Load {
            addr: access_of(p, e, true)?,
            ty: scalar_of(p, e)?,
        }),
        ExprKind::Binary { op, lhs, rhs } => binary(p, e, *op, lhs, rhs),
        ExprKind::Unary { op, operand } => {
            let ty = scalar_of(p, e)?;
            let op = match op {
                UnOp::Neg => IrUnOp::Neg,
                UnOp::BitNot => IrUnOp::Not,
                UnOp::Plus => return Ok(convert(value_of(p, operand)?, ty)),
                // `not b` as a value: a condition materialised.
                UnOp::Not => return Ok(Expr::Test(Box::new(cond_of(p, e)?))),
            };
            Ok(Expr::Unary {
                op,
                operand: Box::new(convert(value_of(p, operand)?, ty)),
                ty,
            })
        }
        ExprKind::Builtin { builtin, args } => builtin_value(p, e, *builtin, args),
        // `addr(r)` of a routine (ref p. 4-145): its symbol's address, an
        // absolute operand like another unit's variable (codegen-patterns
        // 1.6: ATBUS_ 0xE0AB36 `move.l #DISK_INTERRUPT,-(SP)`, MAC_OS
        // 0xE0B9A8 `move.l #MAC_$DEMUX,(-8,A6)`, PROC1_ 0xE14B7A `move.l
        // #PROC1_$TS_END_CALLBACK,(24,A2)`).
        // Position-independent: the routine's cell's value (`move.l
        // (-n,A5),...`; ../source evidence/com/pic-survey).
        ExprKind::RoutineAddr(r) if p.routine(*r).parent.is_some() => nested::pointer(p, *r, e.span),
        ExprKind::RoutineAddr(r) if p.pic && pic_region_has(&p.routine(*r).symbol) => {
            Ok(Expr::Load {
                addr: Addr::Static(pic_cell_offset(&p.routine(*r).symbol).expect("a cell")),
                ty: ptr_scalar(p),
            })
        }
        ExprKind::RoutineAddr(r) => Ok(Expr::AddrOf(Addr::Symbol {
            name: p.routine(*r).symbol.clone(),
            offset: 0,
        })),
        ExprKind::Transfer(x) => transfer(p, e, x),
        ExprKind::Call(_) if hidden_call(p, e).is_some() => {
            Err(unsupported(e.span, HIDDEN_CALL_USE))
        }
        ExprKind::Call(c) => {
            // A pointer result comes back in A0 (ref 5.5.10, p. 5-20;
            // codegen-patterns 3, "Pointer results"); the caller reads it
            // there (codegen-patterns 3, "Callers of pointer functions":
            // MST_$MAPS 0xE439C8 `move.l A0,(-4,A6)`).  `d0_return` puts
            // it in D0 too, where the caller reads it like a data result
            // (no compiled site; ref 5.5.10).
            refuse_unknown_result(p, c, e.span)?;
            let reg = match &c.callee {
                SCallee::Routine(id) => match p.routine(*id).result.as_ref().map(|r| r.reg) {
                    Some(ResultReg::Address) => ResultClass::Address,
                    // Under `a0_return` too, the caller reads A0
                    // (reported, not the kernel: SR10.2 /etc/invol
                    // 0x82E4 `move.l A0,(72,A5)` after ms_$crtemp,
                    // `options(extern, a0_return, d0_return)` in
                    // ms.ins.pas; bead domain-pascal-hi5e).
                    Some(ResultReg::AddressAndData) if p.routine(*id).options.a0_return => {
                        ResultClass::Address
                    }
                    Some(ResultReg::AddressAndData) => ResultClass::AddressAndData,
                    _ => ResultClass::Data,
                },
                // Through a routine pointer: data results come back in D0
                // like a routine's (TTY_$I_ERR 0xE1BE22 `move.l D0,(-4,A6)`
                // after `jsr (A1)`; IO_$MAP_CSR 0xE1A8CC `move.l D0,D4`).
                // A pointer result: in D0 under the pointer type's
                // `d0_return` (the DOMAIN C compiler's
                // PDS_$CREATE_SYMBOLS_SECTIONS, cc.a88k 0x72A34 `jsr (A0);
                // addq.w #4,SP; move.l D0,(1054,A2)`; bead
                // domain-pascal-tm13t), in A0 otherwise, the routine's own
                // convention (ref 5.5.10); that and `c_param` best effort
                // (not byte-identical; bead domain-pascal-338r, domain-c's
                // gap 36; no site).
                SCallee::Pointer(x) => {
                    if p.types.is_pointer(e.ty) {
                        let opts = match p.types.kind(x.ty) {
                            TypeKind::RoutinePointer(sig) => sig.options.clone(),
                            _ => Default::default(),
                        };
                        if !opts.d0_return {
                            best_effort(
                                e.span,
                                "a pointer result of a call through a routine pointer (read from \
                                 A0; no site) is",
                            )?;
                        }
                        let d0 = opts.d0_return || opts.c_param;
                        if d0 {
                            ResultClass::AddressAndData
                        } else {
                            ResultClass::Address
                        }
                    } else {
                        ResultClass::Data
                    }
                }
            };
            let ty = scalar_of(p, e)?;
            Ok(Expr::Call {
                call: call(p, c, e.span)?,
                ty,
                reg,
            })
        }
        _ => Err(unsupported(e.span, "this expression is")),
    }
}

/// A type transfer `T(x)` as a value (ref "Type Transfer Functions",
/// p. 4-197: "the type transfer function does not change any bits in the
/// argument.  Domain Pascal just 'sees' the argument as a value of the new
/// type.  The one exception is that integer subranges are always
/// compatible regardless of their sizes").
///
/// - Between integer types (subranges included) the value is converted as
///   in an assignment: widened by its own sign ([`convert`]), or computed
///   at the narrower width where [`narrow`] can (p. 4-198, `INTEGER16(x +
///   y) > 5` "ignores the possibility of integer overflow"); other
///   narrowings are refused (an assignment's further forms,
///   [`assign_convert`], have no transfer site catalogued).
/// - Otherwise the sizes are equal (`dpc-sema` checks it) and no code is
///   emitted: a load or a constant is retyped, any other value wrapped in
///   a [`Expr::Convert`] of the same width, which the selector evaluates
///   as its operand.  The register class follows the use: a pointer
///   computed in a data register is moved to an address register where it
///   is used as one (LOG_$READ's worker 0xE177D0..0xE177DA `move.l D1,D3;
///   add.l (0x14,A5),D3; movea.l D3,A1` for `univ_ptr(integer32(p) +
///   offset)`, p. 4-199's `UNIV_PTR(INTEGER32(namepointer) + 2)`;
///   codegen-patterns 5.2, "Pointer arithmetic").
///
/// In a `for` bound compared at its own value (not on the m68k), a target
/// looks through a conversion of the same width, which mixed operands get
/// too, and forms a word sum in more bits.  A transfer written there is
/// part of the value, `integer(len - 1)` a signed word: it goes through a
/// longword, which nothing looks through (bead domain-pascal-0rebz).
fn transfer(p: &Program, e: &SExpr, x: &SExpr) -> Res<Expr> {
    let v = transfer_value(p, e, x)?;
    let ty = v.ty();
    let formed = match &v {
        Expr::Binary { .. } | Expr::Unary { .. } => true,
        Expr::Convert { value, .. } => value.ty().bytes() == ty.bytes(),
        _ => false,
    };
    if !(formed && ty.bytes() <= 2 && !ty.pointer && EXACT_BOUND.with(|b| b.get())) {
        return Ok(v);
    }
    let through = |value, ty| Expr::Convert {
        value: Box::new(value),
        ty,
        in_place: false,
    };
    Ok(through(through(v, Scalar::signed(Width::Long)), ty))
}

/// [`transfer`], the value alone.
fn transfer_value(p: &Program, e: &SExpr, x: &SExpr) -> Res<Expr> {
    let ty = scalar_of(p, e)?;
    let v = value_of(p, x)?;
    if v.ty().width != ty.width {
        // Only between integers (dpc-sema checks the sizes otherwise).
        if v.ty().bytes() < ty.bytes() {
            // `linteger(x)`, x a word variable of a range from 0 or above:
            // widened with zeros, `clr.l; move.w` (PMAP_$INIT_WS_SCAN
            // 0xE1467E, a `0..64`; Reported by ../source at five more
            // sites; bead domain-pascal-m9nns).  `integer32(x)` keeps
            // `ext.l`: no site of a range below 32768 tells.
            let word = Scalar::integer(Width::Word, Sign::Unsigned);
            let zeros = ty.width == Width::Long
                && ty.sign == Sign::Unsigned
                && !ty.pointer
                && v.ty() == Scalar::signed(Width::Word)
                && matches!(x.kind, ExprKind::Var { .. })
                && p.types.ordinal_range(x.ty).is_some_and(|(lo, _)| lo >= 0);
            return Ok(convert(if zeros { reinterpret(v, word) } else { v }, ty));
        }
        if let Some(n) = narrow(&v, ty) {
            // The low-order part is the value: widened again it is
            // extended, not computed at the wider width.  The same-type
            // [`Expr::Convert`] tells [`convert`] so, until
            // [`drop_transfer_marks`].
            return Ok(match n {
                Expr::Binary { .. } | Expr::Unary { .. } | Expr::Convert { .. } => Expr::Convert {
                    value: Box::new(n),
                    ty,
                    in_place: false,
                },
                n => n,
            });
        }
        best_effort(
            e.span,
            format!(
                "a type transfer of a {}-byte integer to a {}-byte one (narrowing, as in an \
                 assignment) is",
                v.ty().bytes(),
                ty.bytes()
            ),
        )?;
        return Ok(Expr::Convert {
            value: Box::new(v),
            ty,
            in_place: false,
        });
    }
    // `integer(x - y)` is the 16-bit difference (p. 4-198), also where it
    // is then widened: the mark again (bead domain-pascal-3rzu).
    let word_result = !ty.pointer
        && ty.bytes() < 4
        && v.ty() == ty
        && matches!(
            v,
            Expr::Binary {
                op: IrBinOp::Add | IrBinOp::Sub | IrBinOp::Mul,
                ..
            } | Expr::Unary {
                op: IrUnOp::Neg | IrUnOp::Sqr,
                ..
            }
        );
    if word_result {
        return Ok(Expr::Convert {
            value: Box::new(v),
            ty,
            in_place: false,
        });
    }
    Ok(reinterpret(v, ty))
}

/// `v` read as a value of type `ty` of the same width (another sign or
/// class): no code; a load or a constant is retyped, any other value
/// wrapped in a [`Expr::Convert`] of the same width, which the selector
/// evaluates as its operand.
fn reinterpret(v: Expr, ty: Scalar) -> Expr {
    match v {
        Expr::Const { value, .. } => Expr::Const { value, ty },
        Expr::Load { addr, .. } => Expr::Load { addr, ty },
        // A result in A0 (`a0_return`, ref 5.5.11 p. 5-20, or a pointer
        // function) read as another 4-byte type: still the call's A0, so
        // the call is retyped, and its callers see the usual A0 forms
        // (`p := ptr_t(f(...))` for an integer `a0_return` function `f`
        // is `movea.l A0,An`, TTY_$I_SET_RAW 0xE673CC; bead
        // domain-pascal-yzxr).
        Expr::Call {
            call,
            reg: ResultClass::Address,
            ..
        } => Expr::Call {
            call,
            ty,
            reg: ResultClass::Address,
        },
        v if v.ty() == ty => v,
        Expr::Convert { value, .. } if value.ty() == ty => *value,
        v => {
            debug_assert_eq!(v.ty().width, ty.width, "same width only");
            Expr::Convert {
                value: Box::new(v),
                ty,
                in_place: false,
            }
        }
    }
}

/// Whether `a * b` is an unsigned byte widened to a word times a constant,
/// the product at most 65535.
fn byte_product(a: &Expr, b: &Expr) -> bool {
    let byte = |x: &Expr| {
        matches!(x, Expr::Convert { value, ty, .. } if ty.width == Width::Word
            && value.ty().width == Width::Byte && value.ty().sign == Sign::Unsigned)
    };
    let small = |x: &Expr| matches!(x, Expr::Const { value, .. } if (0..=257).contains(value));
    (byte(a) && small(b)) || (small(a) && byte(b))
}

/// `v` as a value of type `ty`: a constant retyped, a value of another
/// width or sign wrapped in [`Expr::Convert`].
///
/// A sum, difference, product or negation widened is computed at the wider
/// width, its operands widened first (ref 4.3.1, p. 4-5: "The compiler
/// computes operands smaller than 32 bits with 32 bits of precision when
/// necessary to achieve correct arithmetic"; widening the word result
/// would lose the carry).  Image: 0xE0863C..0xE08642 `move.w D3,D2; ext.l
/// D3; subq.l #2,D3; move.l D3,(-176,A6)`; 0xE69568..0xE6956E `move.w
/// (-20,A2),D5; ext.l D5; addq.l #1,D5` (a longword argument);
/// 0xE07442..0xE0744A `ext.l D6; lsl.l #2,D6; move.l D6,D7; add.l D7,D7`
/// (×12 at the longword width).  No word `add`/`sub`/`mul` result is
/// widened with `ext.l` in 0xE00800..0xE88834 (review survey: what writes
/// the register an `ext.l` extends is a `move.w` ×355, `andi.w` ×2,
/// `asr.w`, `subq.w` before a `divs.w`, `divs.w`).  The bit operators,
/// `div`, `mod` and `arshft` give the same value either way and stay as
/// they are; `lshft` and `rshft` are longwords already ([`builtin_value`]).
fn convert(v: Expr, ty: Scalar) -> Expr {
    match v {
        _ if v.ty() == ty => v,
        Expr::Const { value, .. } => Expr::Const { value, ty },
        // A byte of 0..255 times a constant, the product within an
        // unsigned word: formed in words and zero-extended (Reported by
        // domain-c, cc.a88k 0x26CA02, 53 of 53 places: `clr.w D0; move.b
        // (A3),D0; lsl.w #2,D0; move.w D0,D1; add.w D1,D1; add.w D1,D0;
        // clr.l D1; move.w D0,D1` for `num * 12`; bead
        // domain-pascal-kwgn4).
        Expr::Binary {
            op: IrBinOp::Mul,
            lhs,
            rhs,
            ty: t,
        } if ty.width == Width::Long && t.width == Width::Word && byte_product(&lhs, &rhs) => {
            Expr::Convert {
                value: Box::new(Expr::Binary {
                    op: IrBinOp::Mul,
                    lhs,
                    rhs,
                    ty: Scalar::unsigned(Width::Word),
                }),
                ty,
                in_place: false,
            }
        }
        Expr::Binary {
            op: op @ (IrBinOp::Add | IrBinOp::Sub | IrBinOp::Mul),
            lhs,
            rhs,
            ty: t,
        } if ty.bytes() > t.bytes() => Expr::Binary {
            op,
            lhs: Box::new(convert(*lhs, ty)),
            rhs: Box::new(convert(*rhs, ty)),
            ty,
        },
        Expr::Unary {
            op: op @ (IrUnOp::Neg | IrUnOp::Sqr),
            operand,
            ty: t,
        } if ty.bytes() > t.bytes() => Expr::Unary {
            op,
            operand: Box::new(convert(*operand, ty)),
            ty,
        },
        // `abs` of a sum, difference or product, widened: the operation
        // computed at the wider width and `abs` there (SUMA_$RCV
        // 0xE1ADCA..0xE1ADDA `clr.l D3; move.b (0x20,A5),D3b; clr.l D0;
        // move.b (0x10,A5),D0b; sub.l D3,D0; bpl.b; neg.l D0`, the same at
        // 0xE1ADF6..0xE1AE06: `abs` of a difference of two bytes compared
        // with a longword; codegen-patterns 8, "abs"), as for `-x` above.
        // The image's operand order there (the subtrahend first) and its
        // bytes zero-extended straight to longwords are not reproduced:
        // best effort, bead domain-pascal-r7hn.  [`narrow`] takes it back
        // to the narrower width (TPAD_$DATA 0xE69624..0xE69638, SMD_$BLT
        // 0xE6EDA2: word `muls.w`/`sub.w` under a word `abs`).  `abs` of
        // any other value is widened after it, by the result's sign
        // (zeros: TPAD_$DATA 0xE69284 `clr.l D0; ...; move.w D5w,D0w`).
        Expr::Unary {
            op: IrUnOp::Abs,
            operand,
            ty: t,
        } if ty.bytes() > t.bytes()
            && matches!(
                *operand,
                Expr::Binary {
                    op: IrBinOp::Add | IrBinOp::Sub | IrBinOp::Mul,
                    ..
                }
            ) =>
        {
            let wide = Scalar {
                width: ty.width,
                ..operand.ty()
            };
            // The provenance mark [`narrow`] needs to take it back: a
            // same-type [`Expr::Convert`] (which [`reinterpret`] never
            // makes) around the widened `abs`.
            Expr::Convert {
                value: Box::new(Expr::Unary {
                    op: IrUnOp::Abs,
                    operand: Box::new(convert(*operand, wide)),
                    ty,
                }),
                ty,
                in_place: false,
            }
        }
        // The quotient of a word sum, difference or product, divided in 32
        // bits and narrowed ([`binary`]): the longword one
        // (ref 4.3.1, p. 4-5; Reported by ../source: /lib/gprlib fill
        // gpr_$$clip_trap_list 0x57B22..0x57B30, M$DIS$LLW for an integer32
        // `x := (a * b + ... + height div 2) div height`, where `divs.w`
        // would leave the dividend if the quotient did not fit a word; gap
        // 162, bead domain-pascal-6b7p; by a power of two gsr_$$wide_arc
        // 0x382E8, gap 76, bead domain-pascal-2z2a).  A remainder
        // fits the word its divisor is, and the image uses it as a word
        // (CAL_$WEEKDAY 0xE686C0).
        Expr::Convert {
            value,
            ty: t,
            in_place: false,
        } if ty.width == Width::Long
            && t.width == Width::Word
            && value.ty().width == Width::Long
            && matches!(
                *value,
                Expr::Binary {
                    op: IrBinOp::Div,
                    ..
                }
            ) =>
        {
            reinterpret(*value, ty)
        }
        v => Expr::Convert {
            value: Box::new(v),
            ty,
            in_place: false,
        },
    }
}

/// An operand of an integer operator, converted to the operation's type
/// `ty` (ref 4.3.1, p. 4-5: integer16 operands are expanded to 32 bits
/// when the operation is done in 32 bits).
fn operand(p: &Program, x: &SExpr, ty: Scalar) -> Res<Expr> {
    match &x.value {
        Some(v) => {
            let c = const_of(v, ty, x.span)?;
            let Expr::Const { value, .. } = c else {
                unreachable!()
            };
            if !fits(value, ty) {
                return Err(unsupported(
                    x.span,
                    "a constant operand outside the operation's type is",
                ));
            }
            Ok(c)
        }
        None => {
            let v = value_of(p, x)?;
            // An integer of the operation's width and another sign (a
            // `0..2147483647` operand of a signed `-`, `u - 1`): read as
            // it is, a load retyped, so that the forms that take a
            // variable as an operand still match it (`subq.l #1,<ea>`,
            // [`convert`] would wrap it in a `Convert`).
            if v.ty().width == ty.width && !v.ty().pointer && !ty.pointer {
                Ok(reinterpret(v, ty))
            } else {
                Ok(convert(v, ty))
            }
        }
    }
}

/// Whether `ty` is a non-negative subrange of `integer` stored in a word
/// (`0..32767`).
fn non_negative_word(p: &Program, ty: TypeId) -> bool {
    matches!(p.types.kind(ty), TypeKind::Subrange { base, lo, .. }
        if *lo >= 0 && matches!(p.types.kind(*base), TypeKind::Integer16))
        && p.types.size(ty) == 2
}

/// `v`, the value of `x`, to be widened: a word variable of a non-negative
/// subrange of `integer` (`0..32767`) read as the unsigned word it is
/// ("Max", p. 4-111), and such operands of a word sum, difference or
/// product.  Reported by domain-c, cc.m68k put_name 0xA7130 `clr.l D0;
/// move.w (16,A2),D0` of a string's length, which strings idntk 0x98A0C
/// and token strtk 0x99132 compare with an `integer` as a word (a
/// `0..65535` one is widened there, 0xD706C); 26 such widenings, none with
/// `ext.l`.
///
/// A product of two such values, or of one and a constant, is an unsigned
/// one, `mulu.w`: MST_$PRE_INIT's `asid * 30464` (Reported by ../source);
/// with an `integer` it stays `muls.w`, both factors sign-extended (the
/// values are the same).
fn widen(p: &Program, x: &SExpr, v: Expr, ty: Scalar) -> Expr {
    let word = Scalar::signed(Width::Word);
    let unsigned = Scalar::integer(Width::Word, Sign::Unsigned);
    let plain = |x: &SExpr, v: &Expr| {
        matches!(v, Expr::Load { .. }) && v.ty() == word && non_negative_word(p, x.ty)
    };
    if v.ty() != word || ty.width != Width::Long {
        return convert(v, ty);
    }
    if plain(x, &v) {
        return convert(reinterpret(v, unsigned), ty);
    }
    // `ord` of an enumerated value, never negative either (Reported by
    // domain-c, its gap 120: cc.a88k 0x69D1A, cc.m68k 0x81772 `clr.l;
    // move.w`; bead domain-pascal-z0mh0).
    if matches!(&x.kind, ExprKind::Builtin { builtin: Builtin::Ord, args }
        if args.len() == 1 && matches!(p.types.kind(p.types.canon(args[0].ty)), TypeKind::Enum { .. }))
    {
        if let Expr::Convert { value, in_place: false, .. } = &v {
            if matches!(**value, Expr::Load { .. }) && value.ty().width == Width::Word {
                return convert(reinterpret((**value).clone(), unsigned), ty);
            }
        }
        if matches!(v, Expr::Load { .. }) {
            return convert(reinterpret(v, unsigned), ty);
        }
    }
    match (v, &x.kind) {
        (
            Expr::Binary {
                op: op @ (IrBinOp::Add | IrBinOp::Sub),
                lhs,
                rhs,
                ..
            },
            ExprKind::Binary { lhs: a, rhs: b, .. },
        ) => Expr::Binary {
            op,
            lhs: Box::new(widen(p, a, *lhs, ty)),
            rhs: Box::new(widen(p, b, *rhs, ty)),
            ty,
        },
        (
            Expr::Binary {
                op: IrBinOp::Mul,
                lhs,
                rhs,
                ..
            },
            ExprKind::Binary { lhs: a, rhs: b, .. },
        ) if [(a, &lhs), (b, &rhs)].into_iter().all(|(x, v)| {
            plain(x, v) || matches!(&**v, Expr::Const { value, .. } if *value >= 0)
        }) =>
        {
            let long = Scalar::integer(Width::Long, Sign::Unsigned);
            let side = |v: Expr| convert(reinterpret(v, unsigned), long);
            let product = Expr::Binary {
                op: IrBinOp::Mul,
                lhs: Box::new(side(*lhs)),
                rhs: Box::new(side(*rhs)),
                ty: long,
            };
            reinterpret(product, ty)
        }
        (v, _) => convert(v, ty),
    }
}

/// `lhs op rhs` as a value.
fn binary(p: &Program, e: &SExpr, op: BinOp, lhs: &SExpr, rhs: &SExpr) -> Res<Expr> {
    if op == BinOp::BitAnd {
        // `rshft(w, 8) & c` of a `0..65535` word: DISK_'s module-local
        // 0xE6C55C reads the word's high byte, `moveq #7,D3; and.b
        // (-0x22,A3),D3b` (`../source`'s `rshft(part_dev[part], 8) & 7`),
        // while module-local 0xE1101E and 0xE11164 shift a loaded word,
        // `move.w (d,A2),Dn; lsr.w #8,Dn; andi.w #0xf8,Dn` (operand types
        // not known).  Which the original chose when is not settled (bead
        // domain-pascal-4rfc; codegen-patterns 8, "Shifts of an unsigned
        // word").
        let by8 = |x: &SExpr| {
            widened_unsigned_shift(p, x)
                && matches!(&x.kind, ExprKind::Builtin { builtin: Builtin::Rshft, args }
                    if args[1].value.as_ref().and_then(|v| v.ordinal()) == Some(8))
        };
        if (by8(lhs) && rhs.value.is_some()) || (by8(rhs) && lhs.value.is_some()) {
            best_effort(
                e.span,
                "`rshft(w, 8) & c` of a `0..65535` word (its high byte read, 0xE6C55C, or the \
                 word shifted, 0xE1101E: not settled) is",
            )?;
        }
    }
    let op = match op {
        BinOp::Add => IrBinOp::Add,
        BinOp::Sub => IrBinOp::Sub,
        BinOp::Mul => IrBinOp::Mul,
        BinOp::Div => IrBinOp::Div,
        BinOp::Mod => IrBinOp::Mod,
        BinOp::BitAnd => IrBinOp::And,
        BinOp::BitOr => IrBinOp::Or,
        // cc.a88k 0x2810EC `cmpi.w #75,D0; beq; cmpi.w #161,D0; beq; cmpi.w
        // #144,D0; bne; st D2; bra; clr.b D2`.
        BinOp::In if rev_8_89(p) && few_members(p, lhs, rhs).is_some() => {
            return Ok(Expr::Test(Box::new(cond_of(p, e)?)));
        }
        BinOp::In if bit_field(p, rhs)?.is_some() => {
            return bit_field_member(p, lhs, rhs);
        }
        BinOp::In => {
            // codegen-patterns 5.1: a set that fits in a register (one
            // word or one longword) is tested in a register (PROC1_$TST_LOCK
            // 0xE148DC `btst D0,D1`; REM_NAME_SERVER_LOCAL 0xE4A412..0xE4A41A
            // `move.w (22,A0),D0; btst #13,D0`).  Larger sets (byte-addressed
            // `btst`, MST_$ALLOC_ASID 0xE42D5C) are not implemented yet.
            let set_size = p.types.size(rhs.ty);
            let set_width = match set_size {
                1 => return byte_set_member(p, lhs, rhs),
                2 => Width::Word,
                4 => Width::Long,
                _ => return set_member_at(p, e, lhs, rhs, set_size),
            };
            return set_member(p, lhs, rhs, set_width);
        }
        BinOp::Eq
        | BinOp::Ne
        | BinOp::Lt
        | BinOp::Le
        | BinOp::Gt
        | BinOp::Ge
        | BinOp::AndThen
        | BinOp::OrElse
        | BinOp::And
        | BinOp::Or => return Ok(Expr::Test(Box::new(cond_of(p, e)?))),
        // `x ** y` of integers: the run time's m$eis$lll, both operands as
        // longwords (Reported by ../source: SR10.2 /lib/ftnlib
        // 0xBC94..0xBCA6 `move.w (-16,A6),D2; ext.l D2; move.l D2,-(SP);
        // pea (2).w; movea.l (-764,A5),A0; jsr (A0); addq.w #8,SP`, again
        // 0xBF20; bead domain-pascal-jpbco).  Its kernel module M$ARITH has
        // no such entry.
        BinOp::Pow => {
            let long = Scalar::signed(Width::Long);
            let arg = |x: &SExpr| -> Res<Arg> {
                Ok(Arg::Value {
                    value: convert(value_of(p, x)?, long),
                    slot: 4,
                })
            };
            return Ok(Expr::Call {
                call: Call {
                    callee: runtime_callee(p, "M$EIS$LLL"),
                    args: vec![arg(lhs)?, arg(rhs)?],
                    pad: 0,
                    link: None,
                    abi: None,
                    nosave: false,
                },
                ty: long,
                reg: ResultClass::Data,
            });
        }
        BinOp::RealDiv => return Err(unsupported(e.span, "this operator is")),
    };
    if !p.types.is_integer(e.ty) {
        // Set union, intersection and difference (codegen-patterns 5.1:
        // not catalogued).
        return Err(unsupported(e.span, "this operator on sets is"));
    }
    let mut ty = scalar_of(p, e)?;
    // The sum, product or bit combination of unsigned run-time values (or
    // of one and a non-negative constant) is unsigned: LOG_$READ's worker
    // compares `offset + actual_len^`, two `0..65535` words zero-extended
    // and added in 32 bits, with `bls` (0xE177B4..0xE177B8), as ref 4.3.3
    // (p. 4-6) says the compiler does for `div` and `mod` with such
    // operands.  **Uncertain:** one site; `-` is left signed (no site).
    // An `lshft`/`rshft` of an unsigned run-time value is one (its type,
    // `dpc-sema`'s `shift_result`): module-local 0xE09412..0xE0942A `clr.l
    // D2; clr.l D1; move.w D0w,D2w; move.w (A2),D1w; lsl.l #5,D1; add.l
    // D1,D2; ...; cmp.l D1,D2; bls` (`page + lshft(bste, 5)`).
    let unsigned_leaf = |x: &SExpr| match &x.value {
        Some(v) => v.ordinal().is_some_and(|n| n >= 0),
        None => sign_of(&p.types, x.ty) == Sign::Unsigned,
    };
    if matches!(op, IrBinOp::Add | IrBinOp::Mul | IrBinOp::And | IrBinOp::Or)
        && (lhs.value.is_none() || rhs.value.is_none())
        && unsigned_leaf(lhs)
        && unsigned_leaf(rhs)
    {
        ty.sign = Sign::Unsigned;
    }
    // A product of unsigned sums, products or quotients too
    // ([`unsigned_factor`]).
    if op == IrBinOp::Mul
        && (lhs.value.is_none() || rhs.value.is_none())
        && unsigned_factor(p, lhs)
        && unsigned_factor(p, rhs)
    {
        ty.sign = Sign::Unsigned;
    }
    if matches!(op, IrBinOp::Div | IrBinOp::Mod) {
        // Ref 4.3.3, pp. 4-6..4-7: div and mod are unsigned when both
        // operands are unsigned run-time values, or one is and the other
        // is a constant in 0..2147483647; signed otherwise (image:
        // `divu.w` and M$DIU/M$OIU on `0..65535` words, codegen-patterns
        // 8).
        // A `div` of an unsigned sum or product ([`unsigned_operand`]) is
        // unsigned (Uncertain; ../source finding 787): PMAP_$PURIFIER_L
        // 0xE1404E..0xE1405E `moveq #11,D4; add.l (MMAP_$WSL+0x70).l,D4`
        // then `M$DIU$LLW` by 12; PMAP_$PURIFIER_R 0xE1420A..0xE1421A
        // `(... + 5)`, `M$DIU$LLW` by 6; MST_$INIT 0xE30C9E..0xE30CAC a
        // product by 10, `M$DIU$LLW` by 100 (`0..2147483647` longwords);
        // DXM_$ADD_CALLBACK `clr.l D5; move.w D4,D5; addq.l #3,D5; lsr.l
        // #2,D5`; AST_$TOUCH_AREA `addi.l #256,D4; lsr.l #8,D4`;
        // RINGLOG_$LOGIT `addi.l #30,D2; lsr.l #1,D2`; FLP_$REVALIDATE
        // `lsl.l #2,D1; lsr.l #1,D1`; TTY_$I_CALC_COLUMN 0xE1B4DE.
        // A `mod` by a power of two keeps its operands' own types:
        // SMD_$LOC_EVENT 0xE6E9EC..0xE6E9FE zero-extends a word, adds 255
        // and calls `M$OIS$WLW` for `mod 256`.  By anything else, a sum is
        // taken unsigned as for `div` (Reported by ../source:
        // DIR_$OLD_RECLAIM_BLOCK 0xE54E84..0xE54E94 `andi.l #0xFFFF,D4;
        // addq.l #1,D4`, `M$OIU$WLW` by a word variable).
        // A `mod` of an unsigned quotient (or remainder) is unsigned too
        // (Reported by ../source: SR10.2 /com/pst's `(clk.low32 div 250)
        // mod 1000`, `linteger` = 0..2147483647, calls `m$oiu$wlw` after
        // `m$diu$llw`), where a sum keeps its own type (SMD_$LOC_EVENT,
        // above).
        // But a sum divided by a power of two is divided signed (Uncertain;
        // bead domain-pascal-svvnl): NET_IO_$COPY_PACKET 0xE0E538 `clr.l
        // D2; move.w D1,D2; addi.l #1023,D2; bpl; addi; asr.l` and
        // MST_$PRE_INIT 0xE30A76, zero-extended words.  Every unsigned
        // one is a plain `lsr.l`, which `rshft` gives too, and a divide
        // by another number keeps `M$DIU$LLW`.  Not Rev 8.89, whose images
        // have `lsr.l` at all 9 such sites (cc.a88k 0x210B5A).
        let power = !rev_8_89(p)
            && rhs
                .value
                .as_ref()
                .and_then(|v| v.ordinal())
                .is_some_and(|n| n > 1 && n & (n - 1) == 0);
        let sum_by_power = |x: &SExpr| {
            power
                && sign_of(&p.types, x.ty) == Sign::Signed
                && matches!(&x.kind, ExprKind::Binary { op: BinOp::Add, .. })
        };
        let runtime_unsigned = |x: &SExpr| {
            x.value.is_none()
                && if op == IrBinOp::Div || !power {
                    unsigned_operand(p, x) && !sum_by_power(x)
                } else {
                    sign_of(&p.types, x.ty) == Sign::Unsigned
                        || matches!(&x.kind, ExprKind::Binary {
                            op: BinOp::Div | BinOp::Mod, ..
                        } if unsigned_operand(p, x))
                        // A mask of an unsigned run-time value by a
                        // non-negative constant (Reported by ../source:
                        // SR10.2 /lib/kslib mbx_send's rand 0x8CD0..0x8CE8,
                        // `(clk.low32 & 16#FFFF) mod 100`, `linteger`,
                        // calls `m$oiu$wlw`).
                        || matches!(&x.kind, ExprKind::Binary {
                            op: BinOp::BitAnd, lhs: a, rhs: b
                        } if (a.value.is_none() || b.value.is_none())
                            && unsigned_leaf(a) && unsigned_leaf(b))
                }
        };
        let non_negative = |x: &SExpr| {
            x.value
                .as_ref()
                .and_then(|v| v.ordinal())
                .is_some_and(|n| (0..=0x7fff_ffff).contains(&n))
        };
        let unsigned = (runtime_unsigned(lhs) || non_negative(lhs))
            && (runtime_unsigned(rhs) || non_negative(rhs))
            && (lhs.value.is_none() || rhs.value.is_none());
        ty.sign = if unsigned {
            Sign::Unsigned
        } else {
            Sign::Signed
        };
        // A word sum, difference or product as the dividend is computed
        // in 32 bits (ref 4.3.1, p. 4-5), and the division with it:
        // CAL_$WEEKDAY 0xE686AE..0xE686C0 `move.w (A1),D0; ext.l D0;
        // addi.l #9,D0; ... jsr M$OIS$WLW` for `(month + 9) mod 12`,
        // 0xE686CC..0xE686D4 `ext.l D0; addq.l #2,D0; divs.w #5,D0`,
        // 0xE686DA..0xE686EE (a sum of two words + 1, `mod 7`, M$OIS$WLW);
        // RIP_$SERVER 0xE68AE2..0xE68AE8 `move.w D2,D5; ext.l D5; subq.l
        // #2,D5; divs.w #6,D5`; TPAD_$DATA 0xE69392..0xE6939A `muls.w`
        // then `divs.w #2200` (the 32-bit product divided).  The
        // quotient or remainder is narrowed back to the word (the
        // selector divides in place, `divs.w`, or calls M$ARITH,
        // codegen-patterns 8).  **Exception (Uncertain):** ACL_$INIT
        // 0xE31150..0xE3116E computes `(i + 1) mod 31` and `(31 + i - 1)
        // mod 31` in 16 bits (`addq.w`, then `ext.l; divs.w #31`), `i` the
        // index of a `for` loop over 0..30 whose range the compiler may
        // have known; `dpc` has no such `for` loops.
        let widened = matches!(
            &lhs.kind,
            ExprKind::Binary {
                op: BinOp::Add | BinOp::Sub | BinOp::Mul,
                ..
            }
        ) && lhs.value.is_none()
            && ty.width == Width::Word;
        if widened {
            let lty = Scalar::integer(Width::Long, ty.sign);
            return Ok(Expr::Convert {
                value: Box::new(Expr::Binary {
                    op,
                    lhs: Box::new(widen(p, lhs, value_of(p, lhs)?, lty)),
                    rhs: Box::new(operand(p, rhs, lty)?),
                    ty: lty,
                }),
                ty,
                in_place: false,
            });
        }
    }
    // Apollo's 8.7(10) compiler (and no other build seen) computes a word
    // run-time value plus or minus a constant in 32 bits, the word widened
    // by its sign (`move.w; ext.l; addq.l #k; move.w`) or with zeros for an
    // unsigned one (`clr.l D0; move.w; addq.l #k; move.w`), the result
    // narrowed where it is stored (Reported by ../source: the same
    // disk_passign.pas `assign` in /etc/chuvol 0x158A2, 8.7(10), `clr.l D0;
    // move.w (42,A2),D0; subq.l #1,D0; move.w D0,(64,A5)` against /etc/invol
    // 0x12AE6, 8.7(127), `subq.w #1,D0`; /com/rwmt 0x9B52 and 0xAB8E,
    // mtvol 0x822A and 0x826A, wbak 0xC222 and 0xDD9A; 44 signed and 23
    // unsigned sites, 34 word forms left).  A compound operand stays a word
    // sum (wbak allocate_entry 0xC0C0 `entry_info[etype].size + len + 6`,
    // its `+ 6` an `addq.w`).  Programs only, keyed on
    // `--compiler-revision=8.7.10`.
    if matches!(op, IrBinOp::Add | IrBinOp::Sub)
        && ty.width == Width::Word
        && p.is_program
        && p.compiler_revision.as_deref() == Some("8.7.10")
    {
        // `ord(c)` of a char variable, field or element: widened too, the
        // char zero-extended into the longword (Reported by ../source:
        // cmf get_merge_command 0x954C `clr.l D2; move.b (-24,A6),D2;
        // subi.l #97,D2`; rwmt rw_prompt 0x8B84, 0xA634, 0xA09C; mtvol
        // 0x83C0), except where the char is already in a register from a
        // char comparison (the selector's [`Function::wide_word_sums`]
        // rule: mtvol 0x8422, rldev 0x82BA `subi.w #48`).
        let ord_leaf = |x: &SExpr| {
            matches!(&x.kind, ExprKind::Builtin { builtin: Builtin::Ord, args }
                if args.len() == 1
                    && args[0].value.is_none()
                    && p.types.is_char(args[0].ty)
                    && matches!(args[0].kind, ExprKind::Var { .. } | ExprKind::Field { .. }
                        | ExprKind::Index { .. } | ExprKind::Deref(..))
                    && !access_of(p, &args[0], false).is_ok_and(|a| {
                        COMPARED_CHARS.with(|v| v.borrow().contains(&a))
                    }))
        };
        let leaf = |x: &SExpr| {
            ord_leaf(x) ||
            // A variable, field, element or pointee.
            x.value.is_none()
                && matches!(
                    x.kind,
                    ExprKind::Var { .. }
                        | ExprKind::Field { .. }
                        | ExprKind::Index { .. }
                        | ExprKind::Deref(..)
                )
                && p.types.is_integer(x.ty)
                && p.types.size(x.ty) == 2
        };
        // A literal or named constant: `sizeof` stays a word operation
        // (wbak setup_block_header `addi.w #14,(0xd58,A5)` for `bkcom.used
        // + sizeof(block_hdr_t)`; Reported by ../source).
        let k = |x: &SExpr| {
            x.value.is_some()
                && matches!(x.kind, ExprKind::Const | ExprKind::Builtin { builtin: Builtin::Ord, .. })
        };
        if (leaf(lhs) && k(rhs)) || (k(lhs) && leaf(rhs)) {
            let var = if lhs.value.is_none() { lhs } else { rhs };
            let lty = Scalar::integer(Width::Long, sign_of(&p.types, var.ty));
            // `ord(c)`: the char zero-extended straight into the longword
            // (`clr.l; move.b`).
            let wide = |x: &SExpr| -> Res<Expr> {
                match &x.kind {
                    ExprKind::Builtin { builtin: Builtin::Ord, args } if ord_leaf(x) => {
                        let c = value_of(p, &args[0])?;
                        Ok(convert(convert(c, Scalar::integer(Width::Long, Sign::Unsigned)), lty))
                    }
                    _ => operand(p, x, lty),
                }
            };
            let (l, r) = (wide(lhs)?, wide(rhs)?);
            // A variable addressed directly (the frame, the unit's data,
            // another unit's, or an element of one): one reached through a
            // pointer, an `in out` parameter's address among them, stays a
            // word operation (wbak append_name `addq.w #1,(A1)` for `len :=
            // len + 1`, appnum, next_pn_component; Reported by ../source).
            fn direct(a: &Addr) -> bool {
                match a {
                    Addr::Frame(o) => *o < 0,
                    Addr::Enclosing(_)
                    | Addr::Symbol { .. }
                    | Addr::Static(_)
                    | Addr::OtherStatic { .. } => true,
                    Addr::Index { base, .. } => direct(base),
                    _ => false,
                }
            }
            let v = if lhs.value.is_none() { &l } else { &r };
            let mut loaded = v;
            while let Expr::Convert { value, .. } = loaded {
                loaded = value;
            }
            if matches!(loaded, Expr::Load { addr, .. } if direct(addr)) {
                return Ok(Expr::Convert {
                    value: Box::new(Expr::Binary {
                        op,
                        lhs: Box::new(l),
                        rhs: Box::new(r),
                        ty: lty,
                    }),
                    ty,
                    in_place: false,
                });
            }
        }
    }
    // A product's or quotient's word stays as it is: M$ARITH takes it as a
    // word (db unwind_rfc 0x48DC6 `move.w (A0),-(SP)`, a `0..32767`).
    let side = |x: &SExpr| -> Res<Expr> {
        if matches!(op, IrBinOp::Add | IrBinOp::Sub) && ty.width == Width::Long && x.value.is_none() {
            let v = value_of(p, x)?;
            if v.ty() == Scalar::signed(Width::Word) {
                return Ok(widen(p, x, v, ty));
            }
        }
        operand(p, x, ty)
    };
    Ok(Expr::Binary {
        op,
        lhs: Box::new(side(lhs)?),
        rhs: Box::new(side(rhs)?),
        ty,
    })
}

/// In a program, an `if`'s condition that is a plain `or` of boolean
/// function calls (or its `not`), with no other operand: computed as a
/// value, each call's result but the last kept in a byte temporary of the
/// frame and combined from there, `move.b D0,(T1,A6); <call>; or.b
/// (T1,A6),D0; move.b D0,(T2,A6); <call>; or.b (T2,A6),D0` (Reported by
/// ../source: SR10.2 /com/dlf delete_file 0x8284; rwmt's six
/// `cl_$get_flag(..) or cl_$get_flag(..)` `move.b D0,(-4,A6); ...;
/// or.b (-4,A6),D0`; acl dolist_subs 0x8456, under `not`, through
/// (-280,A6)).  Gives the statements before the test and the test.
/// Not covered: rwmt's `move.b D0,D7` after the last `or.b`.
fn or_of_calls(p: &Program, cond: &SExpr) -> Res<Option<(Vec<Stmt>, Cond)>> {
    if !(p.is_program || p.program_forms) {
        return Ok(None);
    }
    let (negated, inner) = match &cond.kind {
        ExprKind::Unary { op: UnOp::Not, operand } => (true, &**operand),
        _ => (false, cond),
    };
    fn ops<'a>(e: &'a SExpr, out: &mut Vec<&'a SExpr>) {
        match &e.kind {
            ExprKind::Binary { op: BinOp::Or, lhs, rhs } => {
                ops(lhs, out);
                ops(rhs, out);
            }
            _ => out.push(e),
        }
    }
    let mut v = Vec::new();
    ops(inner, &mut v);
    if v.len() < 2
        || !v
            .iter()
            .all(|e| matches!(e.kind, ExprKind::Call { .. }) && p.types.is_boolean(e.ty))
    {
        return Ok(None);
    }
    let bty = Scalar::BOOLEAN;
    let mut pre = Vec::new();
    let mut acc: Option<Addr> = None;
    for (i, e) in v.iter().enumerate() {
        let call = value_of(p, e)?;
        let value = match acc.clone() {
            None => call,
            Some(t) => Expr::Test(Box::new(Cond::Or(
                Box::new(Cond::Test(call)),
                Box::new(Cond::Test(Expr::Load { addr: t, ty: bty })),
            ))),
        };
        if i == v.len() - 1 {
            let c = match value {
                Expr::Test(c) => *c,
                other => Cond::Test(other),
            };
            let c = if negated { Cond::Not(Box::new(c)) } else { c };
            return Ok(Some((pre, c)));
        }
        // A word slot of the statement's temporaries below the frame
        // ([`real::pool_temp`]), the byte in its high half: a new one for
        // each result in the builds up to March 1988 (dlf, v2050, linked
        // 1988-04-06: -2, then -4), as its call temporaries
        // ([`assign_temps`]'s `fresh`); one reused by the later builds
        // (acl dolist_subs, 8.6(12): every step through (-280,A6), the
        // frame's last word).
        let fresh = dates::own_temporaries(p.compiler_date);
        let t = match (&acc, fresh) {
            (Some(t), false) => t.clone(),
            _ => real::pool_temp(2),
        };
        pre.push(Stmt {
            kind: StmtKind::Store {
                addr: t.clone(),
                value,
            },
            span: e.span,
        });
        acc = Some(t);
    }
    unreachable!()
}

/// Truncates [`COMPARED_CHARS`] back to its depth when dropped.
struct Restore(usize);
impl Drop for Restore {
    fn drop(&mut self) {
        COMPARED_CHARS.with(|v| v.borrow_mut().truncate(self.0));
    }
}

/// The addresses of the char variables the condition `e` compares.
fn sexpr_compared_chars(p: &Program, e: &SExpr, out: &mut Vec<Addr>) {
    match &e.kind {
        ExprKind::Binary { op, lhs, rhs } => match op {
            BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                for x in [lhs, rhs] {
                    if x.value.is_none()
                        && p.types.is_char(x.ty)
                        && matches!(x.kind, ExprKind::Var { .. } | ExprKind::Field { .. }
                            | ExprKind::Index { .. } | ExprKind::Deref(..))
                    {
                        if let Ok(a) = access_of(p, x, false) {
                            out.push(a);
                        }
                    }
                }
            }
            BinOp::And | BinOp::Or | BinOp::AndThen | BinOp::OrElse => {
                sexpr_compared_chars(p, lhs, out);
                sexpr_compared_chars(p, rhs, out);
            }
            _ => {}
        },
        ExprKind::Unary { operand, .. } => sexpr_compared_chars(p, operand, out),
        _ => {}
    }
}

/// The addresses of the chars `c` compares with a constant.
fn compared_chars(c: &Cond, out: &mut Vec<Addr>) {
    match c {
        Cond::Compare { lhs, rhs, .. } => {
            for e in [lhs, rhs] {
                if let Expr::Load { addr, ty } = e {
                    if ty.width == Width::Byte {
                        out.push(addr.clone());
                    }
                }
            }
        }
        Cond::Not(x) => compared_chars(x, out),
        Cond::And(a, b) | Cond::Or(a, b) | Cond::AndThen(a, b) | Cond::OrElse(a, b) => {
            compared_chars(a, out);
            compared_chars(b, out);
        }
        _ => {}
    }
}

/// Whether `v` is an unsigned word run-time value plus or minus a constant,
/// computed in 32 bits, in a unit of Apollo's 8.7(10) compiler
/// (`--compiler-revision=8.7.10`, programs): the store narrows it rather
/// than [`narrow`] taking it back to a word sum ([`binary`]).
fn widened_8710(p: &Program, v: &Expr) -> bool {
    if !(p.is_program || p.program_forms) || p.compiler_revision.as_deref() != Some("8.7.10") {
        return false;
    }
    let Expr::Binary {
        op: IrBinOp::Add | IrBinOp::Sub,
        lhs,
        rhs,
        ty,
    } = v
    else {
        return false;
    };
    // A word variable addressed directly ([`binary`]'s `direct`).
    fn direct(a: &Addr) -> bool {
        match a {
            Addr::Frame(o) => *o < 0,
            Addr::Enclosing(_) | Addr::Symbol { .. } | Addr::Static(_) | Addr::OtherStatic { .. } => {
                true
            }
            Addr::Index { base, .. } => direct(base),
            _ => false,
        }
    }
    let word = |x: &Expr| {
        matches!(x, Expr::Convert { value, .. }
            if value.ty().width == Width::Word
                && matches!(&**value, Expr::Load { addr, .. } if direct(addr)))
    };
    let k = |x: &Expr| matches!(x, Expr::Const { .. });
    ty.width == Width::Long && !ty.is_signed() && ((word(lhs) && k(rhs)) || (k(lhs) && word(rhs)))
}

/// Whether `e` is read through a pointer or from an enclosing routine's
/// frame: through an address register other than A5 and A6.
fn loaded_through_pointer(e: &Expr) -> bool {
    let Expr::Load { addr, .. } = e else {
        return false;
    };
    let mut a = addr.unwrap_volatile().0;
    while let Addr::Index { base, .. } = a {
        a = base;
    }
    matches!(a, Addr::Indirect { .. } | Addr::Enclosing(_))
}

/// Whether `e` is an `lshft` or `rshft` of an unsigned word run-time value
/// (a `0..65535` like subrange): shifted in 32 bits, the word widened with
/// zeros, the result unsigned ([`builtin_value`]; bead
/// domain-pascal-4rfc).
fn widened_unsigned_shift(p: &Program, e: &SExpr) -> bool {
    let ExprKind::Builtin {
        builtin: Builtin::Lshft | Builtin::Rshft,
        args,
    } = &e.kind
    else {
        return false;
    };
    e.value.is_none()
        && args.len() == 2
        && args[0].value.is_none()
        && p.types.is_integer(args[0].ty)
        && p.types.is_integer(e.ty)
        && p.types.size(args[0].ty) == 2
        && p.types.size(e.ty) == 4
        && sign_of(&p.types, args[0].ty) == Sign::Unsigned
}

/// A predeclared function's value.
fn builtin_value(p: &Program, e: &SExpr, b: Builtin, args: &[SExpr]) -> Res<Expr> {
    let ty = scalar_of(p, e)?;
    match b {
        Builtin::Lshft | Builtin::Rshft => {
            // Owner's ruling (reference-clarifications "Lshft of a 16-bit
            // operand; the sign of a shift of an unsigned word"; "Rshft",
            // p. 4-171): an operand smaller than 32 bits is expanded to 32
            // bits by its own sign, shifted in 32 bits, and the integer32
            // result narrowed only where it is stored into a smaller
            // target ([`narrow`]); `dpc-sema` gives the result its type,
            // unsigned for an unsigned run-time operand.  Image
            // (codegen-patterns 8, "Shifts of a 16-bit operand"; bead
            // domain-pascal-4rfc): a `0..65535` word widened with zeros,
            // AS_$GET_ADDR 0xE58418 `clr.l D0; move.w (0x00e2445c).l,D0w;
            // lsl.l #8,D0; lsl.l #7,D0; move.l D0,(4,A0)`, UID_$GEN
            // 0xE1A04A `clr.l D2; move.w (-0x10,A6),D2w; lsr.l #8,D2;
            // lsr.l #4,D2`, a count in a register at module-local
            // 0xE3C1CE..0xE3C1EA `lsl.l D6,D5`, `lsr.l D7,D6`; an
            // `integer` widened by its sign, PEB_'s module-local 0xE31DEA
            // `move.w D0w,D1w; ext.l D1; lsr.l #7,D1` (`rshft(wcs_addr,
            // 7)`), and `ext.l` then `lsl.l` 212 times in compiled code
            // (with products by powers of two, which look the same).
            let x = value_of(p, &args[0])?;
            let xt = x.ty();
            if xt.pointer || ty.pointer || !matches!(ty.width, Width::Long | Width::Quad) {
                return Err(unsupported(
                    e.span,
                    "this shift (internal: not a longword) is",
                ));
            }
            let op = if b == Builtin::Lshft {
                IrBinOp::Shl
            } else {
                IrBinOp::Shr
            };
            let count = match &args[1].value {
                Some(v) => const_of(v, Scalar::signed(Width::Word), args[1].span)?,
                None => value_of(p, &args[1])?,
            };
            // A count that adds a constant to a word: the addition done in
            // a longword (AST 0xE02D4C, PMAP 0xE13036 `moveq #15,Dn; and.b
            // (157,An),Dn; addi.l #9,Dn` before `lsl.w Dn`, the kernel's
            // `lshft(1, (aote^.unknown_9d & 15) + 9)`; SR10.2 /lib/streams
            // attr 0xA26A, reported by ../source; bead domain-pascal-mvzl).
            let count = match count {
                Expr::Binary {
                    op: IrBinOp::Add,
                    lhs,
                    rhs,
                    ty: cty,
                } if cty.width == Width::Word
                    && matches!(&*rhs, Expr::Const { .. }) =>
                {
                    let lt = Scalar {
                        width: Width::Long,
                        ..cty
                    };
                    let Expr::Const { value, .. } = *rhs else { unreachable!() };
                    let lhs = convert(*lhs, lt);
                    Expr::Binary {
                        op: IrBinOp::Add,
                        lhs: Box::new(lhs),
                        rhs: Box::new(Expr::Const { value, ty: lt }),
                        ty: lt,
                    }
                }
                c => c,
            };
            let long = Scalar {
                width: Width::Long,
                ..xt
            };
            let shifted = match xt.width {
                Width::Long => Expr::Binary {
                    op,
                    lhs: Box::new(x),
                    rhs: Box::new(count),
                    ty: xt,
                },
                Width::Word => Expr::Binary {
                    op,
                    lhs: Box::new(convert(x, long)),
                    rhs: Box::new(count),
                    ty: long,
                },
                // A one-byte integer (`[byte] 0..255`, ref 3.15.5) shifted
                // left by a constant of at most 8, whose result fits a
                // word: shifted as a word, widened to it by its own sign,
                // and the word widened again where the longword is used
                // (RING_$GET_ID 0xE2FA5C..0xE2FA6C `clr.w D0; move.b
                // (0x14,A1),D0; clr.l D1; lsl.w #8,D0; move.w D0,D1; add.l
                // D1,D2`: a form the selector refuses, not implemented);
                // stored as a word, TPAD_$DATA 0xE6936A..0xE69376 `clr.w D2; ...;
                // move.b (13,A1),D2; ...; lsl.w #6,D2` stored as a word
                // (`../source`'s `lshft(sample.b1, 6)`).  Other shifts of a
                // byte are widened to a longword first, which a word
                // target narrows back to the byte widened to a word and
                // shifted there (as before the ruling); used as a longword
                // the byte's widening to a longword is refused by the
                // selector (`move.b; andi.l #0xff`, not catalogued).
                // Rev 8.7(127) widens the byte to a longword first (SR10.2
                // /lib/tfp senseinfo 0x16F2E `clr.l D1; move.b (5,A1),D1;
                // lsl.l #8,D1; add.l D1,D0`; bead domain-pascal-jpbco).
                Width::Byte
                    if op == IrBinOp::Shl
                        && !p.compiler_revision.as_deref().is_some_and(|r| r.starts_with("8.7"))
                        && matches!(&count, Expr::Const { value, .. } if (0..=8).contains(value)) =>
                {
                    let word = Scalar {
                        width: Width::Word,
                        ..xt
                    };
                    convert(
                        Expr::Binary {
                            op,
                            lhs: Box::new(convert(x, word)),
                            rhs: Box::new(count),
                            ty: word,
                        },
                        long,
                    )
                }
                Width::Byte => Expr::Binary {
                    op,
                    lhs: Box::new(convert(x, long)),
                    rhs: Box::new(count),
                    ty: long,
                },
                // dpc's integer64: at its own width, as a longword.
                Width::Quad => Expr::Binary {
                    op,
                    lhs: Box::new(x),
                    rhs: Box::new(count),
                    ty: xt,
                },
            };
            Ok(reinterpret(shifted, ty))
        }
        Builtin::Arshft => {
            // Ref p. 4-29: "arshft expands num to a 32-bit integer, performs
            // the shift, and then converts it back to a 16-bit integer".
            // A sum or difference is computed in the 32 bits: /lib/gprlib
            // gsr_vector 0x40236 `ext.l D0; asr.l #1,D0`, 0x4024A `ext.l
            // D3; subq.l #1,D3; asr.l #1,D3` for `arshft(major, 1)` and
            // `arshft(major - 1, 1)` of an integer (Reported by ../source,
            // gprlib gap 110; bead domain-pascal-vik2).  An unsigned
            // operand is refused.
            let x = value_of(p, &args[0])?;
            if x.ty().sign != Sign::Signed {
                return Err(unsupported(
                    e.span,
                    "an `arshft` of an unsigned operand (a `0..65535` word: no site seen) is",
                ));
            }
            let x = if x.ty().bytes() < 4 { convert(x, Scalar::signed(Width::Long)) } else { x };
            let count = match &args[1].value {
                Some(v) => const_of(v, Scalar::signed(Width::Word), args[1].span)?,
                None => value_of(p, &args[1])?,
            };
            let wide = x.ty();
            Ok(convert(
                Expr::Binary {
                    op: IrBinOp::Ashr,
                    lhs: Box::new(x),
                    rhs: Box::new(count),
                    ty: wide,
                },
                ty,
            ))
        }
        Builtin::Xor => Ok(Expr::Binary {
            op: IrBinOp::Xor,
            lhs: Box::new(operand(p, &args[0], ty)?),
            rhs: Box::new(operand(p, &args[1], ty)?),
            ty,
        }),
        // `ord(x)` (p. 4-137): the ordinal as an integer.  A char is
        // zero-extended, an enumeration word or an integer kept; a boolean's
        // ordinal (1 for its 0xFF byte) is not a plain conversion.
        // "Trunc", p. 4-195; "Round", p. 4-170 (bead domain-pascal-338r).
        Builtin::Trunc | Builtin::Round => Ok(convert(
            real::fix(p, e, &args[0], b == Builtin::Round)?,
            ty,
        )),
        Builtin::Ord if !p.types.is_boolean(args[0].ty) => Ok(convert(value_of(p, &args[0])?, ty)),
        // A boolean's ordinal, 0 or 1: its top bit, the byte then
        // zero-extended ([`boolean_ordinal`]).
        Builtin::Ord => Ok(convert(boolean_ordinal(value_of(p, &args[0])?), ty)),
        // `chr(n)` (p. 4-39): "number & 16#FF", the low byte.
        Builtin::Chr => {
            let v = value_of(p, &args[0])?;
            // A sum is formed in the byte, whatever its operands' width
            // (codegen-patterns 5.1, "`chr` of a sum").
            Ok(chr_sum(p, &v, ty).unwrap_or_else(|| convert(v, ty)))
        }
        // Appendix E, p. E-5: the new status word, a word.
        Builtin::SetSr => {
            let w = Scalar::signed(Width::Word);
            let x = match args[0].value.as_ref().and_then(|v| v.ordinal()) {
                // A constant as the 16 bits it puts in SR (16#2700,
                // 0xE149B8; up to 16#FFFF).
                Some(k) => Expr::Const {
                    value: k as u16 as i16 as i64,
                    ty: w,
                },
                None => operand(p, &args[0], w)?,
            };
            Ok(Expr::SetSr(Box::new(x)))
        }
        // "Succ", p. 4-191 / "Pred", p. 4-147: "The numerical value equal to
        // x + 1" ("x-1"), the next (previous) character or identifier, with
        // no range check (Appendix D, p. D-5); the result has x's type.
        // Booleans: true (false) whatever x is; a constant x is folded by
        // `dpc-sema`, a computed one is not supported (whether x is
        // evaluated is not known).
        Builtin::Succ | Builtin::Pred if !p.types.is_boolean(args[0].ty) => Ok(Expr::Binary {
            op: if b == Builtin::Succ {
                IrBinOp::Add
            } else {
                IrBinOp::Sub
            },
            lhs: Box::new(convert(value_of(p, &args[0])?, ty)),
            rhs: Box::new(Expr::Const { value: 1, ty }),
            ty,
        }),
        // "In_range", p. 4-104: "true if the value of x is within its
        // defined range".  Of an enumeration (ordinals 0..n-1, a word
        // compared unsigned, ref 3.7.1): `x <= n-1`, one unsigned compare
        // against the last ordinal, the lower bound 0 needing none.
        // TTY_$K_SET_FUNC_CHAR 0xE67502 and TTY_$K_INQ_FUNC_CHAR 0xE67588
        // `cmpi.w #0x1f,D1; bhi` (`not in_range(func)`, tty_$func_t's
        // last ordinal 31; ../source tty/k_func.pas).  **Reported:** an
        // `ord(x) > 31` gives the same code (codegen-patterns 10.1).
        // Other types (a subrange, an integer, a char) are not seen.
        Builtin::InRange
            if matches!(
                p.types.kind(p.types.canon(args[0].ty)),
                TypeKind::Enum { .. }
            ) =>
        {
            let x = value_of(p, &args[0])?;
            let (_, hi) = p.types.ordinal_range(args[0].ty).expect("an enumeration");
            let xty = x.ty();
            Ok(Expr::Test(Box::new(Cond::Compare {
                op: Rel::Le,
                lhs: x,
                rhs: Expr::Const { value: hi, ty: xty },
            })))
        }
        Builtin::InRange => in_range_subrange(p, e, &args[0]),
        Builtin::Max | Builtin::Min => min_max(p, e, b, &args[0], &args[1]),
        // "Odd", p. 4-128: "true if i is an odd integer": bit 0 of the
        // integer (codegen-patterns 8, "odd").
        Builtin::Odd => {
            let mut x = value_of(p, &args[0])?;
            if x.ty().width == Width::Byte {
                // Tested in memory by the selector, `btst #0` (Reported by
                // ../source: SAU6 RING_$GET_ID 0x7803841C `btst #0,(7,A2)`,
                // the low byte of a device register; bead
                // domain-pascal-ftpxx).
                x = convert(x, Scalar::unsigned(Width::Word));
            }
            // The right shift of an unsigned word: shifted as a word, bit 0
            // being the same (/lib/gprlib gpr_mem_read_pixels 0x19874 `lsr.w
            // D0,D6; lsr.b #1,D6`; an `integer`'s is widened by its sign,
            // /com/db 0x439C0 `lsr.l D2,D1`; bead domain-pascal-du5c).
            let mut shift = &x;
            while let Expr::Convert { value, ty, .. } = shift {
                if value.ty().width != ty.width {
                    break;
                }
                shift = value;
            }
            if matches!(shift, Expr::Binary { op: IrBinOp::Shr, ty, .. } if ty.width == Width::Long)
            {
                if let Some(word) = narrow(shift, Scalar::unsigned(Width::Word)) {
                    x = word;
                }
            }
            Ok(Expr::Test(Box::new(Cond::Odd(x))))
        }
        Builtin::Abs => abs_value(p, e, &args[0]),
        // "Sqr", p. 4-184: "calculates n * n", an integer for an integer
        // `n` ([`IrUnOp::Sqr`]; Reported by ../source, /lib/gprlib
        // ctm_$find_color rows 888 and 907; gprlib gap 64, bead
        // domain-pascal-ieo4).
        Builtin::Sqr => {
            let ty = scalar_of(p, e)?;
            Ok(Expr::Unary {
                op: IrUnOp::Sqr,
                operand: Box::new(convert(value_of(p, &args[0])?, ty)),
                ty,
            })
        }
        _ => Err(unsupported(e.span, "this predeclared function is")),
    }
}

/// `abs(x)` of a run-time integer ("Abs", p. 4-12: "the number if it is
/// nonnegative, and the negative of the number if it is negative";
/// codegen-patterns 8, "abs"): [`IrUnOp::Abs`] at `x`'s width, of the
/// non-negative type `dpc-sema` gives it (`0..32767` stored in a word,
/// `0..2147483647`; unsigned in the IR).  Image: 17 sites in compiled
/// code, `x` a signed word or longword (`integer`, `integer32`, a word
/// difference, product or quotient, a longword difference).
///
/// **Best effort (not checked against the image)**, no site: `x`
/// unsigned (`0..65535`, `linteger`, a sum of unsigned values), whose
/// `abs` is `x` itself, converted to the result's type with no code of
/// its own; `x` one byte, widened to a word by its sign and `abs` there.
fn abs_value(p: &Program, e: &SExpr, x: &SExpr) -> Res<Expr> {
    let ty = scalar_of(p, e)?;
    let v = value_of(p, x)?;
    let xt = v.ty();
    if xt.pointer || xt.sign == Sign::Unsigned {
        // Best effort (not checked against the image): non-negative already.
        return Ok(if xt.width == ty.width {
            reinterpret(v, ty)
        } else {
            convert(v, ty)
        });
    }
    let v = if xt.width == Width::Byte && ty.width == Width::Word {
        // Best effort (not checked against the image): `ext.w` first.
        convert(v, Scalar::signed(Width::Word))
    } else {
        v
    };
    const OTHER_WIDTH: &str = "`abs` with a result of another width than its argument is";
    let v = if v.ty().width.bytes() < ty.width.bytes() {
        // Best effort (bead domain-pascal-5kgg): the argument widened by
        // its sign, then `abs` at the result's width (the same value: the
        // wider type holds every absolute value of the narrower one).
        best_effort(e.span, OTHER_WIDTH)?;
        convert(v, Scalar::signed(ty.width))
    } else {
        v
    };
    if v.ty().width != ty.width {
        return Err(unsupported(e.span, OTHER_WIDTH));
    }
    Ok(Expr::Unary {
        op: IrUnOp::Abs,
        operand: Box::new(v),
        ty,
    })
}

/// `in_range(x)` ("In_range", p. 4-104) of an integer subrange `lo..hi`
/// stored in a word, `lo >= 0` (an enumeration is [`builtin_value`]'s):
/// "true if the value of x is within its defined range", one unsigned
/// compare (codegen-patterns 10.1; **Reported**, the reading of
/// ../source's sio/k_set_param.pas):
///
/// - `lo = 0`: `x <= hi` unsigned, the word compared where it is, `cmpi.w
///   #hi,<ea>; bhi` for `not in_range(x)` (SIO_$K_SET_PARAM 0xE68252,
///   0xE682A6, `sio_$parity_t` and `sio_$word_size_t`, 0..3).
/// - `lo > 0`: `x - lo <= hi - lo` unsigned, in 32 bits, the word widened
///   with zeros: `clr.l D1; move.w (0x12,A2),D1; subq.l #1,D1; cmpi.l
///   #2,D1; bhi` (0xE68278..0xE68286, `sio_$stop_bit_t` = 1..3; the only
///   subtract-and-compare of this shape in compiled code).
///
/// Refused: a negative lower bound (the zero extension would put -1 out
/// of `-7..7`, p. 4-104's `small_int`: the original's form is not seen),
/// a subrange stored in a byte or a longword, and integers, chars and
/// booleans (no site).
fn in_range_subrange(p: &Program, e: &SExpr, x: &SExpr) -> Res<Expr> {
    let canon = p.types.canon(x.ty);
    let (lo, hi) = match p.types.kind(canon) {
        TypeKind::Subrange { lo, hi, .. } if p.types.is_integer(canon) => (*lo, *hi),
        _ => {
            return Err(unsupported(
                e.span,
                "`in_range` of a value other than an enumeration or an integer subrange (no \
                 image site, codegen-patterns 10.1) is",
            ))
        }
    };
    let v = value_of(p, x)?;
    if v.ty().width != Width::Word || lo < 0 {
        return Err(unsupported(
            e.span,
            "`in_range` of an integer subrange stored in a byte or a longword, or with a \
             negative lower bound (no image site, codegen-patterns 10.1) is",
        ));
    }
    let uw = Scalar::unsigned(Width::Word);
    let ul = Scalar::unsigned(Width::Long);
    let (lhs, rhs) = if lo == 0 {
        (reinterpret(v, uw), Expr::Const { value: hi, ty: uw })
    } else {
        (
            Expr::Binary {
                op: IrBinOp::Sub,
                lhs: Box::new(convert(reinterpret(v, uw), ul)),
                rhs: Box::new(Expr::Const { value: lo, ty: ul }),
                ty: ul,
            },
            Expr::Const {
                value: hi - lo,
                ty: ul,
            },
        )
    };
    Ok(Expr::Test(Box::new(Cond::Compare {
        op: Rel::Le,
        lhs,
        rhs,
    })))
}

/// `min(x, y)` / `max(x, y)` of run-time integers ("Min", p. 4-113;
/// "Max", p. 4-111; codegen-patterns 10.1): an [`IrBinOp::Min`] or
/// [`IrBinOp::Max`] whose type is that of the comparison.  **Reported**:
/// the image's compare-and-select form, read as `min`/`max` by
/// ../source's Pascal (an `if x > y then x := y` gives the same code).
///
/// - Sign (the reference's entries and 4.3.3, pp. 4-6..4-7): unsigned
///   when both operands are unsigned run-time values ([`sign_of`]; a
///   `0..65535` word, a `0..2147483647` longword, an unsigned sum), or one
///   is and the other a constant in 0..2147483647; signed otherwise.
///   Image: `bls` for MMAP_$ALLOC_FREE 0xE0D8B0 (`0..65535` against
///   `0..2147483647`), MMAP_$GET_IMPURE 0xE0D62A (100 against a
///   longword count), PKT_$BRK_INTERNET_HDR 0xE1246A (two `0..65535`
///   words); `ble` for PKT_$COPY_TO_PA 0xE125AA (1024 against an
///   `integer`), NETBUF_$ADD_PAGES 0xE0E980 (an `integer` against a
///   difference of longwords).
/// - Width: a word when both operands are words (0xE12468 `cmp.w`), a
///   longword when either is one (0xE0D8AC `cmp.l`, the word widened by
///   its own sign: `andi.l #0xffff` or `clr.l; move.w`, `ext.l`), and
///   when either is a word sum, difference or product, which is then
///   computed in 32 bits, its operands widened (ref 4.3.1, p. 4-5, as
///   for `div`'s dividend): NETBUF_$ADD_PAGES 0xE0E95A..0xE0E96C
///   `min(hdr_pages, 176 - netbuf_hdr_alloc)`, two `integer`s, `ext.l`
///   both, `move.l #0xb0,D6; sub.l D4,D6; cmp.l D6,D3`; NETBUF_$DEL_PAGES
///   0xE0EB54, 0xE0EB6E, 0xE0EC10.  A signed word against an unsigned
///   one is widened too, as a comparison is ([`widen_operands`]; not
///   seen for `min`/`max`), and so is an unsigned word against a negative
///   constant (the comparison signed).
/// - The result has the function's type (`dpc-sema`); a longword
///   comparison of word operands is narrowed back (the register's low
///   word: 0xE0EB6A `move.w D1,D4`).
///
/// Refused: bytes, chars, enumerations, booleans and pointers (no site).
fn min_max(p: &Program, e: &SExpr, b: Builtin, x: &SExpr, y: &SExpr) -> Res<Expr> {
    if !p.types.is_integer(x.ty) || !p.types.is_integer(y.ty) {
        return Err(unsupported(
            e.span,
            "`max` or `min` of values other than integers (no image site, codegen-patterns \
             10.1) is",
        ));
    }
    let runtime = |s: &SExpr| -> Res<Option<Expr>> {
        match s.value {
            Some(_) => Ok(None),
            None => value_of(p, s).map(Some),
        }
    };
    let (vx, vy) = (runtime(x)?, runtime(y)?);
    let vals: Vec<&Expr> = [&vx, &vy].into_iter().flatten().collect();
    if vals.iter().any(|v| v.ty().width == Width::Byte) {
        best_effort(
            e.span,
            "`max` or `min` of a one-byte integer (no image site, codegen-patterns 10.1) is",
        )?;
    }
    let non_negative = |s: &SExpr| {
        s.value
            .as_ref()
            .and_then(|v| v.ordinal())
            .is_some_and(|n| (0..=0x7fff_ffff).contains(&n))
    };
    let unsigned = [(x, &vx), (y, &vy)].iter().all(|(s, v)| match v {
        Some(v) => v.ty().sign == Sign::Unsigned,
        None => non_negative(s),
    });
    let word_arith = |v: &Expr| {
        matches!(v, Expr::Binary { op: IrBinOp::Add | IrBinOp::Sub | IrBinOp::Mul, ty, .. }
            if ty.width == Width::Word)
    };
    // Rev 8.7(127) widens too: SR10.2 /lib/dialoglib, whose only Pascal
    // maker it is, `min(count + 4, 5460)` of an integer16, 0x1DC82 `ext.l
    // D0; ...; addq.l #4,D4; cmpi.l #5460,D4; ble`, and five more.  /com/db
    // amap_find_addr's two word forms (0xB47E..0xB49A) are `if`s, not
    // `max`/`min` (codegen-patterns 8.8b).
    let long = vals.iter().any(|v| {
        v.ty().width == Width::Long
            || word_arith(v)
            || (!unsigned && v.ty().sign == Sign::Unsigned)
    });
    let cty = Scalar::integer(
        if long { Width::Long } else { Width::Word },
        if unsigned {
            Sign::Unsigned
        } else {
            Sign::Signed
        },
    );
    let operand = |s: &SExpr, v: Option<Expr>| -> Res<Expr> {
        match v {
            Some(v) if v.ty().width == cty.width => Ok(reinterpret(v, cty)),
            Some(v) => Ok(convert(v, cty)),
            None => {
                let c = const_of(s.value.as_ref().unwrap(), cty, s.span)?;
                let Expr::Const { value, .. } = c else {
                    unreachable!()
                };
                if !fits(value, cty) {
                    return Err(unsupported(
                        s.span,
                        "a `max` or `min` constant outside the other operand's type is",
                    ));
                }
                Ok(c)
            }
        }
    };
    let v = Expr::Binary {
        op: if b == Builtin::Max {
            IrBinOp::Max
        } else {
            IrBinOp::Min
        },
        lhs: Box::new(operand(x, vx)?),
        rhs: Box::new(operand(y, vy)?),
        ty: cty,
    };
    let rty = scalar_of(p, e)?;
    Ok(if rty.width == cty.width {
        reinterpret(v, rty)
    } else if rty.bytes() > cty.bytes() {
        convert(v, rty)
    } else {
        Expr::Convert {
            value: Box::new(v),
            ty: rty,
            in_place: false,
        }
    })
}

/// The width of a scalar value of type `ty`: [`Width::of_size`] of its
/// size, and [`Width::Quad`] for a pointer type of 8 bytes (aarch64,
/// docs/aarch64.md) and dpc's `integer64`.
pub(crate) fn width_of_type(types: &TypeTable, ty: TypeId) -> Option<Width> {
    let size = types.size(ty);
    // A double too on a target that passes reals in floating point
    // registers (aarch64), whose real results and value parameters carry a
    // double's bits in one 8-byte register (bead domain-pascal-s6tc); the
    // m68k keeps doubles in memory.
    let wide_real = matches!(types.kind(types.canon(ty)), TypeKind::Real { size: 8 }) && crate::wide_reals();
    Width::of_size(size).or_else(|| {
        (size == 8 && (types.is_pointer(ty) || types.is_integer(ty) || wide_real))
            .then_some(Width::Quad)
    })
}

/// A pointer value on the program's target: [`Scalar::POINTER`], whose
/// width is the target's pointer size ([`Program::pointer_size`]).
pub(crate) fn ptr_scalar(p: &Program) -> Scalar {
    Scalar {
        width: if p.pointer_size == 8 {
            Width::Quad
        } else {
            Width::Long
        },
        ..Scalar::POINTER
    }
}

/// The IR scalar type of a value of type `ty` stored in `width`: its
/// sign ([`sign_of`]), and whether it is a pointer ([`Scalar::pointer`]).
pub(crate) fn scalar_of_type(types: &TypeTable, ty: TypeId, width: Width) -> Scalar {
    Scalar {
        width,
        sign: sign_of(types, ty),
        pointer: types.is_pointer(ty),
        points_at: 0,
    }
}

/// The IR scalar type of `e`'s type.
fn scalar_of(p: &Program, e: &SExpr) -> Res<Scalar> {
    let size = p.types.size(e.ty);
    let width = width_of_type(&p.types, e.ty)
        .ok_or_else(|| unsupported(e.span, format!("a {size}-byte value is")))?;
    Ok(scalar_of_type(&p.types, e.ty, width))
}

/// Whether `x`, an operand of `div`, counts as unsigned (codegen-patterns
/// 8, "The sign"): a constant that is non-negative, or a run-time value of
/// an unsigned type ([`sign_of`]; a word's non-negative subrange too,
/// Reported by domain-c: a length compared with an `integer` as a word,
/// cc.m68k setcontk 0x99270, gives cc.a88k is_all_zeroes 0x210B52 `clr.l
/// D1; move.w (16,A0),D1; addq.l #1,D1; lsr.l #1,D1`, cc.m68k set_is_nil
/// 0x99348 `lsr.w #1,D0`) or the `+`, `*`, `&`, `!`, `div` or
/// `mod` of such operands, one of them a run-time value (PMAP_$PURIFIER_L
/// 0xE1404E, an unsigned sum divided with `M$DIU$LLW`; a quotient:
/// reported, not the kernel, SR10.2 /etc/invol's enter_bs 0x15F16
/// `M$DIU$LLL` for `blks_per_pvol div (sects_per_trk * trks_per_cyl div
/// sects_per_blk)`, all `0..65535`/`0..2147483647`; bead
/// domain-pascal-hi5e).  Only for `div`: the operands
/// of `+` itself are checked one level deep ([`binary`]), and `mod` takes
/// its operands' own types.
fn unsigned_operand(p: &Program, x: &SExpr) -> bool {
    if let Some(v) = &x.value {
        return v.ordinal().is_some_and(|n| n >= 0);
    }
    if sign_of(&p.types, x.ty) == Sign::Unsigned || non_negative_word(p, x.ty) {
        return true;
    }
    match &x.kind {
        // A shift of such an operand (PACCT_$CLOCK_TO_COMP 0xE5AA54..0xE5AA64,
        // `lshft(clock.high mod 4167, 16) + clock.low` divided by 4167 with
        // `M$DIU$LLW`; AST_$GET_SEG_MAP's `rshft(rel_off mod seg_bytes, 10) div
        // seg_count`, `M$DIU$LLL` at 0xE06E2A; Reported by ../source).
        ExprKind::Builtin {
            builtin: Builtin::Lshft | Builtin::Rshft,
            args,
            ..
        } => args
            .first()
            .is_some_and(|a| a.value.is_none() && unsigned_operand(p, a)),
        ExprKind::Binary {
            op: BinOp::Add | BinOp::Mul | BinOp::BitAnd | BinOp::BitOr | BinOp::Div | BinOp::Mod,
            lhs,
            rhs,
        } if p.types.is_integer(x.ty) => unsigned_operand(p, lhs) && unsigned_operand(p, rhs),
        _ => false,
    }
}

/// Whether `x`, an operand of `*`, counts as unsigned (bead
/// domain-pascal-oifu3): a non-negative constant, a run-time value of an
/// unsigned type ([`sign_of`]) or the `+`, `*`, `&`, `!`, `div` or `mod` of
/// such operands: MST_$INIT 0xE30BC8 and 0xE30CCA `lsr.l #6,D3; move.w
/// #58,-(SP); move.l D3,-(SP); jsr M$MIU$LLW`, the product then compared
/// with `bls`; DISK_$IO_ERROR 0xE3C1F4; DIR_$ALLOC_OVERFLOW_PAGE 0xE4E9C6
/// `addq.l #1,D0; lsl.l #8,D0; lsl.l #2,D0; cmp.l (16,A3),D0; bcs`; SAU7
/// COLOR5_$DISPLAY_LOGO 0x3C484280 `mulu.l`.  A small word subrange is
/// left signed here, where a factor of `div` is not ([`unsigned_operand`]):
/// not settled (SAU7 MST_$PRE_INIT 0x3C4395CA `mulu.w #476,D2` of a loop
/// index whose declared type is not known).
fn unsigned_factor(p: &Program, x: &SExpr) -> bool {
    if let Some(v) = &x.value {
        return v.ordinal().is_some_and(|n| n >= 0);
    }
    if sign_of(&p.types, x.ty) == Sign::Unsigned {
        return true;
    }
    match &x.kind {
        ExprKind::Binary {
            op: BinOp::Add | BinOp::Mul | BinOp::BitAnd | BinOp::BitOr | BinOp::Div | BinOp::Mod,
            lhs,
            rhs,
        } if p.types.is_integer(x.ty) => unsigned_factor(p, lhs) && unsigned_factor(p, rhs),
        _ => false,
    }
}

/// Whether values of type `ty` are read as signed or unsigned numbers.
///
/// - `integer`/`integer16` and `integer32`: signed (ref 3.2.1, p. 3-4).
/// - A subrange stored in 2 bytes although its host is `integer32`, i.e.
///   `lo >= 0` and `hi` in 32768..=65535 (`dpc-sema` `types.rs`, after
///   ref 5.3.4.1 p. 5-13 and Table 7-2 p. 7-30, "unsigned short"):
///   unsigned.  Image: LOG_$READ's worker 0xE17778 zero-extends such
///   words (`clr.l D1; move.w D0,D1` at 0xE177A6..0xE177AA) and compares
///   them unsigned (`cmpi.w #0x400,D1; bcc` at 0xE1779A; `bls` at
///   0xE177BA).  Its C (`log/read_internal.c`) has `uint16_t`; the
///   Pascal type is our inference.
/// - A non-negative subrange stored in 4 bytes (`0..2147483647`, Apollo's
///   `linteger` in `base.ins.pas`; anything from `0..65536` up):
///   unsigned.  Ref 3.4 p. 3-9 ("large unsigned subranges (from 0..2^30
///   up to 0..2^31-1) ... much of the effect of having true unsigned
///   types"), 4.3.3 pp. 4-6..4-7 (`u_type = 0..2147483647`; `u_type(s32)
///   DIV u32` "generates an unsigned divide"), "Max"/"Min" pp. 4-111,
///   4-113 ("The unsigned scalar data types are non-negative subranges of
///   integers").  Image: longwords that are neither pointers nor
///   zero-extended words compared, added and divided unsigned (PMAP_$
///   PURIFIER_L 0xE13EB0..0xE13EB8 `move.l (4,A1),D7; cmp.l (32,A1),D7;
///   bhi`, two working-set counts; 0xE14050..0xE1405E `moveq #11,D4; add.l
///   MMAP_$WSL+0x70,D4` then `M$DIU$LLW` by 12; CAL_$DECODE_TIME
///   0xE68794 `M$DIU$LLW` by 60; EC2_$INIT 0xE42C68 `cmpi.l #1000,D0;
///   bls`; codegen-patterns 5).
/// - Any other subrange: its host's sign.  **Uncertain:** whether the
///   original treated a non-negative `integer16` subrange (`0..100`) as
///   unsigned in compares (the reference's "Max" entry says such
///   subranges are unsigned scalars, but the image cannot tell a
///   `0..100` word from a `0..65535` one, and the mixed compares with
///   `integer` that would change are not catalogued for it).
/// - `char`: unsigned (ordinals 0..255, ref 3.6.4 p. 3-13).
/// - `boolean`: signed ([`Scalar::BOOLEAN`]).
/// - Enumerations: unsigned (ordinals 0..n-1, ref 3.7.1 p. 3-13).
///   **Uncertain:** enumeration compares have not been catalogued.
/// - Pointers, sets and everything else (bit patterns): unsigned.
pub(crate) fn sign_of(types: &TypeTable, ty: TypeId) -> Sign {
    match types.kind(ty) {
        TypeKind::Integer16 | TypeKind::Integer32 | TypeKind::Integer64 => Sign::Signed,
        TypeKind::Boolean => Scalar::BOOLEAN.sign,
        // A one-byte integer subrange (a size attribute, `[byte] 0..255`,
        // ref 3.15.5 p. 3-62: "corresponds to the unsigned char data type
        // in Domain/C"): unsigned when non-negative, signed otherwise
        // (`[byte] -128..127`).  Its values need every bit of the byte
        // either way.  Image: TPAD_$DATA zero-extends the packet's bytes
        // (0xE691D8 `clr.w D0; move.b (10,A1),D0; cmpi.w #0xdf,D0`;
        // 0xE6936A..0xE69372 `clr.w D2; clr.w D3; move.b (13,A1),D2;
        // move.b (12,A1),D3`) and sign-extends the mouse deltas (0xE69228
        // `move.b (12,A1),D1`, 0xE6922E `ext.w D1`); their Pascal types
        // (`tpad_$byte_t`, `tpad_$signed_byte_t`) are `../source`'s
        // inference (`tpad/tpad.ins.pas`).
        // Integer subranges: [`TypeTable::unsigned_integer`].
        TypeKind::Subrange { .. } if types.is_integer(ty) => {
            if types.unsigned_integer(ty) {
                Sign::Unsigned
            } else {
                Sign::Signed
            }
        }
        TypeKind::Subrange { base, .. } => sign_of(types, *base),
        _ => Sign::Unsigned,
    }
}

/// A bit field of a packed record, `e` (ref 3.10.7): a field that is
/// not a whole object of its type at a byte or word address
/// ([`dpc_sema::types::BitPos::is_whole_object`]; whole ones are read and
/// written like unpacked fields).  Gives the byte, word or longword that
/// holds it, the smallest of the three the field fits in that the 68010
/// can access (a word or longword at an even address), and where the
/// field lies in it.  Image (codegen-patterns 5.3): a byte for a field
/// within one byte (0xE0089A `andi.b #127,(39,A2)`, 0xE158BA `and.b
/// (16,A0),D0`), a word for one in the two bytes of an even word (0xE00994
/// `andi.w #-0x7f81,(40,A2)`, 0xE5BFBE `and.w (16,A0),D1`), a longword
/// for one across an odd byte boundary (0xE0086E `andi.l #-0x7f8001,
/// (38,A2)`, an 8-bit field in bytes 39..40; 0xE0E346 `andi.l
/// #-0xffff01,(4,A2)`, a 16-bit one in bytes 5..6).
fn bit_field(p: &Program, e: &SExpr) -> Res<Option<(Addr, BitField)>> {
    // An element of a packed array of booleans with a constant index: the
    // bit `7 - (k - lo) mod 8` of the byte `(k - lo) div 8`, as the
    // variable index's `btst` reaches it ([`bit_element`]), read and
    // written as a one-bit field of that byte.  Best effort (not
    // byte-identical; bead domain-pascal-338r, domain-c's gap 13; no
    // site).  Reported, not checked here: the DOMAIN C compiler's
    // put_procedure_start (cc.a88k 0x223C1C) `tst.b (A0); bpl` for
    // element 0 of a `packed array [0..65535] of boolean`.
    if let ExprKind::Index {
        base,
        index,
        lo,
        elem_bits: Some(1),
        ..
    } = &e.kind
    {
        if let (Some(k), TypeKind::Boolean) =
            (index.value.as_ref().and_then(|v| v.ordinal()), p.types.kind(e.ty))
        {
            if volatile_access(p, e).is_some() {
                return Err(unsupported(
                    e.span,
                    "an element of a volatile packed array of booleans is",
                ));
            }
            let pos = k - lo;
            let size = p.types.size(base.ty) as i64;
            if pos < 0 || pos / 8 >= size {
                return Err(unsupported(
                    index.span,
                    "a constant index outside the packed array of booleans is",
                ));
            }
            best_effort(
                e.span,
                "an element of a packed array of booleans with a constant index (a one-bit \
                 field; no site in the image, codegen-patterns 5.2) is",
            )?;
            return Ok(Some((
                addr_of(p, base)?.offset_by((pos / 8) as i32),
                BitField {
                    unit: Width::Byte,
                    shift: 7 - (pos % 8) as u32,
                    width: 1,
                },
            )));
        }
        return Ok(None);
    }
    let ExprKind::Field {
        base,
        bits: Some(b),
        ..
    } = &e.kind
    else {
        return Ok(None);
    };
    if b.is_whole_object(p.types.size(e.ty), p.unaligned_access) {
        return Ok(None);
    }
    let (first, last) = (b.bit / 8, (b.bit + b.width - 1) / 8);
    let (unit, start) = if first == last {
        (Width::Byte, first)
    } else if first % 2 == 0 && last == first + 1 {
        (Width::Word, first)
    } else if last < (first & !1) + 4 {
        (Width::Long, first & !1)
    } else {
        return Err(unsupported(
            e.span,
            "a packed field wider than a longword is",
        ));
    };
    // A word or longword unit starts at an even offset in the record, so
    // it is odd when the record's address is ([`check_even`]: a packed
    // record that is an element of a byte-aligned array, or reached through
    // a byte-aligned parameter, ref 3.15.6.8 p. 3-76).
    if unit != Width::Byte {
        check_even(p, base)?;
    }
    let shift = 8 * (start + unit.bytes()) - (b.bit + b.width);
    let addr = wrap_volatile(p, e, addr_of(p, base)?.offset_by(start as i32));
    Ok(Some((
        addr,
        BitField {
            unit,
            shift,
            width: b.width,
        },
    )))
}

/// A boolean field of a device record, read through the word that holds
/// it (ref 3.15.3; bead domain-pascal-9bxu): one in the high byte, `move.w
/// (A0),D1; btst #8,D1` (sau8 COLOR5_$IOINIT 0x3C38D00, ../source
/// color5/ioinit.pas:118 `while info^.regs^.board.flag_8 do ;`; /lib/gprlib
/// gdm_dn3000_8 rows 81/123; sau7 COLOR5_$REL_DISP 0x3C484086 `move.w
/// (1026,A2),D0; btst #13,D0`, MONO_$LIGHTS 0x3C48DA54), and one in the low
/// byte, its word at the byte before (sau7 PARITY_$CHK 0x3C40C91E `move.w
/// (16,A2),D0; btst #6,D0`).  Not when the record may lie at an odd address.
fn device_word_field(
    p: &Program,
    e: &SExpr,
    addr: &Addr,
    field: BitField,
    ty: Scalar,
) -> Option<(Addr, BitField)> {
    let ExprKind::Field {
        base,
        bits: Some(b),
        ..
    } = &e.kind
    else {
        return None;
    };
    if ty != Scalar::BOOLEAN
        || field.width != 1
        || field.unit != Width::Byte
        || !matches!(addr, Addr::Volatile { access, .. } if access.device)
        || (byte_aligned(p, base) && even(p, base) != Some(true))
    {
        return None;
    }
    let byte = b.bit / 8;
    if byte % 2 == 0 {
        (p.types.size(base.ty) >= byte + 2).then(|| {
            (
                addr.clone(),
                BitField {
                    unit: Width::Word,
                    shift: field.shift + 8,
                    width: 1,
                },
            )
        })
    } else {
        Some((
            addr.clone().offset_by(-1),
            BitField {
                unit: Width::Word,
                shift: field.shift,
                width: 1,
            },
        ))
    }
}

/// The field a boolean bit field `e` ([`bit_field`]) is *read* through: a
/// boolean in the top bit of a byte at an even offset in its record, the
/// top bit of the word there, is that word's sign (`unit` the word,
/// `shift` 15; the selector's `tst.w` and `bmi`/`bpl`/`smi`), where the
/// byte rule would give `tst.b` of the byte.  Stores keep the byte (sau5
/// PBU_$INIT 0xE5A680 `andi.b #127,(0x00e91970).l; ...; or.b
/// D0,(0x00e91970).l` for `pbu_$mcb.present := mbus_$present`, then
/// 0xE5A6B0 `tst.w (0x00e91970).l; bmi`).  Survey of both images
/// (codegen-patterns 5.3, "Boolean field, test"; bead domain-pascal-g9kx):
/// sau5 PBU_$MCB (a word packed record, ../source pbu/pbu.ins.pas) 13
/// `tst.w (0x00e91970).l` (MT_$ACQUIRE 0xE75CFE, PBU_$SETUP 0xE5976C,
/// SM_$CINIT 0xE6F2C8, ...); through an address register MSG_$$SEND
/// 0xE0DBBA `tst.w (0x2,A3); bmi` beside the same bit's value store
/// 0xE0DBAC `andi.b #127,(0x2,A3)`, MST_$TOUCH 0xE0DFE2, BAT_$MOUNT
/// 0xE3B77A `tst.w (0x3c,A0); smi`, DBUF_$GET_BLOCK 0xE3A634, both images.
/// The low byte's top bit stays `tst.b` (AST_$INVALIDATE 0xE066B2 `tst.b
/// (185,A0)`).
///
/// Another unit's record (an absolute operand) is read through the word
/// for the other bits of that byte too, bits 14..8 of the word, which the
/// selector loads and tests in a register: sau5 PBU_$WIRE_PBU 0xE5A436
/// `move.w (0x00e91970).l,D0; btst #14,D0; bne`, PBU2_$ASSOC 0xE58D0E
/// (#13), PBU_$UNWIRE_USER_PAGES 0xE59D98 `move.w (0x00e91970).l,D1; btst
/// #12,D1; sne D1`, PBU_$SETUP 0xE59B1E (#11); no compiled `btst #k` on an
/// even absolute address outside device registers in either image.
/// Through an address register too (bead domain-pascal-fkgg): VTOCE_$OLD_TO_NEW
/// 0xE19DF8 `#12`, BAT_$MOUNT 0xE3B76E `move.w (0x3c,A0),D0; btst
/// #12,D0`, AST_$ 0xE00FCC; /lib/swtlib rgyc_$prop_set 0x17E02 `move.w
/// (32,A3),D0; btst #14,D0; ...; btst #13,D0`, the word loaded once for
/// its 15 booleans.  MST_$TOUCH 0xE0DFE8 `btst #3,(-0x3f6,A4)` is the
/// exception.
///
/// Not for a volatile field (its byte is referenced as written, 5.5) nor a
/// record that may lie at an odd address: a byte-aligned one (`aligned(0)`
/// on the record or on what holds it, [`byte_aligned`]) keeps the byte
/// unless a static or frame offset proves its address even ([`even`]:
/// through a pointer, a parameter passed by address or another unit's
/// object its type's alignment does not tell).
fn word_sign_field(p: &Program, e: &SExpr, addr: &Addr, field: BitField, ty: Scalar) -> BitField {
    let ExprKind::Field {
        base,
        bits: Some(b),
        ..
    } = &e.kind
    else {
        return field;
    };
    let even_byte = field.unit == Width::Byte && (b.bit / 8) % 2 == 0;
    // Rev 8.89 keeps the byte (the DOMAIN C 6.9 compiler: `btst #k` of an
    // even absolute byte 222 in cc.m68k, 0x47C66, and 666 in cc.a88k, none
    // through a register; its sign `tst.b` 72 and 1138, `tst.w` 1 each;
    // bead domain-pascal-ygrz).
    if rev_8_89(p) {
        return field;
    }
    if ty != Scalar::BOOLEAN
        || field.width != 1
        || !even_byte
        || matches!(addr, Addr::Volatile { .. })
        || (byte_aligned(p, base) && even(p, base) != Some(true))
        // A record with no byte after this one (a `[byte]` packed record,
        // ref 3.15.5; reference-clarifications 52) has no word to read:
        // `tst.b` of its byte.  Reported, not checked here: the DOMAIN C
        // compiler's print_tree_ref (cc.m68k 0x07FA44) `tst.b (A2); bpl`
        // (bead domain-pascal-338r, domain-c's gap 49).
        || p.types.size(base.ty) < b.bit / 8 + 2
    {
        return field;
    }
    BitField {
        unit: Width::Word,
        shift: field.shift + 8,
        width: 1,
    }
}

/// `e` as an element of a packed array of booleans (one bit each, ref
/// 3.11.4.2 Table 3-5 p. 3-47; [`Expr::BitElem`]): the array's address
/// and size, the index (a word) and the array's lower bound; `None` when `e` is no
/// element of a packed array of bits.  Refused: elements of 2 or 4 bits
/// and one-bit elements that are no `boolean` (their values and code are
/// not catalogued), a constant index (no site: whether it becomes a
/// `bset #k`/`btst #k` as a packed record's field does is not seen), an
/// index of another width than a word (every site's is a word: PCHIST,
/// ACL; codegen-patterns 5.2), and volatile arrays.
fn bit_element(p: &Program, e: &SExpr) -> Res<Option<(Addr, u32, Expr, i64)>> {
    let ExprKind::Index {
        base,
        index,
        lo,
        elem_bits: Some(bits),
        ..
    } = &e.kind
    else {
        return Ok(None);
    };
    if *bits != 1 || !matches!(p.types.kind(e.ty), TypeKind::Boolean) {
        return Err(unsupported(
            e.span,
            format!(
                "an element of a packed array of {bits}-bit elements of type {} (only booleans \
                 are catalogued, codegen-patterns 5.2) is",
                p.types.display(e.ty)
            ),
        ));
    }
    if volatile_access(p, e).is_some() {
        return Err(unsupported(
            e.span,
            "an element of a volatile packed array of booleans is",
        ));
    }
    if index.value.is_some() {
        // A constant index: a one-bit field ([`bit_field`]).
        return Ok(None);
    }
    let ix = value_of(p, index)?;
    if ix.ty().width == Width::Long && matches!(ix, Expr::Load { .. }) {
        // A longword variable as the index: its low word (or byte) read,
        // the index lying in the array's bounds.  Best effort (not
        // byte-identical; bead domain-pascal-338r, domain-c's gap 13; no
        // site): the DOMAIN C compiler's bin.pas indexes a `packed array
        // [0..65535] of boolean` with an integer32 (reported).
        best_effort(
            index.span,
            "a 4-byte variable as the index into a packed array of booleans (its low word; \
             no site, codegen-patterns 5.2) is",
        )?;
        return Ok(Some((addr_of(p, base)?, p.types.size(base.ty), ix, *lo)));
    }
    if ix.ty().width != Width::Word {
        return Err(unsupported(
            index.span,
            format!(
                "a {}-byte index into a packed array of booleans (only word indices are \
                 catalogued, codegen-patterns 5.2) is",
                ix.ty().bytes()
            ),
        ));
    }
    Ok(Some((addr_of(p, base)?, p.types.size(base.ty), ix, *lo)))
}

const SIGNED_FIELD: &str = "a packed field of a subrange with negative values (its sign \
                            extension is not catalogued) is";

/// The value type of bit field `e` ([`bit_field`]): a boolean of one bit,
/// or an ordinal of non-negative values (an enumeration, a subrange with a
/// low bound of 0 or more), zero-extended.  Best effort (not
/// byte-identical; bead domain-pascal-eoc6): a subrange with negative
/// values (`-100..40`, ref Figure 3-17) is its signed type, its sign
/// extended by the selector (no site seen); a set (ref 3.10.7 Table 3-3,
/// p. 3-36: one bit per element of 0..hi, member k at bit k of the
/// field's value, as an unpacked set's bit string) is its unsigned set
/// value, the field's bits zero-extended.
fn bit_field_type(p: &Program, e: &SExpr) -> Res<Scalar> {
    let t = &p.types;
    if t.is_boolean(e.ty) {
        return Ok(Scalar::BOOLEAN);
    }
    if is_set(p, e.ty) && t.size(e.ty) <= 4 {
        best_effort(
            e.span,
            format!(
                "a packed field of type {} that is not a whole byte, word or longword is",
                t.display(e.ty)
            ),
        )?;
        return scalar_of(p, e);
    }
    match t.ordinal_range(e.ty) {
        Some((lo, _)) if lo >= 0 => scalar_of(p, e),
        // Within a byte, Rev 8.89's form is known ([`value_of`]).
        Some(_) if rev_8_89(p) => scalar_of(p, e),
        Some(_) => {
            best_effort(e.span, SIGNED_FIELD)?;
            scalar_of(p, e)
        }
        None => Err(unsupported(
            e.span,
            format!(
                "a packed field of type {} that is not a whole byte, word or longword is",
                t.display(e.ty)
            ),
        )),
    }
}

/// `d := e` for a bit field `d` ([`bit_field`]; codegen-patterns 5.3).
///
/// A value wider than the field's type is kept at its width: the
/// selector reads, or uses, only its low bytes (PACCT's module-local
/// 0xE5A9CA merges a longword held in D0 into a 13-bit field with `move.w
/// D0,D3; or.w D3,(-8,A6)`).  A narrower one is widened like any
/// assignment's value.
///
/// `mask`: the value is masked to the field's bits before it is merged
/// when its type admits negative values (0xE31DF2..0xE31E00: a value
/// sign-extended with `ext.w`, then `lsl.w #4,D1; andi.w #0x3f0,D1; or.w
/// D1,(-6,A6)`), not when its type is non-negative, however wide
/// (0xE5A9CA: an unsigned longword, compared with `bcc`, merged into 13
/// bits unmasked; 0xE1817A `move.b (3,A1),D1; lsl.b #3,D1; or.b
/// D1,(218,A0)`); and into a signed field when the type goes above the
/// field's (/lib/tfp 0x11CE6, reported).  **Uncertain:** fitted to these sites; the masked byte
/// merges 0xE38C72 and 0xE5BD6E have values of unknown type.
fn store_bits(
    p: &Program,
    s: &SStmt,
    target: &SExpr,
    value: &SExpr,
    addr: Addr,
    field: BitField,
) -> Res<Stmt> {
    let ty = bit_field_type(p, target)?;
    if let Some(a) = volatile_access(p, target) {
        check_device_access(p, target, false)?;
        // The other bits of the unit are read and written back (`and`/`or`
        // into memory, `bset`/`bclr`).  For a device that read is not
        // "gratuitous" (ref 3.15.3 p. 3-57): the neighbouring fields must
        // be kept, and the sau5 image updates a device record's packed
        // field in place with the ordinary field form (sm_$command
        // 0xE6F1A2..0xE6F1AE `andi.b #-4,(0x31,A0); move.b D1,D3; andi.b
        // #3,D3; or.b D3,(0x31,A0)` into SM_$CB's 2-bit unit field;
        // codegen-patterns 5.5, bead domain-pascal-eaw7).  A write-only
        // device cannot be read (ref 3.15.3 p. 3-59): its fields' stores
        // are refused, what the original did not being known.  For a
        // volatile object that is not a device the field form writes the
        // unit twice (`andi` then `ori`), and whether the original did so
        // for one is not known.
        if a.device {
            if check_device_access(p, target, true).is_err() {
                return Err(unsupported(
                    s.span,
                    "storing into a packed field of a write-only device record (`device(write)`: \
                     the field form reads its unit, ref 3.15.3 p. 3-59) is",
                ));
            }
        } else {
            best_effort(
                s.span,
                "storing into a packed field of a volatile record (its unit read and written \
                 back, perhaps twice; not seen, ref 3.15.1) is",
            )?;
        }
    }
    if let Some(mut st) = store_bits_set_update(p, s, target, value, &addr, field, ty)? {
        if let StmtKind::StoreBits { addr, .. } = &mut st.kind {
            *addr = beside_volatile(p, target, addr.clone());
        }
        return Ok(st);
    }
    let addr = beside_volatile(p, target, addr);
    let (v, mask) = if let Some(c) = &value.value {
        (const_of(c, ty, value.span)?, false)
    } else {
        let v = value_of(p, value)?;
        let v = if v.ty().bytes() < ty.bytes() {
            // A one-byte set into a set field of a word: zero-extended, as
            // an integer (its members at the same bits).
            if !p.types.is_integer(value.ty) && !is_set(p, value.ty) {
                return Err(unsupported(
                    value.span,
                    format!(
                        "assigning a {}-byte value to a packed field of a {}-byte type is",
                        v.ty().bytes(),
                        ty.bytes()
                    ),
                ));
            }
            convert(v, ty)
        } else if matches!(v, Expr::Load { .. })
            && v.ty().width == ty.width
            && v.ty().sign == Sign::Signed
            && ty.sign == Sign::Unsigned
            && !v.ty().pointer
            && !ty.pointer
            && ty != Scalar::BOOLEAN
        {
            // A signed variable of an unsigned field's width read as the
            // field's type:
            // its widening into a larger unit follows the field's sign
            // (0xE0E346 `clr.l D0; move.w (-80,A6),D0`).  An unsigned one
            // stored in a signed field keeps its own: `clr.l`, `move.w`,
            // the mask (Reported by ../source, lib/tfp gap 2:
            // /lib/tfp 0x11CE6, 0x11D08, 0x126BE; bead
            // domain-pascal-jxjfc).
            reinterpret(v, ty)
        } else {
            v
        };
        // A signed field's value above its range would set bits outside it.
        let field_hi = match p.types.ordinal_range(target.ty) {
            Some((lo, hi)) if lo < 0 => Some(hi),
            _ => None,
        };
        let masked = ty != Scalar::BOOLEAN
            && p.types
                .ordinal_range(value.ty)
                .is_none_or(|(lo, hi)| lo < 0 || field_hi.is_some_and(|f| hi > f));
        (v, masked)
    };
    Ok(Stmt {
        kind: StmtKind::StoreBits {
            addr,
            field,
            value: v,
            mask,
        },
        span: s.span,
    })
}

/// The address of the packed field `target` for a store, marked volatile
/// when a record it is in has a volatile part, which its unit may hold, and
/// the target changes such memory by a call
/// ([`dpc_sema::Program::shared_changes`]; bead domain-pascal-cnlb6).
fn beside_volatile(p: &Program, target: &SExpr, addr: Addr) -> Addr {
    if !p.shared_changes || matches!(addr, Addr::Volatile { .. }) {
        return addr;
    }
    let mut e = target;
    while let ExprKind::Field { base, .. } | ExprKind::Index { base, .. } = &e.kind {
        e = base;
        if p.types.has_volatile_part(e.ty) {
            let device = p.types.attrs(e.ty).device.is_some();
            return Addr::Volatile {
                addr: Box::new(addr),
                access: Access { device, atomic: false },
            };
        }
    }
    addr
}

/// `f := f + c`, `f := f - c`, `f := f * c` for a set field `f` that is a
/// bit field ([`bit_field`]) and a constant set `c`, or `None` for any
/// other store.  Best effort (not byte-identical; bead
/// domain-pascal-eoc6; no site seen): one member added or removed is its
/// bit set or cleared as a one-bit boolean field's, `bset`/`bclr #b` on
/// the byte that holds it (the in-place form of a set in memory,
/// TTY_$K_SET_FLAG 0xE6745C `bset #4,(9,A2)`, 0xE6747C `bclr`); any other
/// is the field's value combined with the constant as an integer (`!`
/// for `+`, `&` of the complement for `-`, `&` for `*`) and merged back
/// under the field's mask.
fn store_bits_set_update(
    p: &Program,
    s: &SStmt,
    target: &SExpr,
    value: &SExpr,
    addr: &Addr,
    field: BitField,
    ty: Scalar,
) -> Res<Option<Stmt>> {
    let ExprKind::Binary { op, lhs, rhs } = &value.kind else {
        return Ok(None);
    };
    if !is_set(p, target.ty) || value.value.is_some() {
        return Ok(None);
    }
    let Some(ConstValue::Set(members)) = &rhs.value else {
        return Ok(None);
    };
    if !matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul)
        || bit_field(p, lhs)? != Some((addr.clone(), field))
    {
        return Ok(None);
    }
    let width = i64::from(field.width);
    let bits: Vec<i64> = members
        .iter()
        .copied()
        .filter(|k| (0..width).contains(k))
        .collect();
    let c = bits.iter().fold(0i64, |m, k| m | (1 << k));
    let all = if width >= 63 { -1 } else { (1i64 << width) - 1 };
    let stmt = |kind| Stmt { kind, span: s.span };
    if bits.len() == 1 && matches!(op, BinOp::Add | BinOp::Sub) {
        let u = field.shift + bits[0] as u32;
        let byte = field.unit.bytes() - 1 - u / 8;
        return Ok(Some(stmt(StmtKind::StoreBits {
            addr: addr.clone().offset_by(byte as i32),
            field: BitField {
                unit: Width::Byte,
                shift: u % 8,
                width: 1,
            },
            value: Expr::Const {
                value: if *op == BinOp::Add { -1 } else { 0 },
                ty: Scalar::BOOLEAN,
            },
            mask: false,
        })));
    }
    let (iop, k) = match op {
        BinOp::Add => (IrBinOp::Or, c),
        BinOp::Sub => (IrBinOp::And, all & !c),
        _ => (IrBinOp::And, c),
    };
    let old = Expr::Bits {
        addr: addr.clone(),
        field,
        ty,
    };
    Ok(Some(stmt(StmtKind::StoreBits {
        addr: addr.clone(),
        field,
        value: Expr::Binary {
            op: iop,
            lhs: Box::new(old),
            rhs: Box::new(Expr::Const { value: k, ty }),
            ty,
        },
        mask: true,
    })))
}

/// How designator `e` is referenced when it is volatile (ref
/// 3.15.1-3.15.3), or `None`.  The attributes of `e`'s type, and the
/// `volatile` and `device` of the records and arrays it is a field or an
/// element of (ref 3.15.7 pp. 3-76..3-77: "If you define a record type as
/// volatile or device, all the fields within the record inherit the
/// attribute"; an array of a volatile type is volatile), up to a
/// dereference: "Pointer types do not inherit the device or volatile
/// attributes of their base type.  However, when pointer variables are
/// dereferenced, the system applies any attributes of their base type"
/// (p. 3-77).  `atomic` is the object's own (ref 3.15.2: scalar variables
/// only).
/// The variable `x` of a pointer `ptr` of the form `addr(x)`, through any
/// type transfers (`T(addr(x))`): its dereference `T(addr(x))^` is the
/// object `x` itself, viewed as the pointer's base type (SIO_$INIT_LINE
/// 0xE32B40 `lea (692,A2),A0` for `sio_$tty_handlers_ptr_t(addr(tty.
/// xmit_callback))^ := ...`, tty in A2; RIP_$FIND_NEXTHOP 0xE156B6 `lea
/// (A2),A1` for `rip_$nexthop_ptr_t(addr(addr_info))^`; bead
/// domain-pascal-yqf6).
fn viewed(ptr: &SExpr) -> Option<&SExpr> {
    match &ptr.kind {
        ExprKind::Transfer(x) => viewed(x),
        ExprKind::Builtin {
            builtin: Builtin::Addr,
            args,
        } => args.first(),
        _ => None,
    }
}

fn volatile_access(p: &Program, e: &SExpr) -> Option<Access> {
    fn inherited(p: &Program, e: &SExpr) -> (bool, bool) {
        let a = p.types.attrs(e.ty);
        let (mut v, mut d) = (a.is_volatile(), a.device.is_some());
        if let ExprKind::Field { base, .. } | ExprKind::Index { base, .. } = &e.kind {
            let (bv, bd) = inherited(p, base);
            v |= bv;
            d |= bd;
        }
        if let ExprKind::WithRecord(w) = &e.kind {
            let (bv, bd) = inherited(p, &with_binding(*w).0);
            v |= bv;
            d |= bd;
        }
        // `T(addr(x))^` is `x` ([`viewed`]): volatile when `x` is.
        if let ExprKind::Deref(ptr) = &e.kind {
            if let Some(x) = viewed(ptr) {
                let (bv, bd) = inherited(p, x);
                v |= bv;
                d |= bd;
            }
        }
        (v, d)
    }
    let (v, d) = inherited(p, e);
    v.then(|| Access {
        device: d,
        atomic: p.types.attrs(e.ty).atomic,
    })
}

/// The `device(read)` / `device(write)` restriction of `e` (ref 3.15.3 p.
/// 3-59: "if you attempt to write to this variable, the compiler flags the
/// attempt as invalid"; reading a write-only one likewise), the nearest
/// one up to a dereference.  A record or array is referenced whole by a
/// copy ([`copy`]), so a part of it that denies the access is an error
/// too: a record with a `device(write)` field and a `device(read)` one
/// inherits `device(read, write)` (ref 3.15.7 p. 3-77,
/// [`dpc_sema::types::TypeTable`]'s inheritance), but copying it reads
/// the one and writes the other.
fn check_device_access(p: &Program, e: &SExpr, read: bool) -> Res<()> {
    fn denied(t: &TypeTable, ty: TypeId, read: bool) -> bool {
        if let Some(d) = t.attrs(ty).device {
            if (read && !d.read) || (!read && !d.write) {
                return true;
            }
        }
        match t.kind(ty) {
            TypeKind::Record(r) => r.all_fields().iter().any(|f| denied(t, f.ty, read)),
            TypeKind::Array { elem, .. } => denied(t, *elem, read),
            _ => false,
        }
    }
    let parts = match p.types.kind(e.ty) {
        TypeKind::Record(r) => r.all_fields().iter().any(|f| denied(&p.types, f.ty, read)),
        TypeKind::Array { elem, .. } => denied(&p.types, *elem, read),
        _ => false,
    };
    if parts {
        return Err(Diagnostic::error(
            e.span,
            if read {
                "reading a record or array with a write-only device part (`device(write)`, ref \
                 3.15.3, p. 3-59)"
            } else {
                "writing a record or array with a read-only device part (`device(read)`, ref \
                 3.15.3, p. 3-59)"
            },
        ));
    }
    let mut x = e;
    loop {
        if let Some(d) = p.types.attrs(x.ty).device {
            if read && !d.read {
                return Err(Diagnostic::error(
                    e.span,
                    "reading a write-only device object (`device(write)`, ref 3.15.3, p. 3-59)",
                ));
            }
            if !read && !d.write {
                return Err(Diagnostic::error(
                    e.span,
                    "writing a read-only device object (`device(read)`, ref 3.15.3, p. 3-59)",
                ));
            }
            return Ok(());
        }
        match &x.kind {
            ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => x = base,
            ExprKind::WithRecord(w) => return check_device_access(p, &with_binding(*w).0, read),
            ExprKind::Deref(ptr) if viewed(ptr).is_some() => x = viewed(ptr).unwrap(),
            _ => return Ok(()),
        }
    }
}

/// `addr`, the address of designator `e`, wrapped in [`Addr::Volatile`]
/// when `e` is volatile, or is a record or array with a volatile or
/// device part: a volatile field does not make its record volatile (ref
/// 3.15.7 p. 3-77), but a reference to the whole record (a copy,
/// [`copy`]; one of 1, 2 or 4 bytes moved as a scalar) references that
/// field too.  `device` when `e` or a part is a device (a device part
/// makes its record a device, ref 3.15.7 p. 3-77, so the type's own
/// attribute says).
fn wrap_volatile(p: &Program, e: &SExpr, addr: Addr) -> Addr {
    let whole = volatile_access(p, e);
    let parts = matches!(
        p.types.kind(e.ty),
        TypeKind::Record(_) | TypeKind::Array { .. }
    ) && p.types.has_volatile_part(e.ty);
    let access = match whole {
        Some(a) if parts => Access {
            device: a.device || p.types.attrs(e.ty).device.is_some(),
            ..a
        },
        Some(a) => a,
        None if parts => Access {
            device: p.types.attrs(e.ty).device.is_some(),
            atomic: false,
        },
        None => return addr,
    };
    Addr::Volatile {
        addr: Box::new(addr),
        access,
    }
}

/// The address of designator `e` for a load (`read`) or a store of it:
/// [`addr_of`], wrapped when `e` is volatile ([`Addr::Volatile`]), after
/// the `device(read)`/`device(write)` check.
fn access_of(p: &Program, e: &SExpr, read: bool) -> Res<Addr> {
    check_device_access(p, e, read)?;
    check_even(p, e)?;
    Ok(wrap_volatile(p, e, addr_of(p, e)?))
}

/// The parity of `e`'s address: `Some(true)` even, `Some(false)` odd,
/// `None` not known ([`check_even`]).  An object reached through a
/// pointer, a parameter passed by address or another unit's object whose
/// type is byte aligned by an attribute of its own (`aligned(0)`, ref
/// 3.15.6.3 p. 3-69; [`dpc_sema::types::TypeInfo::align_attr`]) is of
/// unknown parity: `TypeTable::attributed` gives such a record an
/// alignment of 2 (its size stays a multiple of 2), so its `align` does
/// not tell (bead domain-pascal-epjn: a word-unit bit field of one was
/// read at an odd address).  A record that only inherits a field's
/// `aligned(0)` (ref 3.15.6.2 pp. 3-67..3-68) is word aligned (ref
/// 3.10.5.6: "Domain Pascal always allocates a record on at least a word
/// boundary") when it is 4 bytes or more: `layout_fields` aligns a field
/// on its type's specification, inherited ones included, and moves a
/// byte-aligned field of 4 bytes or more to the next word (it would cross
/// two word boundaries at an odd offset, p. 3-26), but a 2-byte one stays
/// at an odd offset (`record c: char; w: w_t end`, `w_t = record f:
/// [aligned(0)] pb_t end`: w at 1), so that one is of unknown parity.
fn even(p: &Program, e: &SExpr) -> Option<bool> {
    // Aligned as the type says.
    let typed = |e: &SExpr| type_is_even(p, e.ty).then_some(true);
    match &e.kind {
        ExprKind::Field { base, offset, .. } => Some(even(p, base)? == (offset % 2 == 0)),
        // An element of a packed array of bits has no address.
        ExprKind::Index {
            elem_bits: Some(_), ..
        } => None,
        ExprKind::Index {
            base,
            index,
            lo,
            elem_size,
            elem_bits: None,
        } => {
            let b = even(p, base)?;
            if elem_size % 2 == 0 {
                return Some(b);
            }
            let i = index.value.as_ref().and_then(ConstValue::ordinal)?;
            Some(b == ((i - lo) % 2 == 0))
        }
        // The target is aligned as the pointer's base type says (ref
        // 3.15.6.7 pp. 3-75..3-76: `iptr: ^word_int32` "points to a
        // word aligned 4-byte integer"): even unless byte aligned.
        ExprKind::Deref(_) => typed(e),
        ExprKind::WithRecord(w) => even(p, &with_binding(*w).0),
        // `T(v)` seen in place ([`transfer_view`]): `v`'s address.
        ExprKind::Transfer(x) => even(p, x),
        ExprKind::Var { var, .. } => match &p.var(*var).storage {
            Storage::Static { offset, .. } => Some(offset % 2 == 0),
            Storage::Frame { .. } => Some(true),
            // An argument passed by address, used in place (no local
            // copy): the caller's object, which the callee may assume
            // only as aligned as the parameter's type says (ref
            // 3.15.6.8 p. 3-76; owner ruling "5.1 Attribute lists on
            // parameter types", `[aligned(0)] error_$integer32`).  A
            // value slot or local copy is in the frame.
            Storage::Param { index } => {
                let owner = p.var(*var).owner.expect("a parameter has an owner routine");
                let prm = &p.routine(owner).params[*index];
                if prm.passing() == Passing::ByAddress && prm.copy_offset.is_none() {
                    typed(e)
                } else {
                    Some(true)
                }
            }
            // Another unit's object, or the caller's place for a hidden
            // result: aligned as its type says.
            Storage::Extern { .. } | Storage::HiddenResult { .. } => typed(e),
            // Placed at a multiple of 4 in its area.
            Storage::OutOfFrame { .. } => Some(true),
        },
        _ => None,
    }
}

/// Whether Rev 8.89 copies the array of char `e` by words and longwords: it
/// is at an address known to be even, a pointer's target taken to be so
/// (ref 3.15.6.7, p. 3-75: the target is assumed naturally aligned).  An
/// argument passed by address and another unit's object are not, whatever
/// their type says (Reported by domain-c: addarg 0x5A610, preprocess
/// 0x5A978 and obj_$get_my_obj_info 0x887CA are the only byte loops of
/// cc.m68k, each with such a side, the last declared `[aligned(1)]` by
/// domain-c; open_include 0x54A80, preprocess 0x5ACAC go through pointers,
/// by longwords; bead domain-pascal-tsb8n).
fn even_chars(p: &Program, e: &SExpr) -> bool {
    match &e.kind {
        ExprKind::Field { base, offset, .. } => offset % 2 == 0 && even_chars(p, base),
        ExprKind::Index {
            base,
            index,
            lo,
            elem_size,
            elem_bits: None,
        } => {
            even_chars(p, base)
                && (elem_size % 2 == 0
                    || index
                        .value
                        .as_ref()
                        .and_then(ConstValue::ordinal)
                        .is_some_and(|i| (i - lo) % 2 == 0))
        }
        ExprKind::Deref(_) => true,
        ExprKind::WithRecord(w) => even_chars(p, &with_binding(*w).0),
        ExprKind::Transfer(x) => even_chars(p, x),
        ExprKind::Var { var, .. } => match &p.var(*var).storage {
            Storage::Extern { .. } | Storage::HiddenResult { .. } => false,
            Storage::Param { index } => {
                let owner = p.var(*var).owner.expect("a parameter has an owner routine");
                let prm = &p.routine(owner).params[*index];
                prm.passing() != Passing::ByAddress || prm.copy_offset.is_some()
            }
            _ => even(p, e) == Some(true),
        },
        _ => even(p, e) == Some(true),
    }
}

/// Whether an object of type `ty` whose place only its type tells (a
/// pointer's target, an argument passed by address, another unit's object)
/// is at an even address ([`even`]): its alignment is 2 or more and it has
/// no `aligned(0)` of its own (a record does not inherit one, ref 3.10.5.6
/// p. 3-27).
fn type_is_even(p: &Program, ty: TypeId) -> bool {
    let t = p.types.get(ty);
    t.align >= 2 && t.align_attr != Some(1)
}

/// Whether `e` or an array or record it is an element or a field of
/// (up to a dereference) is byte aligned: an element of a byte-aligned
/// array (`x: [aligned(0)] array[1..2] of integer16` after a char)
/// may lie at an odd address although its own type has no attribute.
fn byte_aligned(p: &Program, e: &SExpr) -> bool {
    if p.types.attrs(e.ty).align == Some(1) {
        return true;
    }
    match &e.kind {
        ExprKind::Field { base, .. } | ExprKind::Index { base, .. } | ExprKind::Transfer(base) => {
            byte_aligned(p, base)
        }
        ExprKind::WithRecord(w) => byte_aligned(p, &with_binding(*w).0),
        _ => false,
    }
}

/// Refuse a reference to an object of more than one byte that an
/// alignment attribute lets lie at an odd address (`aligned(0)`, ref
/// 3.15.6.3 p. 3-69: `b, c: [ALIGNED(0)] integer16` at offsets 1 and 3),
/// unless its address is known to be even.  The 68010 traps on a word or
/// longword reference at an odd address; the reference describes split
/// references for objects known not to be aligned only for the Series
/// 10000 (3.15.6.6 p. 3-74), and how the original referenced such an
/// object on the 68000 family is not known.  A record, an array's first
/// element and an object reached through a pointer are taken to be at
/// least word aligned (ref 3.10.5.5 p. 3-26, "The default alignment of the
/// beginning of a record is at least word aligned"; 3.15.6.7 p. 3-75, a
/// pointer's target is assumed naturally aligned, unless the pointer's
/// base type has an alignment attribute), as is every frame
/// object (codegen-patterns 2) and every static one (codegen-patterns 11,
/// "Byte-sized module variables").  An object inside a byte-aligned array
/// or record counts too.  A target that reads and writes at odd addresses
/// ([`Program::unaligned_access`]: the MC68020, whose SAU9 kernel does so,
/// codegen-patterns 14, "Odd addresses"; bead domain-pascal-gkrx) needs no
/// refusal.
fn check_even(p: &Program, e: &SExpr) -> Res<()> {
    if p.unaligned_access {
        return Ok(());
    }
    if p.types.get(e.ty).size > 1 && byte_aligned(p, e) && even(p, e) != Some(true) {
        return Err(unsupported(
            e.span,
            "a reference to a byte-aligned object (`aligned(0)`) of more than one byte at an \
             address not known to be even (the 68010 traps on an odd word or longword access; \
             the original's code for one is not known, ref 3.15.6.6) is",
        ));
    }
    Ok(())
}

/// The address of designator `e`.
/// Pointer value `e` to an object of type `ty`, told the alignment `ty`
/// declares ([`Scalar::points_at`]): an attribute of its own, a record's
/// from its fields (`aligned(n)`, `natural`, an `aligned record`).  A
/// device object is taken to be longword aligned, the reference's
/// assumption for any object (3.15.6.6, p. 3-75: "the compiler assumes
/// that the object is naturally aligned"), since a register read in two
/// halves is read twice (3.15.3); the rest keep the word alignment that
/// the record layouts give (bead domain-pascal-gx4q).
fn pointing_at(p: &Program, mut e: Expr, ty: TypeId) -> Expr {
    if !p.declared_alignment {
        return e;
    }
    // An array is as aligned as its elements.
    let mut elem = ty;
    while let TypeKind::Array { elem: t, .. } = p.types.kind(p.types.canon(elem)) {
        if p.types.attrs(elem).align.is_some() {
            break;
        }
        elem = *t;
    }
    let attrs = p.types.attrs(elem);
    let n = match attrs.align {
        Some(n) => n,
        None if attrs.device.is_some() => 4,
        None => 0,
    };
    if let (
        4..,
        Expr::Load { ty, .. }
        | Expr::Binary { ty, .. }
        | Expr::Convert { ty, .. }
        | Expr::Call { ty, .. },
    ) = (n, &mut e)
    {
        if ty.pointer {
            ty.points_at = n.min(16) as u8;
        }
    }
    e
}

fn addr_of(p: &Program, e: &SExpr) -> Res<Addr> {
    // `addr` of a string or character constant (ref p. 4-13): its cell in the
    // code section, /com/args 0x8260 `lea (0x82de,PC),A2` for `addr(nl)`.
    if let Some(v @ (ConstValue::Str(_) | ConstValue::Char(_))) = &e.value {
        return Ok(Addr::Const(pool_const(p, v, e.ty, e.span)?));
    }
    if bit_field(p, e)?.is_some() {
        // The checker refuses such a field where an address is needed
        // (ref 3.10.3); any other use that would need one is refused here.
        return Err(unsupported(
            e.span,
            "the address of a field of a packed record that is not a whole byte, word or \
             longword is",
        ));
    }
    match &e.kind {
        // A variable of the enclosing routine (ref 2.4), through the static
        // link: its frame objects as [`Addr::Enclosing`] (codegen-patterns
        // 6: 0xE135AA `btst #0,(0x15,A2)`, a by-value parameter of
        // PMAP_$FLUSH; 0xE135B8 `move.l (8,A2),-(SP)`, its by-address slot
        // passed on; 0xE1362E `move.w (-0x50,A4),-(SP)`, its local).
        ExprKind::Var { var, uplevel } => {
            let a = var_addr(p, *var, e.span)?;
            match uplevel {
                0 => Ok(a),
                1 => Ok(enclosing(a)),
                l => Ok(outer(a, *l as u32, p.types.size(p.var(*var).ty))),
            }
        }
        ExprKind::Field { base, offset, .. } => Ok(addr_of(p, base)?.offset_by(*offset as i32)),
        // The result variable of the function, as the base of an element
        // or field assigned (`f[i] := x`, `f.a := x`; Reported by
        // ../source: SR9's /com/lbr fix_oname, bind_sr9.7): the variable's
        // place, or the hidden result's object.
        ExprKind::Result { routine, uplevel } => {
            let Some(v) = p.routine(*routine).result.as_ref().and_then(|r| r.var) else {
                return Err(unsupported(e.span, "this designator is"));
            };
            let a = var_addr(p, v, e.span)?;
            match uplevel {
                0 => Ok(a),
                1 => Ok(enclosing(a)),
                l => Ok(outer(a, *l, p.types.size(p.var(v).ty))),
            }
        }
        // The record of an enclosing `with` ([`Cx::with_stmt`]).
        ExprKind::WithRecord(w) => Ok(with_binding(*w).1),
        // `T(addr(x))^`, a view of `x` through a pointer type transfer:
        // the object `x` itself (SIO_$INIT_LINE 0xE32B40 `lea (692,A2),A0`
        // for `sio_$tty_handlers_ptr_t(addr(tty.xmit_callback))^ := ...`,
        // tty in A2; RIP_$FIND_NEXTHOP 0xE156B6 `lea (A2),A1` for
        // `rip_$nexthop_ptr_t(addr(addr_info))^`; bead domain-pascal-yqf6).
        // [`viewed`]: whether `x` is volatile or a device is asked of
        // the whole designator ([`volatile_access`],
        // [`check_device_access`] see through the view).
        ExprKind::Deref(ptr) => match viewed(ptr) {
            // A part of `x` volatile, not the whole: the view's type does
            // not say which bytes are.
            Some(x) if p.types.has_volatile_part(x.ty) && volatile_access(p, x).is_none() => {
                Err(unsupported(
                    e.span,
                    "a view through a pointer type transfer (`T(addr(x))^`) of an object with a \
                     volatile or device part is",
                ))
            }
            Some(x) => addr_of(p, x),
            None => Ok(Addr::Indirect {
                base: Box::new(pointing_at(p, value_of(p, ptr)?, e.ty)),
                offset: 0,
            }),
        },
        // `a[i]`: the element at `(i - lo) * size` bytes into the array
        // (codegen-patterns 5.2).  A constant index is folded into the
        // displacement; otherwise the lower bound is (`(-2,A5,D0.w)` for
        // a 1-based word array, AUDIT_$IS_PROCESS_AUDITED 0xE70DA8).  No
        // range check is emitted: the image has none (FIM_$FREE_ASID's C,
        // `fim/free_asid.c`, notes "the original performs no bounds check").
        // Its byte and bit are formed by the selector ([`Expr::BitElem`],
        // [`StmtKind::StoreBitElem`]); passing one by address or taking its
        // `addr` is not seen in the image.
        ExprKind::Index {
            elem_bits: Some(_), ..
        } => Err(unsupported(
            e.span,
            "the address of an element of a packed array of bits (ref 3.11.4.2 Table 3-5) is",
        )),
        ExprKind::Index {
            base,
            index,
            lo,
            elem_size,
            elem_bits: None,
        } => {
            let b = addr_of(p, base)?;
            let big = || unsupported(e.span, "an array offset beyond 32 bits is");
            if let Some(i) = index.value.as_ref().and_then(ConstValue::ordinal) {
                let d = i32::try_from((i - lo) * *elem_size as i64).map_err(|_| big())?;
                return Ok(b.offset_by(d));
            }
            // A constant part of the index, `x + k`, `k + x` or `x - k`,
            // goes into the displacement with the lower bound: `x` is
            // the index register (MMAP_$INIT 0xE31A4C..0xE31A50 `move.w
            // D0,D1; lsl.w #2,D1; clr.l (0,A0,D1.w)`, `table[... div 1024
            // + 1]` of a 1-based table; PEB_UNWIRED's module-local
            // 0xE31DD4 at 0xE31E2C..0xE31E36, `x + 1`; TTY_$K_PUT 0xE67C68..0xE67C6E
            // `clr.l D1; ...; move.w D3,D1; pea (0,A0,D1.l)`,
            // `buffer[chars_written + 1]` of a 1-based buffer;
            // codegen-patterns 5.2, "The index's constant part").  `x` is
            // then within `lo - k ..  hi - k`.
            // Not folded where the displacement, with the element's size,
            // would pass 16 bits (`a[k + 1000]` of 48-byte records: the
            // sum computed, as before), nor for a signed byte, which would
            // be indexed as a byte (no `ext.w` index in the image) where
            // the sum is a word.
            let (index, k) = match index_constant_part(index) {
                (x, k) if k != 0 => {
                    let d = -(lo - k) * *elem_size as i64;
                    let near =
                        i16::try_from(d).is_ok() && i16::try_from(d + *elem_size as i64).is_ok();
                    let signed_byte =
                        p.types.size(x.ty) == 1 && sign_of(&p.types, x.ty) != Sign::Unsigned;
                    if near && !signed_byte {
                        (x, k)
                    } else {
                        (&**index, 0)
                    }
                }
                other => other,
            };
            let lo = lo - k;
            let mut ix = value_of(p, index)?;
            let s = *elem_size as i64;
            let fits = |r: Option<(i64, i64)>| {
                r.is_some_and(|(lo, hi)| lo * s >= -0x8000 && hi * s <= 0x7fff)
            };
            // The range of the index register: the bounds less the constant
            // part.
            let core_range = match p.types.kind(base.ty) {
                TypeKind::Array { index: it, .. } => {
                    p.types.ordinal_range(*it).map(|(l, h)| (l - k, h - k))
                }
                // An indexed string constant: 1..n (dpc-sema's `index`).
                TypeKind::StringLit { len } => Some((1 - k, *len as i64 - k)),
                _ => None,
            };
            if ix.ty().width == Width::Byte {
                // A byte index of an unsigned type (`char`, a char
                // subrange) is zero-extended to a word, `clr.w Dn; move.b
                // x,Dn`, then scaled and used as a `.w` index (codegen-
                // patterns 5.2, "Byte indices": 21 of the 27 byte indices
                // of compiled code, e.g. tty_$i_enable_crash_func 0xE672AA..
                // 0xE672B4, TTY_$K_SET_INPUT_BREAK_MODE 0xE67874; 5 more
                // with the `clr.w` earlier, one with `clr.l`).  A signed one
                // (a boolean) would need `ext.w`, which no byte index of the
                // image has.
                if ix.ty().sign != Sign::Unsigned {
                    // Best effort for a signed integer byte, sign-extended
                    // (bead domain-pascal-5kgg); a boolean's true is 0xFF,
                    // which neither extension makes its ordinal 1.
                    if p.types.is_boolean(index.ty) {
                        // A boolean (0 or 0xFF, ref 3.5.3) made its
                        // ordinal, 0 or 1, by its top bit: `lsr.b #7`, the
                        // byte then zero-extended to the word index
                        // (SIO2681_$SET_LINE 0xE1D2F0..0xE1D2FC `smi D1;
                        // clr.w D5; lsr.b #7,D1; move.b D1,D5; add.w D5,D5`,
                        // `baud_masks[chip^.config1.w < 0]`).  Best effort
                        // (not byte-identical; bead domain-pascal-pxov):
                        // the zero-extension's form is the selector's.
                        best_effort(
                            index.span,
                            "an array index of boolean type (`lsr.b #7`, then the byte widened: \
                             SIO2681_$SET_LINE 0xE1D2F0, one site; codegen-patterns 5.2) is",
                        )?;
                        let bit = boolean_ordinal(ix);
                        ix = convert(bit, Scalar::unsigned(Width::Word));
                    } else {
                        best_effort(
                            index.span,
                            "an array index of a signed byte type (no `ext.w` index in the \
                             image, codegen-patterns 5.2) is",
                        )?;
                        ix = convert(ix, Scalar::signed(Width::Word));
                    }
                } else {
                    ix = convert(ix, Scalar::unsigned(Width::Word));
                }
            }
            // Rev 8.7(271): a sum or difference of two signed word values
            // as an index is computed in 32 bits, each widened, and used
            // as a `.l` index: /lib/ftnlib 0x12E8E `move.w D1,D3; ext.l D3;
            // move.w (-756,A2),D4; ext.l D4; add.l D4,D3; lea
            // (0,A2,D3.l),A1`; not under 8.7(127) (/sys/hardcopy/prsvr
            // 0x85F4 `add.w`, and 63 routines nearer against 13; bead
            // domain-pascal-hp2xk).  SR10.2 /com/db get_name 0xA224..0xA230
            // `move.w (102,A5),D3; move.w D2,D4; ext.l D3; ext.l D4; add.l
            // D4,D3; move.b (-0x30,A1,D3.l),D0` for `map[index, name_col +
            // i - 1]`, the `- 1` in the displacement (Reported by
            // ../source; one site, an element size of 1: larger ones are
            // left to the word rule); /com/db names 8.7(127) and a PRISM
            // compiler.
            let mut widened_127 = false;
            if p.wide_word_sums && (*elem_size).is_power_of_two() {
                if let Expr::Binary {
                    op: op @ (IrBinOp::Add | IrBinOp::Sub),
                    lhs,
                    rhs,
                    ty,
                } = &ix
                {
                    let sw = Scalar::signed(Width::Word);
                    let runtime = |x: &Expr| x.ty() == sw && !matches!(x, Expr::Const { .. });
                    if *ty == sw && runtime(lhs) && runtime(rhs) {
                        let long = Scalar::signed(Width::Long);
                        ix = Expr::Binary {
                            op: *op,
                            lhs: Box::new(convert((**lhs).clone(), long)),
                            rhs: Box::new(convert((**rhs).clone(), long)),
                            ty: long,
                        };
                        widened_127 = true;
                    }
                }
            }
            // A longword variable of a small type, `[long] 0..16` (ref 3.15.5
            // p. 3-61), is an index as a word of that type is: its low
            // word, `.w` (DOMAIN C 6.9, cc.a88k 0x209746 `addq.l
            // #1,0x48110C`, 0x20975E `move.w 0x48110E,D0; lsl.w #2,D0;
            // move.l A0,(-4,A1,D0.w)`; the same for all 69 indices by six
            // such cells).
            let small_long = matches!(ix, Expr::Load { .. })
                && ix.ty().width == Width::Long
                && fits(p.types.ordinal_range(index.ty));
            if ix.ty().width == Width::Word {
                // A word index is scaled at the word's width and used as
                // `(d,An,Dn.w)`, which sign-extends it (MC68000 brief
                // extension word): right only while every index × size of
                // the array's bounds fits in -32768..32767.  Otherwise
                // ([`wide_index`]) a variable whose type's range does not
                // fit either is widened to a longword and used as a `.l`
                // index (codegen-patterns 5.2, "Word indices used as `.l`",
                // bead domain-pascal-wkg).
                // A constant part makes it a computed index, `.w` by the
                // array's bounds, though the constant is in the
                // displacement: one copy `a[j] := a[j + 1]` by an `integer`
                // has `lsl.w #3,D2; lea (0,A1,D2.w)` for the source and
                // `ext.l D4; lsl.l #3,D4; ... lea (0,A1,D3.l)` for the
                // destination (ACL_$DELETE_PROJ 0xE47FD2..0xE47FEA,
                // SMD_$ALLOC_HDM 0xE6D9F2..0xE6DA00, DISK_$GROW_QBLK_POOL
                // ×1024 at 0xE3BD92 and 0xE3BDA2; bead domain-pascal-an2n).
                // Not in Rev 8.89, where it is the variable's form.
                let variable = matches!(ix, Expr::Load { .. }) && p.types.size(index.ty) == 2;
                let by_type = variable && (k == 0 || rev_8_89(p));
                let type_fits = fits(p.types.ordinal_range(index.ty));
                let unsigned_type = p.types.ordinal_range(index.ty).is_some_and(|(l, _)| l >= 0);
                // Rev 8.89: the constant part may take the type's range past
                // 16 bits, and then the index is a longword: an `integer`
                // `i` into one-byte elements is `.w` for `a[i]` and
                // sign-extended for `a[i - 1]` (Reported by domain-c, cc.m68k
                // 0x570A2..0x570AE `move.w D2,D0; ext.l D0; move.b D4,(-2,A0,
                // D0.l); ...; move.b D4,(-1,A0,D2.w)`; an `i` that is `0..n`
                // stays `.w`; bead domain-pascal-1kyph).
                let sum_fits = k == 0
                    || !rev_8_89(p)
                    || fits(p.types.ordinal_range(index.ty).map(|(l, h)| (l + k, h + k)));
                if variable && type_fits && sum_fits {
                    // A type whose every value times the size fits keeps
                    // the word, whatever the array's bounds: one value is
                    // `.w` for a small element and `.l` for a large one
                    // (MMAP_$WS_SCAN's `(-8190,A3)` ×20 at 0xE0D436, ×128
                    // at 0xE0D3DE; SMD_$INQ_DISP_INFO ×96 at 0xE70172,
                    // ×268 at 0xE70182; bead domain-pascal-8cfh).
                } else if !fits(core_range) {
                    if k != 0 && matches!(ix, Expr::Load { .. }) {
                        // A variable with a constant part, taken at the
                        // index type: widened by the sign of its range
                        // there, zero-extended when it cannot be negative
                        // (AREA_'s module-local 0xE075CA at 0xE076C6..
                        // 0xE076D8 `clr.l D3; movea.l #sym,A3; move.w
                        // D2,D3; lsl.l #4,D3; ...`, `areas[id + 1]` of the
                        // 1-based area table next to `ext.l` for
                        // `areas[id]`; TTY_$K_PUT 0xE67C68, above).
                        let unsigned = ix.ty().sign == Sign::Unsigned
                            || core_range.is_some_and(|(l, _)| l >= 0);
                        if !unsigned {
                            // Best effort (not byte-identical): a register
                            // that may be negative is sign-extended; no
                            // site.
                            dpc_syntax::diag::best_effort(unsupported(
                                index.span,
                                "a computed word index (a variable with a constant part) that \
                                 may be negative, into an array whose bounds times the element \
                                 size do not fit in 16 bits (`ext.l`: no site; the one site, \
                                 AREA_'s module-local 0xE075CA at 0xE076C6, zero-extends one \
                                 that cannot be; codegen-patterns 5.2, \"The index's constant \
                                 part\") is",
                            ))?;
                        }
                        let sign = if unsigned {
                            Sign::Unsigned
                        } else {
                            Sign::Signed
                        };
                        ix = convert(ix, Scalar::integer(Width::Long, sign));
                    } else {
                        // An `integer` read through a pointer (or from the
                        // enclosing frame) into an array whose offsets
                        // fit in an unsigned word (no bound negative, the
                        // upper one times the size at most 65535):
                        // zero-extended.  Reported by ../source: /lib/
                        // gprlib gpr_polyline 0xAE76 `clr.l D0; move.w
                        // (A1),D0; add.l D0,D0; move.w (-2,A2,D0.l),D2`,
                        // `x[npoints]` of 1..16384 words, 22 sites, next to
                        // `ext.l` for `x[i]`, i in a register, as AREA_'s
                        // `areas[id]` above; /lib/kslib
                        // mbx_$chk_svr_hlpr_put_frg, 255 records of 204
                        // bytes.  Above 65535 it is `ext.l` (/com/ld's
                        // 32767 longwords, amap's 20000 of 46 bytes); gap
                        // 138, bead domain-pascal-g61g.  In the kernel an
                        // index loaded through an address register other
                        // than A5 and A6 is zero-extended at 58 of 58
                        // sites (0xE0160A), one of the module's own data
                        // sign-extended at 22 of 22 (0xE09D6A `move.w
                        // (1496,A5),D0; ext.l D0`).
                        let unsigned_offsets = core_range.is_some_and(|(l, h)| l >= 0 && h * s <= 0xffff);
                        if let (true, Expr::Load { addr, ty }) =
                            (unsigned_offsets && loaded_through_pointer(&ix), &ix)
                        {
                            ix = Expr::Load {
                                addr: addr.clone(),
                                ty: Scalar {
                                    sign: Sign::Unsigned,
                                    ..*ty
                                },
                            };
                            ix = convert(ix, Scalar::integer(Width::Long, Sign::Unsigned));
                        } else {
                            ix = wide_index(p, index, ix)?;
                        }
                    }
                } else if by_type
                    && !loaded_through_pointer(&ix)
                    && (unsigned_type || s > 1 || !sum_fits)
                {
                    // By the type of the index too (codegen-patterns 5.2,
                    // "The form of a scaled index"; beads
                    // domain-pascal-2vyh, domain-pascal-8cfh):
                    // - an `integer`: `muls.w #228,D0; lea (0,A0,D0.l),A3`
                    //   of PROC2's table (module-local 0xE3EBB2), or
                    //   `ext.l D0; lsl.l #2,D0; lea (0,A5,D0.l),A1`
                    //   (RIP_$NET_LOOKUP 0xE15516);
                    // - an unsigned word: `clr.l D1; move.w D0,D1; lsl.l
                    //   #2,D1; lea (0,A5,D1.l),A4` (AREA_$DELETE_FROM
                    //   0xE07DD2).
                    // One loaded through a pointer or from the enclosing
                    // frame goes by the array's bounds alone: of some 490
                    // such words one is sign-extended, a copy
                    // (DISK_$MAP_REQUEST 0xE3CC18), and an enclosing routine's `integer` stays the word
                    // (PCHIST_$UNWIRE_CLEANUP 0xE5CD38 `move.w (-24,A2),
                    // D0; lsl.w #2,D0; lea (0,A3,D0.w),A0`; PROC2_$SUSPEND
                    // `muls.w` in its body, 0xE4136A, `mulu.w #228,D0` in
                    // suspend_try, 0xE4121E).
                    ix = wide_index(p, index, ix)?;
                }
            } else if small_long || !matches!(ix, Expr::Load { .. }) && fits(core_range) {
                // A computed longword index into an array whose bounds
                // times the element size fit in 16 bits: its low word,
                // scaled at the word's width and used as a `.w` index
                // (codegen-patterns 5.2, "Computed indices"; bead
                // domain-pascal-69fe): MMAP_$INIT 0xE31A44..0xE31A50 (`div
                // 1024 + 1`, above), SAU5 MT_$GET_IOVA 0xE76DDA (`lsr.l
                // #8; lsr.l #2; lsl.w #2,D1; or.l (0x1a,A0,D1.w),D0`,
                // `rshft(...) + 1`, the 1 in the displacement), SAU5's
                // mt_$set_iomap 0xE75CBA and SM_C_$CINIT 0xE74FAA; a
                // longword variable stays `.l` (EC2_$REGISTER_EC1
                // 0xE429A4..0xE429AA `move.l (3736,A5),D0; lsl.l #2,D0`
                // into a 257-entry table; DIR's module-local 0xE533E6 at
                // 0xE5337E), with a constant part too (AUDIT's
                // audit_$log_cname_op 0xE4BF0E `lea (0,A6,D3.l),A0; lea
                // (-527,A0),A2`, `data.names[n1 + 1]` of a longword `n1`;
                // audit_$log_link_op 0xE4BD90).  HINT_$GET_HINTS 0xE4998E
                // has the `and.w` of one scaled by a multiply, then
                // `muls.w D3,D5` and `.l` (0xE49A5E too).
                let sign = ix.ty().sign;
                // Not the sum of words rev 8.7(127) widens (above); its
                // other computed longword indices are narrowed as the
                // kernel's (SR10.2 /com/db disasm_d_mc68020
                // bit_stream_ptr 0x42A66 `add.w D0,D0; lea (0,A5,D0.w),A0`
                // for `buf.w[(pc - start) div 2]`).
                if ix.ty().width == Width::Long && !widened_127 {
                    // Computed at the word's width where that gives the
                    // same low word ([`narrow`]): AST_$TOUCH_AREA SAU4
                    // 0xF803D0C `add.w D6,D4` for `ast_pmaps[seg_index,
                    // pages_done + page]` of an `integer` and a `0..65535`
                    // word (../source finding 760; the SAU2's alike).
                    let wty = Scalar::integer(Width::Word, sign);
                    ix = narrow(&ix, wty).unwrap_or_else(|| convert(ix, wty));
                    if !small_long && crate::by_mul_insn(*elem_size as i64) {
                        ix = convert(
                            convert(ix, Scalar::signed(Width::Word)),
                            Scalar::signed(Width::Long),
                        );
                    }
                }
            }
            // An array that is a part of its variable (a record's field, an
            // element of an outer array at a constant index other than the
            // first) in an overlay section of more than 0x8000 bytes: the
            // base the image takes for such a section's arrays, its start or
            // 60000 bytes in, is seen only for whole variables (and the
            // first element of one), at offsets 0 and 0x7C00 and beyond
            // (codegen-patterns 5.2, "Overlay sections of more than 0x8000
            // bytes"), so whether it follows the variable's offset or the
            // array's is not known.
            if let (Addr::Symbol { offset: ao, .. }, Some((vo, size))) = (&b, overlay_var(p, base))
            {
                if size > 0x8000 && i64::from(*ao) != i64::from(vo) {
                    return Err(unsupported(
                        e.span,
                        "an element of an array that is a part of its variable (a field, or an \
                         element at a constant index) in an overlay section of more than 0x8000 \
                         bytes (its base, the section's start or 60000 bytes in, is seen only \
                         for whole variables, codegen-patterns 5.2) is",
                    ));
                }
            }
            let offset = i32::try_from(-lo * s).map_err(|_| big())?;
            Ok(Addr::Index {
                base: Box::new(b),
                index: Box::new(ix),
                scale: *elem_size,
                offset,
            })
        }
        // `T(v)` with a field or element selected from it (`T(v).f`,
        // `T(v)[i]`; [`transfer_view`]): `v`'s own storage seen as `T`.
        ExprKind::Transfer(x) => {
            transfer_view(p, e, x)?;
            addr_of(p, x)
        }
        ExprKind::Call(_) if hidden_call(p, e).is_some() => {
            Err(unsupported(e.span, HIDDEN_CALL_USE))
        }
        _ => Err(unsupported(e.span, "this designator is")),
    }
}

/// Whether `e` reaches memory in place: a designator ([`SExpr::
/// is_designator`]), or a field or element of a type transfer of one
/// (`T(v).f`, [`transfer_view`]), or such a transfer itself.
fn in_place(e: &SExpr) -> bool {
    match &e.kind {
        ExprKind::Transfer(x) => in_place(x),
        ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => in_place(base),
        _ => e.is_designator(),
    }
}

/// Check type transfer `e`, `T(x)`, as the base of a field or element
/// selection (`T(v).f`, `T(v)[i]`): `x`'s storage read in place as type
/// `T` ([`addr_of`]).
///
/// Ref "Type Transfer Functions", p. 4-197: "Domain Pascal type transfer
/// functions enable you to change the type of a variable or expression
/// within a statement"; "the type transfer function does not change any
/// bits in the argument.  Domain Pascal just 'sees' the argument as a
/// value of the new type" (also C.3.19, p. C-11).  The reference shows
/// no selector after a transfer, but a value of a record or array type
/// has its fields and elements, and with no bits changed they are the
/// bytes of `x` at the field's offset.  The image reads them there, with
/// no copy (codegen-patterns 5.2, "Fields of a type-transferred
/// variable"): PROC1_$CREATE_P 0xE15156 `move.w (0xe,A6),D2` and 0xE15162
/// `move.w (0xc,A6),-(SP)`, the two words of its longword value
/// parameter; FILE_$SET_ACL 0xE5E08A `and.w (-0x44,A6),D0`, the third
/// word of a UID copy at (-0x48,A6); the module-local 0xE09A6A's argument
/// at AREA_$COPY 0xE092DE `move.w (-0xa,A6),-(SP)`, the low word of the
/// integer32 local at (-0xc,A6).
///
/// The reference says nothing of a transfer as a variable (an assignment
/// target, a `var` argument, `addr`, a `with` record; open question 46 in
/// docs/reference-clarifications.md): `dpc-sema` keeps such a selection a
/// value ([`SExpr::is_designator`] is false), so it is refused there.
/// Passed by address, `T(v)` to an `in` parameter is `v`'s address when
/// `v` is reached through a pointer (/lib/streams stream_$get_ec), a copy
/// when it is the routine's own (SMD_$UNMAP_DISPLAY_U; [`call`]); a field
/// or element of one is passed in place, best effort.  Refused too: a transfer of a value that is not
/// in memory (a function result, an expression: its temporary is not
/// seen), of another size (the integer-subrange exception, p. 4-197: the
/// bytes kept are then not `x`'s own), and of a volatile or device
/// object (no site).
fn transfer_view(p: &Program, e: &SExpr, x: &SExpr) -> Res<()> {
    if !in_place(x) {
        return Err(unsupported(
            e.span,
            "a field or element of a type transfer of a value that is not a variable (a \
             function result, an expression) is",
        ));
    }
    if p.types.size(x.ty) != p.types.size(e.ty) {
        return Err(unsupported(
            e.span,
            "a field or element of a type transfer between integer types of different sizes is",
        ));
    }
    if volatile_access(p, x).is_some() {
        return Err(unsupported(
            e.span,
            "a field or element of a type transfer of a volatile or device object is",
        ));
    }
    Ok(())
}

/// `index` split into its run-time part and the constant added to it
/// ([`addr_of`], `a[x + k]`): `x + k`, `k + x` and `x - k` of integers
/// (nested too), `(index, 0)` for any other expression.
fn index_constant_part(index: &SExpr) -> (&SExpr, i64) {
    let ExprKind::Binary { op, lhs, rhs } = &index.kind else {
        return (index, 0);
    };
    let constant = |x: &SExpr| x.value.as_ref().and_then(ConstValue::ordinal);
    let (x, k) = match op {
        BinOp::Add => match (constant(lhs), constant(rhs)) {
            (None, Some(k)) => (&**lhs, k),
            (Some(k), None) => (&**rhs, k),
            _ => return (index, 0),
        },
        BinOp::Sub => match constant(rhs) {
            Some(k) if constant(lhs).is_none() => (&**lhs, -k),
            _ => return (index, 0),
        },
        _ => return (index, 0),
    };
    let (x, j) = index_constant_part(x);
    (x, j + k)
}

/// The index `ix` (the value of `index`, a word) of an element of an
/// array whose bounds times the element size do not fit in 16 bits
/// ([`addr_of`]), as a `.l` index: widened to a longword, which the
/// selector scales at that width (codegen-patterns 5.2, "Word indices used
/// as `.l`"; bead domain-pascal-wkg).
///
/// The image chooses the form per index expression, not per array: the
/// PROC2 table at 0xEA551C (228-byte entries, about 70 of them) is indexed
/// `mulu.w #228` / `.w` by some values (PROC2_$SIGNAL 0xE3EFFC, an element
/// of the pid map; PROC2_$CREATE 0xE72AA0, an entry's `(-198)` link; 41
/// sites) and `muls.w #228` / `.l` by others (PROC2_$ACKNOWLEDGE 0xE3F378,
/// the same element held in a register; 90 sites, and 1 `mulu.w` / `.l`,
/// PROC2_$GET_DEBUGGER_PID 0xE41BAC), and one value goes `.w`
/// for a smaller element and `.l` for a larger one (SMD_$INQ_DISP_INFO
/// 0xE70172 ×96, 0xE70182 ×268; MMAP_$WS_SCAN `(-8190,A3)` ×20 at
/// 0xE0D436, ×128 at 0xE0D3DE).  So the range of its type decides, and a
/// variable (one load) whose type's range times the size does not fit is
/// widened by its type's sign:
///
/// - an unsigned word (a `0..65535`-style subrange): zero-extended,
///   `clr.l Dn; move.w x,Dn` (AREA_$DELETE 0xE07C4A..0xE07C5E, `area_id:
///   pinteger` into `areas[1..16#540]` of 48 bytes, compared unsigned at
///   0xE07C3E `bls`; 271 such `.l` indices), or `mulu.w #c` (47); into
///   another unit's array the selector takes it from a data register only
///   (the base's place against a load from memory is not settled,
///   `dpc-m68k` `other_unit_index`);
/// - a signed one with a negative lower bound (`integer`): `ext.l` (AREA_'s
///   module-local 0xE075CA at 0xE076DE; 240), or `muls.w #c` (122);
/// - a non-negative `integer16` subrange (`0..255`): as an unsigned word.
///   Typed sites, Reported by ../source: SR10.2 /lib/kslib indexes the
///   mailbox's 255 channel records of 204 bytes with Apollo's
///   `mbx_$chan_num_t = 0..mbx_$chn_max` (/sys/ins/mbx.ins.pas, chn_max
///   255) by `move.w; mulu.w #204` at all six sites (mbx_$qnotify 0x8660,
///   mbx_$sigwt 0x875A, mbx_$xlate_handle 0x14364, mbx_$fork 0x14A0A,
///   mbx_$open_xp 0xF516, dealloc 0xF164).  In the kernel, of the four
///   such values (types not known), three are zero-extended or `mulu.w`
///   (AST_$PURIFY 0xE05932) and one `muls.w` (SMD_$INQ_DISP_INFO
///   0xE7017E).  Only the index: the sign of such a subrange elsewhere is
///   bead domain-pascal-4x2's question.
///
/// Refused: a computed index (`.w` at the 39
/// sites into arrays that fit; zero-extended at the one site into an array
/// that does not, AREA_'s 0xE075CA at 0xE076C6, `areas[id + 1]` next to
/// `ext.l` for `areas[id]`, in a `for` loop's stepped pointers: a variable
/// with a constant part, which [`addr_of`] widens itself); a signed byte
/// index (no site).
///
/// An unsigned byte is an unsigned word first (Reported by ../source: /sys/dm/dm
/// et_case 0x19EBE `clr.w D1; move.b (213,A5),D1; mulu.w #1312,D1`, nine
/// sites; bead domain-pascal-b6dxo).
fn wide_index(p: &Program, index: &SExpr, ix: Expr) -> Res<Expr> {
    let refuse = |what: &str| {
        Err(unsupported(
            index.span,
            format!(
                "{what} into an array whose bounds times the element size do not fit in 16 bits \
                 (codegen-patterns 5.2, \"Word indices used as `.l`\"; bead domain-pascal-wkg) is"
            ),
        ))
    };
    if p.types.size(index.ty) == 1 && p.types.ordinal_range(index.ty).is_some_and(|(lo, _)| lo >= 0) {
        let word = convert(ix, Scalar::integer(Width::Word, Sign::Unsigned));
        return Ok(convert(word, Scalar::integer(Width::Long, Sign::Unsigned)));
    }
    if p.types.size(index.ty) != 2 {
        return refuse("a signed byte index (no site)");
    }
    // A variable: its value is one load (a packed record's field at a
    // byte boundary too).
    if !matches!(ix, Expr::Load { .. }) {
        // Best effort (not byte-identical): the word computed, then
        // widened by its own sign (zero-extended as at AREA_'s 0xE076C6
        // for an unsigned one, `ext.l` for a signed one).
        if let Err(e) = refuse(
            "a computed word index (into arrays that fit, `.w` at the 39 sites whose \
             computation is visible; into one that does not, zero-extended at the one site \
             known, AREA_'s module-local 0xE075CA at 0xE076C6, `areas[id + 1]` next to `ext.l` \
             for `areas[id]`)",
        ) {
            dpc_syntax::diag::best_effort(e)?;
        }
        let sign = ix.ty().sign;
        return Ok(convert(ix, Scalar::integer(Width::Long, sign)));
    }
    let sign = sign_of(&p.types, index.ty);
    let negative = p
        .types
        .ordinal_range(index.ty)
        .is_some_and(|(lo, _)| lo < 0);
    if !negative && sign == Sign::Signed {
        // Read as an unsigned word, so scaled with `mulu.w` (kslib).
        let Expr::Load { addr, ty } = ix else { unreachable!() };
        let ix = Expr::Load { addr, ty: Scalar { sign: Sign::Unsigned, ..ty } };
        return Ok(convert(ix, Scalar::integer(Width::Long, Sign::Unsigned)));
    }
    Ok(convert(ix, Scalar::integer(Width::Long, sign)))
}

/// The offset of the variable designator `e` is a part of (through fields
/// and constant indices) and the size of its section, when that variable
/// is in an overlay section ([`addr_of`]).
fn overlay_var(p: &Program, e: &SExpr) -> Option<(u32, u32)> {
    match &e.kind {
        ExprKind::Var { var, .. } => match &p.var(*var).storage {
            Storage::Static {
                offset, section, ..
            } if is_overlay(p, section) => {
                let size = p
                    .data_sections
                    .iter()
                    .find(|(n, _)| n == section)
                    .map_or(0, |(_, s)| *s);
                Some((*offset, size))
            }
            _ => None,
        },
        ExprKind::Field { base, .. } | ExprKind::Transfer(base) => overlay_var(p, base),
        ExprKind::Index { base, index, .. } if index.value.is_some() => overlay_var(p, base),
        _ => None,
    }
}

/// `a`, an address in the enclosing routine's terms, as seen from a
/// routine nested in it: its frame objects through the static link.
fn enclosing(a: Addr) -> Addr {
    match a {
        Addr::Frame(o) => Addr::Enclosing(o),
        Addr::Indirect { base, offset } => match *base {
            Expr::Load {
                addr: Addr::Frame(s),
                ty,
            } => Addr::Indirect {
                base: Box::new(Expr::Load {
                    addr: Addr::Enclosing(s),
                    ty,
                }),
                offset,
            },
            b => Addr::Indirect {
                base: Box::new(b),
                offset,
            },
        },
        other => other,
    }
}

thread_local! {
    /// The external variables a main program has named so far
    /// ([`extern_cell`], [`Module::extern_cells`]).
    /// The region of a position-independent unit being lowered
    /// (`lower/pic.rs`), whose cells [`extern_cell`] gives.
    static PIC_REGION: std::cell::RefCell<Option<pic::Regions>> = const { std::cell::RefCell::new(None) };
    static EXTERN_CELLS: std::cell::RefCell<Vec<String>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// A main program reaches another unit's variable through a cell below its
/// data base holding the variable's address, one cell per variable, the
/// first named at `(-4,A5)`: /com/acl's A5 is .data + 0xC, and it has three
/// external variables (`movea.l (-4,A5),A0` 0x89D8, `(-8,A5)` 0x89DE,
/// `move.l (-12,A5),-(SP)` 0x8DC6).  Across /com, code reads every cell
/// below A5 in 72 of the 76 programs with a `lea` entry; that those cells are
/// external variables' is Verified only for acl (the kernel's far constants
/// use such cells too, codegen-patterns 4).  The kernel's modules reach an
/// external variable by its absolute address, so this is the program's form;
/// modules linked into such binaries are not surveyed.
fn extern_cell(symbol: &str) -> Addr {
    // A position-independent unit: the cell's place in the region
    // (`lower/pic.rs`).
    if let Some(o) = pic_cell_offset(symbol) {
        return Addr::Indirect {
            base: Box::new(Expr::Load {
                addr: Addr::Static(o),
                ty: Scalar {
                    pointer: true,
                    ..Scalar::unsigned(Width::Long)
                },
            }),
            offset: 0,
        };
    }
    let k = EXTERN_CELLS.with(|c| {
        let mut c = c.borrow_mut();
        match c.iter().position(|s| s == symbol) {
            Some(k) => k,
            None => {
                c.push(symbol.to_string());
                c.len() - 1
            }
        }
    });
    Addr::Indirect {
        base: Box::new(Expr::Load {
            addr: Addr::Static(-4 * (k as i32 + 1)),
            ty: Scalar {
                pointer: true,
                ..Scalar::unsigned(Width::Long)
            },
        }),
        offset: 0,
    }
}

/// The address of another unit's variable `symbol` (`extern`, ref 7.2):
/// through its cell below the data base in a program's own data section
/// ([`extern_cell`]; codegen-patterns 4, "Main programs"; only a routine
/// with the unit's data base has the cells), else its symbol.
fn extern_addr(p: &Program, symbol: &str) -> Addr {
    // Position-independent: every data section has its own region, so the
    // cell is the current section's (`lower/pic.rs`).
    if p.pic {
        if let Some(o) = pic_cell_offset(symbol) {
            return Addr::Indirect {
                base: Box::new(Expr::Load {
                    addr: Addr::Static(o),
                    ty: Scalar {
                        pointer: true,
                        ..Scalar::unsigned(Width::Long)
                    },
                }),
                offset: 0,
            };
        }
    }
    let own = DATA_SECTION.with(|d| d.borrow().as_deref() == Some(&p.data_section));
    // Rev 8.89: a separately compiled module reaches the standard files so,
    // and other units' variables by their absolute addresses (cc.m68k
    // 0x96F6E `movea.l (-4,A5),A2 ... pea (A2)`, 0x58FF6 `move.l (-4,A5),-(SP)`; all 111 writes,
    // in routines that use both, 0xDB07C; bead domain-pascal-8c4h).
    let standard_file = rev_8_89(p)
        && (symbol.eq_ignore_ascii_case("pas_$output") || symbol.eq_ignore_ascii_case("pas_$input"));
    // `--extern-cells`: those it lists.
    let celled = match &p.extern_cell_names {
        Some(names) => names
            .iter()
            .any(|n| n.eq_ignore_ascii_case(symbol) || n == "$" && symbol.contains('$')),
        None => p.is_program || p.module_extern_cells,
    };
    if (celled || standard_file) && own && p.extern_cells {
        return extern_cell(symbol);
    }
    Addr::Symbol {
        name: symbol.to_string(),
        offset: 0,
    }
}

/// The offset of `symbol`'s cell in the region of the position-independent
/// unit being lowered (`lower/pic.rs`), `None` outside one.
fn pic_cell_offset(symbol: &str) -> Option<i32> {
    let section = pic_section();
    PIC_REGION.with(|r| r.borrow_mut().as_mut().map(|r| r.get_mut(&section).cell(symbol)))
}

/// The cells of the region of the position-independent unit being lowered
/// that hold another data section's base ([`Function::section_cells`]), an
/// overlay section's too.
fn pic_section_cells(p: &Program) -> Vec<i32> {
    let section = pic_section();
    let overlays: Vec<String> = p
        .vars
        .iter()
        .filter_map(|v| match &v.storage {
            Storage::Static { section, .. } if is_overlay(p, section) => {
                Some(crate::overlay_symbol(section))
            }
            _ => None,
        })
        .collect();
    PIC_REGION.with(|r| {
        let r = r.borrow();
        let region = r.as_ref().and_then(|r| r.get(&section));
        let mut cells: Vec<i32> = region
            .iter()
            .flat_map(|g| &g.cells)
            .filter(|(key, _)| {
                key.starts_with("\0data:") && key.ends_with(":0") || overlays.contains(key)
            })
            .map(|(_, &o)| o)
            .collect();
        cells.sort();
        cells
    })
}

/// The data section whose region the routine being lowered uses: its own.
fn pic_section() -> String {
    DATA_SECTION.with(|d| d.borrow().clone()).unwrap_or_default()
}

/// Whether the region of the position-independent unit being lowered has
/// a cell for `symbol` already (the region pass gave it one).
fn pic_region_has(symbol: &str) -> bool {
    let section = pic_section();
    PIC_REGION.with(|r| {
        r.borrow()
            .as_ref()
            .is_some_and(|r| r.get(&section).is_some_and(|g| g.cells.contains_key(symbol)))
    })
}

/// The load of routine `symbol`'s cell below the data base in a
/// position-independent unit (`--pic`), for a call through it: `None`
/// elsewhere, or where the routine has no data base to reach it by.
/// A call of the run time's routine `symbol` (PAS_$WRITE, PAS_$NEW, ...):
/// in a position-independent unit through its cell, a pass-B cell at its
/// first call like any routine's (Reported by ../source: db's rw.pas,
/// pas_$write A5-24 and pas_$writeln A5-28 in call order; `lower/pic.rs`).
fn runtime_callee(p: &Program, symbol: &str) -> Callee {
    match pic_routine_cell(p, symbol) {
        Some(cell) => Callee::Pointer(Box::new(cell)),
        None => Callee::External(symbol.to_string()),
    }
}

fn pic_routine_cell(p: &Program, symbol: &str) -> Option<Expr> {
    if !p.pic {
        return None;
    }
    // The cell of the region of the routine's own data section.
    pic_cell_offset(symbol).map(|o| Expr::Load {
        addr: Addr::Static(o),
        ty: ptr_scalar(p),
    })
}

fn var_addr(p: &Program, id: VarId, span: Span) -> Res<Addr> {
    let v = p.var(id);
    match &v.storage {
        Storage::Extern { symbol } => Ok(extern_addr(p, symbol)),
        Storage::Frame { offset } => Ok(Addr::Frame(*offset)),
        // The result's place, through the hidden address in the first
        // argument slot, as an `out` parameter's object (ACL_$DEFAULT_ACL
        // 0xE478C8 `movea.l (0x8,A6),A2; move.l (A1)+,(A2)`).
        // A local beyond `link.w` (bead domain-pascal-338r): through the
        // pointer slot the prologue sets (the DOMAIN C compiler's
        // ra_$collapse_conflict_graph, reported: cc.a88k 0x26B03A
        // `movea.l (-106,A6),A2`).
        Storage::HiddenResult { slot } | Storage::OutOfFrame { slot } => Ok(Addr::Indirect {
            base: Box::new(Expr::Load {
                addr: Addr::Frame(*slot),
                ty: ptr_scalar(p),
            }),
            offset: 0,
        }),
        Storage::Param { index } => {
            let owner = v.owner.expect("a parameter has an owner routine");
            let prm = &p.routine(owner).params[*index];
            match prm.passing() {
                // val_param word at (8,A6): PROC1_$TST_LOCK 0xE148D4.
                Passing::ByValue => Ok(Addr::Frame(prm.value_offset)),
                // A value parameter passed by address: the body refers to
                // the callee's copy (ref 5.2 Table 5-1, p. 5-5, "makes
                // direct references to them"), so an assignment never
                // reaches the caller's object, and `addr` or passing it on
                // by address names the copy (DIR_$GET_ENTRYU 0xE4D55E `pea
                // (-8,A6)`, its UID copied at 0xE4D512..0xE4D51A).
                Passing::ByAddress if prm.copy_offset.is_some() => {
                    Ok(Addr::Frame(prm.copy_offset.unwrap()))
                }
                // By address: the slot holds a pointer (LOG_$READ 0xE17810
                // `movea.l (0xc,A6),A0; move.w (A0),...`).
                Passing::ByAddress => {
                    let width = ptr_scalar(p).width;
                    let slot = Expr::Load {
                        addr: Addr::Frame(prm.value_offset),
                        ty: Scalar {
                            pointer: true,
                            ..Scalar::unsigned(width)
                        },
                    };
                    Ok(Addr::Indirect {
                        base: Box::new(pointing_at(p, slot, prm.ty)),
                        offset: 0,
                    })
                }
            }
        }
        // The unit's data area (codegen-patterns 4): `(d,A5)` on m68k; of
        // another data section than the routine's, that section's block
        // (codegen-patterns 11, "Data per section").  A variable of an
        // overlay section is an offset into the section's symbol, as
        // another unit's object (codegen-patterns 11, "Overlay sections":
        // never through A5; PCHIST_$CNTL 0xE5CD1A `tst.w (0xe8604e).l`,
        // PCHIST_UNWIRED_D+0x936; 0xE5CE46 `movea.l #0xe85718,A2`, the
        // section's start, for fields at `(0x510,A2)`; `tools/sectsurvey.py
        // overlays`).
        Storage::Static {
            offset, section, ..
        } => {
            let offset = i32::try_from(*offset)
                .map_err(|_| unsupported(span, "a static variable at this offset is"))?;
            if is_overlay(p, section) {
                let name = crate::overlay_symbol(section);
                // In a position-independent unit through one cell for the
                // section's base, a pass-A cell like an extern variable's,
                // the field at its offset (Reported by ../source: db's
                // os_cmds_$data, eval A5-72, dbcmds and os_cmds A5-20,
                // `movea.l (-n,A5),An; (field,An)`).
                if p.pic {
                    if let Some(o) = pic_cell_offset(&name) {
                        return Ok(Addr::Indirect {
                            base: Box::new(Expr::Load {
                                addr: Addr::Static(o),
                                ty: ptr_scalar(p),
                            }),
                            offset,
                        });
                    }
                }
                return Ok(Addr::Symbol { name, offset });
            }
            let own = DATA_SECTION.with(|d| d.borrow().as_ref().is_none_or(|s| s == section));
            // A position-independent unit's own variable beyond A5+32767:
            // through its cell (`lower/pic.rs`; send_alarm A5-84).
            if own && p.pic && large_static(p, offset) {
                if let Some(o) =
                    PIC_REGION.with(|r| {
                        r.borrow_mut().as_mut().map(|r| r.get_mut(section).data_cell(offset))
                    })
                {
                    return Ok(Addr::Indirect {
                        base: Box::new(Expr::Load {
                            addr: Addr::Static(o),
                            ty: Scalar {
                                pointer: true,
                                ..Scalar::unsigned(Width::Long)
                            },
                        }),
                        offset: 0,
                    });
                }
            }
            // Of another data section than the routine's, in a
            // position-independent unit: through the cell holding that
            // section's base, which the region pass gave it, the variable
            // at its offset (`lower/pic.rs`; Reported by ../source: pmlib
            // NAME_$INIT 0x27C64..0x27C9A `movea.l (-20,A5),A1` then
            // `(16,A1)`, `(8,A1)`, `(A1)`; bead domain-pascal-43px).
            if !own && p.pic {
                let key = pic::Region::other_data_key(section, 0);
                if pic_region_has(&key) {
                    if let Some(o) = pic_cell_offset(&key) {
                        return Ok(Addr::Indirect {
                            base: Box::new(Expr::Load {
                                addr: Addr::Static(o),
                                ty: ptr_scalar(p),
                            }),
                            offset,
                        });
                    }
                }
            }
            Ok(if own {
                Addr::Static(offset)
            } else {
                Addr::OtherStatic {
                    section: section.clone(),
                    offset,
                }
            })
        }
    }
}

/// A procedure call statement (ref 5.2).
///
/// - The callee: a routine of this unit with a body is called
///   PC-relative ([`Callee::Local`], `bsr`), any other declared routine
///   through its symbol ([`Callee::External`], `jsr abs.l`):
///   codegen-patterns 1.6 (0xE00F02 `bsr.s` to the module-local
///   0xE00EB0; 0xE00EF6 `jsr ML_$LOCK`).  A routine of this unit in
///   another code section than the caller's becomes [`Callee::Section`]
///   once the caller is lowered ([`set_call_sections`]), so that calls
///   in statements and in expressions see the caller's section alike
///   (bead domain-pascal-86o).  Through a routine
///   pointer ([`Callee::Pointer`], `jsr (An)`, 0xE0B3F0): the conventions,
///   modes and pad of the pointer type's signature (`val_param` on the
///   type, ref p. 4-146; [`routine_pointer`]).
/// - The arguments, in parameter order, each with its parameter's
///   convention from `dpc-sema` (ref 5.2 Table 5-1): by value, the value
///   at the parameter's width (a constant takes the parameter's type);
///   by address, the address of a designator; a constant by address is
///   its cell in the code section ([`Addr::Const`], `pea (d,PC)`; for a
///   `univ` parameter see `univ_const_type`), the address of a symbol
///   a cell holding it ([`PoolConst::address`], [`symbol_address`]), an
///   expression by address its frame temporary ([`Arg::Temp`]):
///   codegen-patterns 1.5 (TERM_$SEND_KBD_STRING 0xE1AB0C, TONE_$ENABLE
///   0xE1ACFC).  A variable of another size than its value or `in`
///   parameter (a converted copy) is not supported yet.
/// - The pad: the callee's `arg_pad` (codegen-patterns 1.4), or for a
///   `variable` routine called with fewer arguments (ref 5.5.5) that of
///   the slots pushed (below).
fn call(p: &Program, c: &SCall, span: Span) -> Res<Call> {
    let statement = CALL_STATEMENT.replace(false);
    refuse_unknown_result(p, c, span)?;
    // The parameters as (mode, univ, type), and the pad.
    let (callee, params, pad): (Callee, Vec<(ParamMode, bool, TypeId)>, u32) = match &c.callee {
        SCallee::Routine(id) => {
            let r = p.routine(*id);
            let callee = if r.external || r.body.is_none() {
                // In a position-independent unit, through the routine's
                // cell below the data base, `movea.l (-n,A5),A0; jsr (A0)`
                // (Reported by ../source: SR10.2 /com/prf, send_alarm, the
                // extern survey's PIC binaries; [`extern_cell`]).
                match pic_routine_cell(p, &r.symbol) {
                    Some(cell) => Callee::Pointer(Box::new(cell)),
                    None => Callee::External(r.symbol.clone()),
                }
            } else {
                Callee::Local(r.symbol.clone())
            };
            let params = r.params.iter().map(|q| (q.mode, q.univ, q.ty)).collect();
            (callee, params, r.arg_pad)
        }
        SCallee::Pointer(x) => {
            let TypeKind::RoutinePointer(sig) = p.types.kind(x.ty) else {
                unreachable!("a call through a value that is not a routine pointer")
            };
            let params = sig.params.iter().map(|q| (q.mode, q.univ, q.ty)).collect();
            (
                Callee::Pointer(Box::new(routine_pointer(p, x)?)),
                params,
                sig.arg_pad,
            )
        }
    };
    // ref 5.5.5, p. 5-17: `options(variable)` lets a call stop short (the
    // checker holds other routines to the full list).  The arguments given
    // are pushed as usual: /com/acl 0x8218 `error_$print_format` with six of
    // its sixteen, `lea (24,SP),SP` after.  Those are all by address, so
    // there is no pad; with word slots the pad is that of what is pushed
    // (codegen-patterns 1.4): DOMAIN C 6.9, cc.a88k 0x24BC40 `subq.l #2,SP`
    // and 10 bytes, 0x246EAE 10 of a possible 18, 0x2498AA 18 bytes, `lea
    // (20,SP),SP` after (reported by domain-c; bead domain-pascal-fl4c9).
    let pad = if c.args.len() < params.len() {
        let pushed: u32 = c.args.iter().map(|a| a.conv.slot_size).sum();
        (4 - pushed % 4) % 4
    } else {
        pad
    };
    let mut args = Vec::new();
    for (i, (a, &(mode, univ, prm_ty))) in c.args.iter().zip(&params).enumerate() {
        let slot = a.conv.slot_size;
        // A record under `c_param` with the target's C convention
        // (`ParamConv::record`) is passed as its address, whose bytes the
        // backend moves as the convention says ([`ArgAbi::Record`]).
        let passing = if a.conv.record.is_some() {
            Passing::ByAddress
        } else {
            a.conv.passing
        };
        args.push(match passing {
            Passing::ByValue => {
                // A real parameter given anything but a variable, a real
                // constant or a function's result of its precision
                // ([`real::arg_value`]).  A `univ` one takes the bits of
                // what is not a real.
                if let Some(q) = real::prec_of(p, prm_ty) {
                    if !univ || real::prec_of(p, a.expr.ty) == Some(q) {
                        if let Some(arg) = real::arg_value(p, &a.expr, q, slot)? {
                            args.push(arg);
                            continue;
                        }
                    }
                }
                let size = p.types.size(prm_ty);
                let width = width_of_type(&p.types, prm_ty).ok_or_else(|| {
                    unsupported(a.expr.span, format!("a {size}-byte value argument is"))
                })?;
                let ty = scalar_of_type(&p.types, prm_ty, width);
                let value = match &a.expr.value {
                    // `nil` pushed: `clr.l -(SP)` at NET_IO_$PUT_IN_SOCK
                    // 0xE0E4CC and NET_IO_$PUT_IN_SOCK_INT 0xE0E506.  The
                    // 19 `move.l #0,-(SP)` (all EC_$WAIT arguments) are
                    // not `nil`: their immediates are in the binder's
                    // RELOC table, a symbol at 0 (the map's EC_$NIL_EC),
                    // pushed as TIME_$CLOCKH_EC is beside them at FLP's
                    // EXCS 0xE3E2B6; so are DXM_$HELPER_COMMON 0xE171F2's
                    // and PKT_$PING_SERVER 0xE12C14's `movea.l #0,A2`
                    // pushed with `pea (A2)` (`tools/nilsurvey.py push`,
                    // `areg`; bead domain-pascal-73sx).  So `nil` is the
                    // pointer 0, pushed as any longword 0 (`clr.l -(SP)`,
                    // codegen-patterns 1.5 "Zero").  At both sites it is
                    // the first argument and its one neighbour a
                    // parameter (`move.w (8,A6),-(SP)` pushed just
                    // before it, 0xE0E4C8); a `nil` next to another constant
                    // argument has no site, and the original might have
                    // treated the pair otherwise (CLAUDE.md 3.4, merged
                    // word constants), so it is refused.
                    Some(ConstValue::Nil) => {
                        let is_const = |b: &dpc_sema::program::Arg| {
                            matches!(b.conv.passing, Passing::ByValue) && b.expr.value.is_some()
                        };
                        if [i.checked_sub(1), Some(i + 1)]
                            .into_iter()
                            .flatten()
                            .filter_map(|j| c.args.get(j))
                            .any(is_const)
                        {
                            best_effort(
                                a.expr.span,
                                "`nil` passed by value next to another constant argument (no \
                                 site; NET_IO_$PUT_IN_SOCK 0xE0E4CC has none beside it) is",
                            )?;
                        }
                        stored_const(&ConstValue::Nil, ty, a.expr.span)?
                    }
                    Some(v) => const_of(v, ty, a.expr.span)?,
                    // A set expression takes the parameter's size (`[k]`
                    // pushed: DISK_$FORMAT 0xE3D4E2..0xE3D4E6 `clr.w D1;
                    // bset D3,D1; move.w D1,-(SP)`, codegen-patterns 5.1).
                    None if is_set(p, prm_ty) => set_value(p, &a.expr, ty)?,
                    // Another width: converted as in an assignment
                    // ([`assign_convert`]).  Widened: APP_$RECEIVE
                    // 0xE008E6..0xE008EC `clr.l D1; move.w (994,A3),D1;
                    // move.l D1,-(SP)` (a `0..65535` field to an integer32
                    // `val_param`); SOCK_$CLOSE 0xE16008..0xE1600E `clr.w
                    // D1; move.b (27,A2),D1; move.w D1,-(SP)` (a `[byte]
                    // 0..255` field to an integer).  Narrowed: DBUF_$GET_
                    // BLOCK 0xE3A5F2..0xE3A5F6 `rshft` of a longword, its
                    // low word pushed; LOG_$ADD 0xE1775E `move.w D5,-(SP)`.
                    None => {
                        let v = value_of(p, &a.expr)?;
                        let vb = v.ty().bytes();
                        let what = format!(
                            "passing a {vb}-byte value to a {}-byte parameter is",
                            width.bytes()
                        );
                        match assign_convert(p, &a.expr, v.clone(), ty) {
                            Some(c) => c,
                            None => narrow_best_effort(p, &a.expr, v, ty, a.expr.span, &what)
                                .unwrap_or_else(|| Err(unsupported(a.expr.span, &what)))?,
                        }
                    }
                };
                Arg::Value { value, slot }
            }
            Passing::ByAddress => {
                // A real parameter given anything but a variable of its
                // precision: computed into a temporary ([`real::arg`]).
                if let Some(q) = real::prec_of(p, prm_ty) {
                    // A double function's result, of the parameter's
                    // precision: its temporary's address, as a record
                    // result's below (best effort; bead domain-pascal-ba22).
                    let same = p.types.size(a.expr.ty) == p.types.size(prm_ty);
                    if !univ && !(same && hidden_call(p, &a.expr).is_some()) {
                        if let Some(arg) = real::arg(p, &a.expr, q)? {
                            args.push(arg);
                            continue;
                        }
                    }
                }
                // A real expression to a `univ` parameter of another type:
                // its own value in a temporary (Reported by ../source:
                // /lib/gprlib gdm_debug 0x46AF4, `instr[i] * scale` to a
                // `univ` integer32 of vfmt_$ws; gap 171, bead
                // domain-pascal-jt4w).
                if univ && a.expr.value.is_none() && !a.expr.is_designator() {
                    if let (Some(q), true) = (
                        real::prec_of(p, a.expr.ty),
                        hidden_call(p, &a.expr).is_none()
                            && !matches!(a.expr.kind, ExprKind::Transfer(_)),
                    ) {
                        if let Some(arg) = real::arg(p, &a.expr, q)? {
                            args.push(arg);
                            continue;
                        }
                    }
                }
                // A bit field of a packed record has no address (ref
                // 3.10.3): passed as an expression, its value in a frame
                // temporary (below).  Best effort (not byte-identical; bead
                // domain-pascal-eoc6): no site.
                let bits = bit_field(p, &a.expr)?.is_some();
                // `T(v)`, `T` an integer type narrower than the integer
                // variable `v`: as `v` itself (Reported by ../source:
                // SR10.2 /lib/gprlib gpr_$set_text_value row 918 0xEE02,
                // `smd_$text_color(integer(value))`, `move.l D3,(-4,A6);
                // pea (-2,A6)`, the local's home; gap 126, bead
                // domain-pascal-flc4).  A transfer to a shorter type keeps
                // the low-order part for integers (as an assignment).
                let whole = match &a.expr.kind {
                    ExprKind::Transfer(x)
                        if !univ
                            && a.expr.value.is_none()
                            && x.is_designator()
                            && matches!(mode, ParamMode::Value | ParamMode::In)
                            && p.types.is_integer(x.ty)
                            && p.types.is_integer(a.expr.ty)
                            && p.types.is_integer(prm_ty)
                            && p.types.size(a.expr.ty) == p.types.size(prm_ty)
                            && p.types.size(x.ty) > p.types.size(prm_ty)
                            && volatile_access(p, x).is_none()
                            && bit_field(p, x)?.is_none() =>
                    {
                        Some(&**x)
                    }
                    _ => None,
                };
                if (a.needs_temp && a.expr.is_designator() && !bits) || whole.is_some() {
                    let arg = whole.unwrap_or(&a.expr);
                    let what = "passing a variable of another size to a value or `in` parameter \
                                (a converted copy, codegen-patterns 1.5) is";
                    // Best effort for integers (bead domain-pascal-5kgg):
                    // the value converted as in an assignment into a frame
                    // temporary of the parameter's size, whose address is
                    // passed, as for an expression.
                    // A variable of a larger set (one machine word or less,
                    // or big-endian): its last bytes hold the smaller
                    // set's members (ref 3.9.3), so their address in place
                    // (Reported by ../source: /lib/gprlib blt
                    // gao_additive_blt 0x62A46 `pea (-94,A2)`, a `set of
                    // 0..31` for an `in` one of 0..15; gap 178, bead
                    // domain-pascal-up78).
                    let (vs, ps) = (p.types.size(arg.ty), p.types.size(prm_ty));
                    if is_set(p, arg.ty)
                        && is_set(p, prm_ty)
                        && vs > ps
                        && (p.big_endian || vs <= 4)
                        && volatile_access(p, arg).is_none()
                    {
                        let low = if p.big_endian { (vs - ps) as i32 } else { 0 };
                        args.push(Arg::Address {
                            addr: addr_of(p, arg)?.offset_by(low),
                            slot,
                            writable: false,
                            held: crate::HeldArg::default(),
                        });
                        continue;
                    }
                    let width = width_of_type(&p.types, prm_ty);
                    let (Some(width), true, true) = (
                        width,
                        p.types.is_integer(arg.ty),
                        p.types.is_integer(prm_ty),
                    ) else {
                        return Err(unsupported(a.expr.span, what));
                    };
                    // A larger integer variable: the address of its
                    // low-order bytes, which hold the value narrowed as in
                    // an assignment (the callee copies a value parameter
                    // and may not write an `in` one).  Reported, not the
                    // kernel: SR10.2 /lib/dblib's coff_ldm and
                    // coff_dst_info pass an integer32's low word to an `in
                    // integer` (bead domain-pascal-15kt).  Best effort.
                    let (vs, ps) = (p.types.size(arg.ty), width.bytes());
                    if vs > ps && volatile_access(p, arg).is_none() {
                        best_effort(
                            a.expr.span,
                            "passing a larger integer variable by address to a smaller value or \
                             `in` parameter (the address of its low-order bytes; no kernel site) is",
                        )?;
                        let low = if p.big_endian { (vs - ps) as i32 } else { 0 };
                        // A value parameter the routine copied at its entry
                        // is held in a register: the value is stored in a
                        // temporary, whose low-order part is passed
                        // (Reported by ../source: /lib/gprlib
                        // gpr_$$rgb_support row 404 0x1CDB2 `move.l
                        // (A0),D2; ...; move.l D2,(-80,A6); pea
                        // (-78,A6)`; gap 135, bead domain-pascal-msxw).
                        // An `in` parameter is passed in place, as the
                        // variable it names: /com/edsd put_sd_info 0x909C
                        // `movea.l (12,A6),A0; pea (2,A0)` and ten more
                        // routines of /lib.
                        if matches!(&arg.kind, ExprKind::Var { var, .. }
                            if matches!(p.var(*var).storage, Storage::Param { .. }))
                            && matches!(addr_of(p, arg)?, Addr::Frame(o) if o < 0)
                        {
                            args.push(Arg::Temp {
                                value: value_of(p, arg)?,
                                offset: 0,
                                slot,
                                low,
                            });
                            continue;
                        }
                        args.push(Arg::Address {
                            addr: addr_of(p, arg)?.offset_by(low),
                            slot,
                            writable: false,
                            held: crate::HeldArg::default(),
                        });
                        continue;
                    }
                    best_effort(a.expr.span, what)?;
                    let ty = Scalar::integer(width, sign_of(&p.types, prm_ty));
                    let v = value_of(p, &a.expr)?;
                    let value = match assign_convert(p, &a.expr, v.clone(), ty) {
                        Some(c) => c,
                        None => Expr::Convert {
                            value: Box::new(v),
                            ty,
                            in_place: false,
                        },
                    };
                    args.push(Arg::Temp {
                        value,
                        offset: 0,
                        slot,
                        low: 0,
                    });
                    continue;
                }
                // A variable of another size than its `var`, `out` or `in
                // out` parameter: a record whose size an alignment
                // attribute changed (ref 3.15.6.2, Figure 3-21 p. 3-67:
                // `[aligned(2)]` rounds it up; Figure 3-26 p. 3-71), which
                // is compatible with the plain record (`[attrs] T` is `T`).
                // The callee would read or write the parameter's size at
                // the argument's address.
                if !univ
                    && a.expr.is_designator()
                    && a.expr.value.is_none()
                    && matches!(mode, ParamMode::Var | ParamMode::Out | ParamMode::InOut)
                    && p.types.size(a.expr.ty) != p.types.size(prm_ty)
                {
                    return Err(unsupported(
                        a.expr.span,
                        format!(
                            "passing a {}-byte variable to a {}-byte `var`, `out` or `in out` \
                             parameter (an alignment attribute changes a record's size, ref \
                             3.15.6.2) is",
                            p.types.size(a.expr.ty),
                            p.types.size(prm_ty)
                        ),
                    ));
                }
                if let Some(v) = &a.expr.value {
                    // A constant: its cell in the code section (codegen-
                    // patterns 1.5, "Constant by address"), holding the
                    // value as the parameter's type (a `univ` one: see
                    // `univ_const_type`).
                    let ty = if univ {
                        univ_const_type(p, v, a.expr.ty, prm_ty, a.expr.span)?
                    } else {
                        prm_ty
                    };
                    let mut cell = pool_const(p, v, ty, a.expr.span)?;
                    if univ && univ_cell_apart(p, a.expr.ty, prm_ty) {
                        cell.key |= 1 << 31;
                    }
                    args.push(Arg::Address {
                        addr: Addr::Const(cell),
                        slot,
                        writable: false,
                        held: crate::HeldArg::default(),
                    });
                    continue;
                }
                // `T(v).f` by address: whether the original passed `v`'s
                // bytes in place or a copy, as for an expression, is not
                // seen ([`transfer_view`]).
                if !matches!(a.expr.kind, ExprKind::Transfer(_)) && a.expr.selects_transfer() {
                    // Best effort: in place (bead domain-pascal-5kgg).
                    best_effort(
                        a.expr.span,
                        "a field or element of a type transfer passed by address (in place or \
                         as a copy: no site known) is",
                    )?;
                }
                // `T(v)` itself to an `in` parameter, `v` of the same size
                // reached through a pointer (a by-address parameter, `q^`):
                // `v`'s address, no copy (Reported by ../source: SR10.2
                // /lib/streams stream_$get_ec 0x116F8, `ios_$get_ec(strid,
                // ios_$ec_key_t(key), ...)` is `pea (A3)`, the by-address
                // key passed on as it is).  A transfer changes no bits (ref
                // "Type Transfer Functions", p. 4-197), as for `T(v).f`
                // ([`transfer_view`]).  A variable of the routine's own
                // frame or data keeps the copy of an expression:
                // SMD_$UNMAP_DISPLAY_U 0xE6F9CE `move.l D2,(-8,A6); pea
                // (-8,A6)` for `integer32(va)`, the local `va` held in D2.
                // Other modes and sizes: the copy too (no site).
                let mut transferred = false;
                if let ExprKind::Transfer(x) = &a.expr.kind {
                    if mode == ParamMode::In
                        && in_place(x)
                        && p.types.size(x.ty) == p.types.size(a.expr.ty)
                        // An integer of another size than an integer
                        // parameter is converted, as any expression: the
                        // callee would read beyond `v` (bead
                        // domain-pascal-epys).
                        && (p.types.size(a.expr.ty) == p.types.size(prm_ty)
                            || !p.types.is_integer(a.expr.ty)
                            || !p.types.is_integer(prm_ty))
                        && volatile_access(p, x).is_none()
                        && bit_field(p, x)?.is_none()
                    {
                        let addr = addr_of(p, x)?;
                        // In the unit's own or a section's data too
                        // (/lib/gprlib process_event row 2248 0x1B55C `pea
                        // (36,A0)`, a pointer in common_static; gap 145).
                        // An element at a run-time index of such an array
                        // too (/sys/spm/spm 0xA530 `lsl.l #2,D4; lea
                        // (0,A5,D4.l),A0; pea (2196,A0)`; bead
                        // domain-pascal-5sdxk).
                        fn outside(a: &Addr) -> bool {
                            match a {
                                Addr::Indirect { .. }
                                | Addr::Static(_)
                                | Addr::OtherStatic { .. }
                                | Addr::Symbol { .. } => true,
                                Addr::Index { base, .. } => outside(base),
                                _ => false,
                            }
                        }
                        if outside(&addr) {
                            args.push(Arg::Address {
                                addr,
                                slot,
                                writable: false,
                                held: crate::HeldArg::default(),
                            });
                            continue;
                        }
                        if matches!(addr, Addr::Frame(_)) {
                            transferred = true;
                        }
                    }
                }
                if let ExprKind::Call(ic) = &a.expr.kind {
                    refuse_unknown_result(p, ic, a.expr.span)?;
                }
                if let Some(inner) = hidden_call(p, &a.expr) {
                    // A function result through a hidden address, passed
                    // on by address: the inner call made among the
                    // pushes, its temporary's address the argument
                    // ([`Arg::Call`]; codegen-patterns 3, "Record results
                    // over 4 bytes").  Only value and `in` parameters take
                    // a call (`dpc-sema`).
                    if !univ && p.types.size(a.expr.ty) != p.types.size(prm_ty) {
                        return Err(unsupported(
                            a.expr.span,
                            "passing a record function result to a parameter of another size is",
                        ));
                    }
                    args.push(Arg::Call {
                        call: Box::new(call(p, inner, a.expr.span)?),
                        slot,
                        value: None,
                    });
                    continue;
                }
                if !a.expr.is_designator() || bits {
                    // The address of a symbol (another unit's object, a
                    // routine), `addr(x)` or `integer32(addr(x))`, for a
                    // parameter of 4 bytes or more: a link-time constant,
                    // passed as a constant is, a 4-byte cell holding the
                    // address (codegen-patterns 1.5, "Address of a symbol
                    // by address").  The cell keeps the address's own 4
                    // bytes whatever the parameter's size, as constants'
                    // cells do (ref 5.3.3 p. 5-11 extends an expression to
                    // a `univ` parameter's size; the image does not): SAU5
                    // VME_$INT 0xE0ABBE `pea (0x80,PC)` for LOG_$ADD's
                    // 192-byte `univ` data, the cell 0xE0AC40 `00ff 7c00`
                    // (PBU_CTL), the next routine at 0xE0AC44 (bead
                    // domain-pascal-68tc); SAU2 PEB_$LOAD_WCS 0xE32216
                    // for MST_$WIRE_AREA's `univ_ptr`s, cells 0xE322E4,
                    // 0xE322E8.
                    // Only another unit's object (`extern`) or a routine: a
                    // variable of an overlay section is a symbol plus an
                    // offset too ([`var_addr`]), but the unit's own data
                    // stays a temporary (PCHIST_$CNTL 0xE5CF06 `lea
                    // (0x934,A2),A0; move.l A0,(-40,A6); pea (-40,A6)`).
                    if p.types.size(prm_ty) >= 4 && extern_address(p, &a.expr) {
                        let value = value_of(p, &a.expr)?;
                        // Another unit's routine passed to a routine
                        // parameter in a unit with extern cells: its cell
                        // itself, which holds the routine's address
                        // (Reported by ../source: SR10.2 /com/ios_test's
                        // itestm, `do_sw_dup_repl(ios_$dup)`, `pea
                        // (-12,A5)`; [`extern_cell`]).
                        if let (ExprKind::RoutineAddr(r), Some((name, 0))) =
                            (&a.expr.kind, symbol_address(&value))
                        {
                            if p.routine(*r).body.is_none() {
                                if let Addr::Indirect { base, .. } = extern_addr(p, &name) {
                                    if let Expr::Load { addr: cell, .. } = *base {
                                        args.push(Arg::Address {
                                            addr: cell,
                                            slot,
                                            writable: false,
                                            held: crate::HeldArg::default(),
                                        });
                                        continue;
                                    }
                                }
                            }
                        }
                        if let Some((name, offset)) = symbol_address(&value) {
                            args.push(Arg::Address {
                                addr: Addr::Const(PoolConst::address(name, offset)),
                                slot,
                                writable: false,
                                held: crate::HeldArg::default(),
                            });
                            continue;
                        }
                    }
                    // An expression: stored into a frame temporary, whose
                    // address is passed (codegen-patterns 1.5, TONE_$ENABLE
                    // 0xE1ACFC); the offset is assigned once the body is
                    // lowered (`assign_temps`).
                    // A set expression of register size takes the
                    // parameter's type, as by value ([`set_value`]): a
                    // constructor's own type is sized by its members
                    // (`[k]` of a run-time `k` is a `set of 0..1023`).
                    // Reported, not the kernel: SR10.2 /com/subs 0x858A
                    // `clr.l D0; bset D3,D0; move.l D0,(-8,A6); pea
                    // (-8,A6)` for `cl_$set_options([opt])`, an `in set of
                    // 0..31`.
                    if !univ && is_set(p, prm_ty) {
                        if let Some(width) = width_of_type(&p.types, prm_ty) {
                            let ty = scalar_of_type(&p.types, prm_ty, width);
                            args.push(Arg::Temp {
                                value: set_value(p, &a.expr, ty)?,
                                offset: 0,
                                slot,
                                low: 0,
                            });
                            continue;
                        }
                    }
                    // A set expression of more than a longword: formed in
                    // a frame temporary, whose address is passed (Reported
                    // by domain-c: DOMAIN C 6.9's func_call_stat,
                    // `check(102, follow + [61])`, cc.m68k 0x050970 `lea
                    // (const,PC),A1; lea (-160,A6),A2; ...; move.l
                    // (A1)+,D0; or.l (A0)+,D0; move.l D0,(A2)+; dbf; ...;
                    // pea (-160,A6)`; bead domain-pascal-mxi6).  The image
                    // forms it at the argument's place among the pushes;
                    // dpc before the first push, so only for a call
                    // statement: in an expression the operands could be
                    // read though an `and then` guards them.
                    if !univ && is_set(p, prm_ty) && statement {
                        let bytes = p.types.size(prm_ty);
                        best_effort(
                            a.expr.span,
                            "a set expression of more than a longword passed by address (formed \
                             in a frame temporary before the call; the DOMAIN C compiler's \
                             func_call_stat, no kernel site) is",
                        )?;
                        let temp = new_result_temp(bytes);
                        let mut formed = Vec::new();
                        large_set_into(p, a.expr.span, &temp, bytes, &a.expr, &mut formed)?;
                        FORMED_SETS.with(|f| f.borrow_mut().append(&mut formed));
                        args.push(Arg::Address {
                            addr: temp,
                            slot,
                            writable: false,
                            held: crate::HeldArg::default(),
                        });
                        continue;
                    }
                    // `chr` of a variable to a larger `univ` parameter: the
                    // address of the variable's own low byte (Reported by
                    // domain-c, its gap 123: gen_debug's even_buffer,
                    // cc.a88k 0x7B1A0 and cc.m68k 0x797C0 `pea (11,A6)`,
                    // the one such address in either image; bead
                    // domain-pascal-pre45).
                    if univ
                        && a.expr.value.is_none()
                        && p.types.size(prm_ty) > p.types.size(a.expr.ty)
                        && matches!(&a.expr.kind, ExprKind::Builtin { builtin: Builtin::Chr, .. })
                    {
                        let v = value_of(p, &a.expr)?;
                        let whole = match v {
                            Expr::Convert { value, .. } => *value,
                            v => v,
                        };
                        let low = |ty: Scalar| if big_endian() { ty.bytes() as i32 - 1 } else { 0 };
                        let byte = match whole {
                            Expr::Load { addr: Addr::Frame(o), ty } => Some(Addr::Frame(o + low(ty))),
                            Expr::Load { addr: Addr::Indirect { base, offset }, ty } => {
                                Some(Addr::Indirect { base, offset: offset + low(ty) })
                            }
                            _ => None,
                        };
                        if let Some(addr) = byte {
                            args.push(Arg::Address {
                                addr,
                                slot,
                                writable: false,
                                held: crate::HeldArg::default(),
                            });
                            continue;
                        }
                    }
                    // An integer expression to a larger `univ` parameter
                    // of no scalar size: a temporary of the expression's
                    // own size (NETLOG_$SEND_PAGE 0xE71D2E..0xE71D44
                    // `move.l D1,(-0x20,A6); pea (-0x20,A6)`, `lshft(...)`
                    // for NET_IO_$SEND's 16-byte `univ` data_pages).  A
                    // pointer expression (`addr(x)`) the same way
                    // (Reported by ../source: SR10.2 /lib/kslib mbx_util
                    // mwt 0x851E..0x8526 `lea (40,An),A1; move.l
                    // A1,(-n,A6); pea (-n,A6)` for ec2_$wait_slow_io's
                    // 8-byte `univ` list; mbx_misc start_helper 0xD5F2,
                    // pgm_$invoke_uid's 512-byte argv).
                    let own = (univ
                        && (p.types.is_integer(a.expr.ty) || p.types.is_pointer(a.expr.ty))
                        && width_of_type(&p.types, prm_ty).is_none()
                        && p.types.size(prm_ty) > p.types.size(a.expr.ty))
                    .then(|| width_of_type(&p.types, a.expr.ty))
                    .flatten()
                    // A boolean expression to a larger `univ` parameter:
                    // a temporary of its own byte too, `move.b D0,(d,A6);
                    // pea (d,A6)` (Reported by ../source: /lib/streams
                    // tty_interlude tty_$set_input_flag rows 1050/1054,
                    // `not val` to the 2-byte `univ sio_$value_t`; bead
                    // domain-pascal-0hso).
                    .or_else(|| {
                        (univ
                            && p.types.is_boolean(a.expr.ty)
                            && a.expr.value.is_none()
                            && p.types.size(prm_ty) > p.types.size(a.expr.ty))
                        .then(|| width_of_type(&p.types, a.expr.ty))
                        .flatten()
                    });
                    let width = own
                        .or_else(|| width_of_type(&p.types, prm_ty))
                        .ok_or_else(|| {
                            unsupported(
                                a.expr.span,
                                format!(
                                    "a {}-byte expression passed by address is",
                                    p.types.size(prm_ty)
                                ),
                            )
                        })?;
                    let mut value = value_of(p, &a.expr)?;
                    // A wider integer expression to an integer parameter
                    // is narrowed as an assignment narrows it (owner's
                    // ruling on question 41: integer16 is a subrange of
                    // integer32, the low bytes kept) when it can be
                    // computed at the parameter's width ([`narrow`]):
                    // then it is the expression of that width the
                    // temporary already takes (an `lshft` of a word, a
                    // longword sum of words, bead domain-pascal-4rfc).
                    if value.ty().width.bytes() > width.bytes()
                        && p.types.is_integer(a.expr.ty)
                        && p.types.is_integer(prm_ty)
                        && !value.ty().pointer
                    {
                        let narrow_ty = Scalar::integer(width, sign_of(&p.types, prm_ty));
                        if let Some(n) = narrow(&value, narrow_ty) {
                            value = n;
                        }
                    }
                    // The temporary has the parameter's size.  An
                    // expression of another size (to a `univ` parameter:
                    // extended to its size, ref 5.3.3 p. 5-11; to a
                    // larger value or `in` one: assignment compatible,
                    // ref 5.3.2 p. 5-7) needs a conversion whose code is
                    // not catalogued (bead domain-pascal-4be).
                    if value.ty().width != width {
                        let what = format!(
                            "passing a {}-byte expression by address to a {}-byte parameter is",
                            value.ty().bytes(),
                            width.bytes()
                        );
                        // A set keeps its own size, the temporary's address
                        // passed (/lib/tfp set_label_mode 0x956C..0x95A8:
                        // a packed field's 2-byte set in (-14,A6), `pea
                        // (-14,A6)` for vfmt_$ws2's 4-byte `univ` a2; bead
                        // domain-pascal-jpbco).
                        if matches!(p.types.kind(a.expr.ty), TypeKind::Set { .. })
                            && value.ty().bytes() < width.bytes()
                            && !value.ty().pointer
                        {
                            args.push(Arg::Temp { value, offset: 0, slot, low: 0 });
                            continue;
                        }
                        // Best effort for integers (bead domain-pascal-5kgg):
                        // converted as in an assignment, widened by the
                        // value's sign or narrowed to its low bytes.  To a
                        // `univ` parameter too: ref 5.3.3 p. 5-11, "When you
                        // pass an expression argument (as opposed to a
                        // variable argument) to a univ parameter, Domain
                        // Pascal extends the expression to be the same size
                        // as the univ parameter" and reports it "converted
                        // to NEWTYPE" -- a conversion of the value, where a
                        // variable argument passes its own bytes.
                        if !(p.types.is_integer(a.expr.ty)
                            && p.types.is_integer(prm_ty)
                            && !value.ty().pointer)
                        {
                            return Err(unsupported(a.expr.span, what));
                        }
                        best_effort(a.expr.span, &what)?;
                        let t = Scalar::integer(width, sign_of(&p.types, prm_ty));
                        value = if value.ty().bytes() < width.bytes() {
                            convert(value, t)
                        } else {
                            Expr::Convert {
                                value: Box::new(value),
                                ty: t,
                                in_place: false,
                            }
                        };
                    }
                    // In a position-independent unit, a pointer value that
                    // is a cell's contents (`addr` of an extern or of an
                    // own static beyond A5+32767) passed by address: the
                    // cell itself (Reported by ../source: db run 8,
                    // log_subs `pea (-68,A5)`), no frame temporary.
                    let cell = match &value {
                        Expr::Load {
                            addr: Addr::Static(o),
                            ty,
                        } if ty.pointer => Some(*o),
                        Expr::AddrOf(Addr::Indirect { base, offset: 0 }) => match &**base {
                            Expr::Load {
                                addr: Addr::Static(o),
                                ..
                            } => Some(*o),
                            _ => None,
                        },
                        _ => None,
                    };
                    // `addr(b)` of a parameter passed by address, itself
                    // passed by address: the parameter's own slot, which
                    // holds that address (Reported by ../source:
                    // /lib/streams case_hm_$get row 757, 0x17C9E `pea
                    // (16,FP)`; bead domain-pascal-qgj9).
                    if let Expr::AddrOf(Addr::Indirect { base, offset: 0 }) = &value {
                        if let Expr::Load { addr: Addr::Frame(o), .. } = &**base {
                            if *o > 0 {
                                args.push(Arg::Address {
                                    addr: Addr::Frame(*o),
                                    slot,
                                    writable: false,
                                    held: crate::HeldArg::default(),
                                });
                                continue;
                            }
                        }
                    }
                    if let Some(o) = cell {
                        if p.pic && o < 0 {
                            args.push(Arg::Address {
                                addr: Addr::Static(o),
                                slot,
                                writable: false,
                                held: crate::HeldArg::default(),
                            });
                            continue;
                        }
                    }
                    let low = if transferred && matches!(value, Expr::Load { addr: Addr::Frame(_), .. }) {
                        TRANSFERRED
                    } else {
                        0
                    };
                    args.push(Arg::Temp {
                        value,
                        offset: 0,
                        slot,
                        low,
                    });
                    continue;
                }
                Arg::Address {
                    addr: addr_of(p, &a.expr)?,
                    slot,
                    // ref 5.3.1 p. 5-6; 5.3.2 p. 5-7 (bead domain-pascal-pe9);
                    // through a routine pointer, the mode of the pointer
                    // type's parameter (bead domain-pascal-5aw.16).
                    writable: matches!(mode, ParamMode::Var | ParamMode::Out | ParamMode::InOut),
                    held: crate::HeldArg {
                        out: mode == ParamMode::Out,
                        ..crate::HeldArg::default()
                    },
                }
            }
        });
    }
    // A result through a hidden address (codegen-patterns 3, "Record
    // results over 4 bytes"): the address of a new frame temporary is the
    // first argument, pushed last (PROC2_$UPGID_TO_UID 0xE41034 `pea
    // (-0x14,A6)'); its slot is what the routine's arguments take beyond
    // its parameters' (`dpc-sema` adds it).
    // On a target whose record results follow the platform's C convention
    // the address travels apart (aarch64: x8; [`CallAbi::hidden`]), and
    // a call through a routine pointer returns a record as a routine does.
    share_adjacent_cells(p, &mut args, &params);
    if let Some(ty) = hidden_result_ty(p, c) {
        let slot = match &c.callee {
            // On the m68k, 4: what the routine's arguments take beyond its
            // parameters' slots.
            SCallee::Routine(id) => {
                let r = p.routine(*id);
                r.arg_bytes
                    .saturating_sub(r.params.iter().map(|q| q.conv.slot_size).sum::<u32>())
            }
            SCallee::Pointer(_) => p.pointer_size,
        };
        args.insert(
            0,
            Arg::Address {
                addr: new_result_temp(p.types.size(ty)),
                slot,
                writable: true,
                held: crate::HeldArg::default(),
            },
        );
    }
    let abi = call_abi(p, c, args.len());
    Ok(Call {
        callee,
        args,
        pad,
        // Set for a nested callee by `set_static_links`.
        link: None,
        abi,
        nosave: match &c.callee {
            SCallee::Routine(id) => p.routine(*id).options.nosave,
            SCallee::Pointer(x) => matches!(p.types.kind(x.ty),
                TypeKind::RoutinePointer(sig) if sig.options.nosave),
        },
    })
}

/// Equal constants passed by address in adjacent arguments whose formals
/// have the same size share the cell of the right one, which is pushed
/// first, so that the selector pushes its address again with `move.l
/// (SP),-(SP)` (codegen-patterns 1.5, "The same cell twice in a row"),
/// though their types differ.  Reported by ../source, SR10.2 /lib/streams:
/// stream_$get_prior_rec's `seek^(h, ios_$relative, ios_$rec_seek, -1,
/// S)`, two enumerations' 0, and case_hm_$import's `stream_$open_uid(uid,
/// stream_$read, stream_$no_conc_write, [], ...)`, two enumerations and an
/// empty word set; the kernel's TERM_$SEND_KBD_STRING 0xE1AB10 for
/// KBD_$PUT's `pinteger` and `integer` 0, SAU7 TONE_$ENABLE 0x3C41EF44.
/// A boolean (one byte, in the high byte of its word) keeps its own cell
/// beside an equal-looking word: WIN7_$DINIT 0x3C41AEF6..0x3C41AEFA `pea`
/// of an integer 0's cell, then `pea` of `false`'s, both `0000`;
/// CT_SCSI_OPEN 0x3C486438 the same.  Cells used again by later routines
/// stay keyed by type ([`PoolConst::key`]).
fn share_adjacent_cells(p: &Program, args: &mut [Arg], params: &[(ParamMode, bool, TypeId)]) {
    let size = |k: usize| params.get(k).map(|q| p.types.size(q.2));
    for i in (0..args.len().saturating_sub(1)).rev() {
        let (left, right) = args.split_at_mut(i + 1);
        if let (
            Arg::Address {
                addr: Addr::Const(a),
                ..
            },
            Arg::Address {
                addr: Addr::Const(b),
                ..
            },
        ) = (&mut left[i], &right[0])
        {
            if a != b
                && a.bytes == b.bytes
                && a.symbol.is_none()
                && b.symbol.is_none()
                && a.text.is_none()
                && b.text.is_none()
                && size(i).is_some()
                && size(i) == size(i + 1)
            {
                *a = b.clone();
            }
        }
    }
}

/// The type of the result of call `c` when it goes through a hidden
/// address ([`ResultReg::Hidden`]): a routine's, or on a target whose
/// record results follow the platform's C convention a routine
/// pointer's (`dpc_sema::types::Signature::result_reg`).
fn hidden_result_ty(p: &Program, c: &SCall) -> Option<TypeId> {
    match &c.callee {
        SCallee::Routine(id) => p
            .routine(*id)
            .result
            .as_ref()
            .filter(|res| res.reg == ResultReg::Hidden)
            .map(|res| res.ty),
        SCallee::Pointer(x) => match p.types.kind(x.ty) {
            TypeKind::RoutinePointer(sig) if sig.result_reg == Some(ResultReg::Hidden) => {
                sig.result
            }
            _ => None,
        },
    }
}

/// [`Call::abi`] of call `c` of `nargs` arguments (a hidden result's
/// temporary first): on a target that passes reals in floating point
/// registers or returns records by the platform's C convention, how the
/// call passes its reals and returns its result.  A call through a
/// routine pointer is decided from the pointer type's signature, as a
/// routine's from its heading (`dpc-sema`).
fn call_abi(p: &Program, c: &SCall, nargs: usize) -> Option<CallAbi> {
    if !p.fp_args && !p.native_record_results {
        return None;
    }
    let real = |t: TypeId| match p.types.kind(p.types.canon(t)) {
        TypeKind::Real { size } if p.fp_args => Some(*size),
        _ => None,
    };
    let record = |conv: &dpc_sema::conv::ParamConv, ty: TypeId| {
        conv.record.map(|class| ArgAbi::Record {
            size: p.types.size(ty),
            class,
        })
    };
    let (params, real_result): (Vec<ArgAbi>, Option<u32>) = match &c.callee {
        SCallee::Routine(id) => {
            let r = p.routine(*id);
            (
                r.params
                    .iter()
                    .map(|prm| {
                        record(&prm.conv, prm.ty).unwrap_or(match prm.fp_reg {
                            Some(_) => ArgAbi::Fp(p.types.size(prm.ty)),
                            None => ArgAbi::Plain,
                        })
                    })
                    .collect(),
                real_result(p, r),
            )
        }
        SCallee::Pointer(x) => {
            let TypeKind::RoutinePointer(sig) = p.types.kind(x.ty) else {
                return None;
            };
            (
                sig.params
                    .iter()
                    .map(|q| {
                        let fp = match q.conv.passing {
                            Passing::ByValue => real(q.ty).map(ArgAbi::Fp),
                            Passing::ByAddress => None,
                        };
                        record(&q.conv, q.ty).or(fp).unwrap_or(ArgAbi::Plain)
                    })
                    .collect(),
                sig.result.and_then(real).filter(|&s| s <= 4 || p.double_values),
            )
        }
    };
    let hidden_ty = hidden_result_ty(p, c);
    let mut args: Vec<ArgAbi> = hidden_ty
        .map(|_| ArgAbi::Plain)
        .into_iter()
        .chain(params)
        .collect();
    args.truncate(nargs);
    let hidden = hidden_ty
        .filter(|_| p.native_record_results)
        .map(|t| Aggregate {
            size: p.types.size(t),
            floats: p.types.float_aggregate(t),
        });
    let heading = p.call_headings.then(|| match &c.callee {
        SCallee::Routine(id) => {
            let r = p.routine(*id);
            let params = r.params.iter().map(|q| (&q.conv, q.ty));
            heading(p, params, r.result.as_ref().map(|res| (res.reg, res.ty)), nargs)
        }
        SCallee::Pointer(x) => {
            let TypeKind::RoutinePointer(sig) = p.types.kind(x.ty) else {
                unreachable!("returned above")
            };
            let params = sig.params.iter().map(|q| (&q.conv, q.ty));
            heading(p, params, sig.result_reg.zip(sig.result), nargs)
        }
    });
    if heading.is_none() && hidden.is_none() && real_result.is_none() && args.iter().all(|a| *a == ArgAbi::Plain) {
        return None;
    }
    Some(CallAbi {
        args,
        real_result,
        hidden,
        heading,
    })
}

/// The [`Heading`](crate::Heading) of a routine with `params` and `result`,
/// of its first `nargs` arguments (a hidden result address one of them):
/// `options(variable)` has a call pass fewer.
fn heading<'a>(
    p: &Program,
    params: impl Iterator<Item = (&'a dpc_sema::conv::ParamConv, TypeId)>,
    result: Option<(ResultReg, TypeId)>,
    nargs: usize,
) -> crate::Heading {
    let single = |t: TypeId| matches!(p.types.kind(p.types.canon(t)), TypeKind::Real { size: 4 });
    let kind = match result {
        None | Some((ResultReg::Hidden | ResultReg::Unknown, _)) => 0,
        Some((ResultReg::Address, _)) => 2,
        Some((ResultReg::Data, t)) if single(t) => 3,
        Some(_) => 1,
    };
    let hidden = matches!(result, Some((ResultReg::Hidden, _)));
    let mut args = vec![1u8; usize::from(hidden)];
    let mut count = args.len();
    for (conv, ty) in params.take(nargs.saturating_sub(count)) {
        count += 1;
        let size = p.types.size(ty);
        let bytes = [8, (size >> 8) as u8, size as u8];
        match (conv.record, conv.passing) {
            (Some(dpc_sema::conv::RecordArg::FpRegs { count: n, size: 4 }), _) => args.extend([9, n as u8]),
            (Some(dpc_sema::conv::RecordArg::FpRegs { count: n, .. }), _) => args.extend([10, n as u8]),
            (Some(_), _) => args.extend(bytes),
            (None, Passing::ByAddress) => args.push(1),
            (None, Passing::ByValue) => match size {
                _ if single(ty) => args.push(6),
                4 => args.push(1),
                1 | 2 => {
                    let width = if size == 1 { Width::Byte } else { Width::Word };
                    let ordinal = p.types.is_ordinal(ty);
                    let signed = ordinal && scalar_of_type(&p.types, ty, width).is_signed();
                    args.push(if size == 1 { 5 } else { 3 } - u8::from(signed));
                }
                _ => args.extend(bytes),
            },
        }
    }
    crate::Heading { result: kind, args, count }
}

/// The routine pointer a call goes through, as a value (codegen-patterns
/// 1.6).  Every compiled `jsr (An)` whose register is defined in the
/// straight-line code before it reads a pointer loaded from memory or
/// copied from a register right after the pushes: 69 sites, e.g. KBD_$RCV
/// 0xE1CE5C `movea.l (A2),A0`, RING_INTERRUPT 0xE0AB1C `movea.l (A5),A0`,
/// TTY_$I_ERR 0xE1BE1A `movea.l (0x2c0,A0),A1`.  So the pointer must be a
/// variable, parameter, field or element (a load); a function result as
/// the pointer (`rf^^`, which the reference forbids, p. 4-145) or any
/// other value is refused.
fn routine_pointer(p: &Program, x: &SExpr) -> Res<Expr> {
    let v = value_of(p, x)?;
    // A function call inside the pointer's address (`tbl[f(i)]^(...)`)
    // would run after the pushes, where no compiled call is seen: every
    // load chain after the last push is moves and index arithmetic
    // (codegen-patterns 1.6).  Refused rather than guessed.
    let mut calls = Vec::new();
    expr_calls(&v, &mut calls);
    if !calls.is_empty() {
        return Err(unsupported(
            x.span,
            "a function call in the routine pointer of a call through a pointer is",
        ));
    }
    match &v {
        Expr::Load { ty, .. } if ty.width == ptr_ty().width => Ok(v),
        _ => Err(unsupported(
            x.span,
            "a call through a routine pointer that is not a variable, field or element is",
        )),
    }
}

/// `for v := lo to hi do a[v] := 0` where `v` is a local variable used
/// for nothing but the index, `lo` and `hi` are constants and the element
/// is a scalar (`0` any constant stored as 0: `false`, `nil`, the first
/// enumeration value, `[]`): [`StmtKind::Fill`] of `hi - lo + 1` elements
/// from `a[lo]`.  Another constant stays a [`StmtKind::For`] (below).
///
/// Image: module-local 0xE00EB0 (`misc/zero_page.c`), 0xE00ECC..0xE00EDA
/// `movea.l #AST_$ZERO_BUFF,A0; move.w #0xFF,D0; movea.l A0,A0; clr.l
/// (A0)+; dbf D0`: 256 longwords cleared, no register or frame slot for
/// an index.  The compiler strength-reduced indexing in loops to a
/// pointer that steps by the element size, with the index's offset
/// folded in (PKT_$DUMP_DATA 0xE12800 `lea (4,A0),A2`, then `(-4,A2)`
/// and `addq.l #4,A2` at 0xE12816/0xE12824, where the index is also used
/// in a compare and kept in D3); an index used for nothing else is not
/// kept at all.  The Pascal source of 0xE00EB0 is not known; this
/// reading of it is ours (codegen-patterns 7, `for` loops).
///
/// `None` when the loop is not of this shape (it is then a
/// [`StmtKind::For`], `Cx::for_loop`).
fn fill(
    p: &Program,
    s: &SStmt,
    var: &SExpr,
    from: &SExpr,
    dir: ForDir,
    to: &SExpr,
    body: &SStmt,
) -> Res<Option<Stmt>> {
    let ExprKind::Var {
        var: index,
        uplevel: 0,
    } = var.kind
    else {
        return Ok(None);
    };
    if !matches!(p.var(index).storage, Storage::Frame { .. }) || dir != ForDir::To {
        return Ok(None);
    }
    let (Some(lo), Some(hi)) = (
        from.value.as_ref().and_then(ConstValue::ordinal),
        to.value.as_ref().and_then(ConstValue::ordinal),
    ) else {
        return Ok(None);
    };
    let body = match &body.kind {
        SStmtKind::Compound(b) if b.stmts.len() == 1 => &b.stmts[0],
        _ => body,
    };
    let SStmtKind::Assign { target, value } = &body.kind else {
        return Ok(None);
    };
    let ExprKind::Index {
        base,
        index: ix,
        lo: array_lo,
        elem_size,
        elem_bits: None,
    } = &target.kind
    else {
        return Ok(None);
    };
    let is_index = |e: &SExpr| matches!(e.kind, ExprKind::Var { var, .. } if var == index);
    if !is_index(ix) || mentions_var(base, index) {
        return Ok(None);
    }
    let Some(c) = &value.value else {
        return Ok(None);
    };
    if volatile_access(p, target).is_some() {
        // Each element is stored as written, one statement per iteration.
        return Ok(None);
    }
    // The elements of a byte-aligned array may lie at odd addresses, as
    // for a store to one of them ([`access_of`]).
    if is_set(p, target.ty) && p.types.size(target.ty) > 4 {
        // A set of more than a longword is no scalar: the loop stores it
        // as any set assignment ([`large_set_store`]).
        return Ok(None);
    }
    check_even(p, target)?;
    let ty = scalar_of(p, target)?;
    if ty.bytes() != *elem_size {
        return Ok(None);
    }
    let stored = stored_const(c, ty, value.span)?;
    if !matches!(stored, Expr::Const { value: 0, .. }) {
        // A constant other than 0 (bead domain-pascal-1owb): a `For`, whose
        // stepped pointer is the image's form for such loops, the store
        // `move.<s> #c,(d,Ap)` and `addq.l #s,Ap`, the pointer from `base +
        // from * size` and `-lo * size` (and the field offset) in the
        // displacement (codegen-patterns 7.4): MMAP_$INIT 0xE3199E..0xE319B2
        // `moveq #55,D0; lea (4,A2),A0; move.l #0xfff,(-4,A0); addq.l
        // #4,A0; dbf` (`for i := 1 to 56 do table[i] := 16#FFF`), RIP_$SEND
        // 0xE8720A..0xE87218 `moveq #2,D0; movea.l (8,A6),A0; move.w
        // #-1,(4,A0); addq.l #2,A0; dbf`, MAC_OS_$ARP 0xE0C15A..0xE0C164
        // (the constant from a register that holds it already).  No
        // compiled loop stores a constant with `(An)+` (only clears do,
        // 0xE00ED8).
        return Ok(None);
    }
    if hi < lo {
        // The body never runs; what the original emitted is not known.
        return Err(unsupported(s.span, "a `for` loop that never runs is"));
    }
    let count = u32::try_from(hi - lo + 1)
        .ok()
        .filter(|&n| n <= 0x10000)
        .ok_or_else(|| unsupported(s.span, "a `for` loop of more than 65536 iterations is"))?;
    let first = i32::try_from((lo - array_lo) * *elem_size as i64)
        .map_err(|_| unsupported(s.span, "an array offset beyond 32 bits is"))?;
    let start = addr_of(p, base)?;
    if rev_8_89(p) && (ty.bytes() == 1 || matches!(base_displacement(start.clone()).0, Addr::Indirect { .. })) {
        // By the index: add_be_eval, cc.a88k 0x05C26C `moveq #9,D0; moveq
        // #4,D1; clr.l (30,A0,D1.l); addq.l #4,D1; dbf`; bytes 0x0925A2
        // `moveq #15,D0; moveq #1,D1; clr.b (-25,A6,D1.w); addq.w #1,D1;
        // dbf` (bead domain-pascal-bsw02).
        return Ok(None);
    }
    Ok(Some(Stmt {
        kind: StmtKind::Fill {
            start: start.offset_by(first),
            count,
            value: stored,
        },
        span: s.span,
    }))
}

/// Whether `e` reads variable `v` anywhere.
fn mentions_var(e: &SExpr, v: VarId) -> bool {
    match &e.kind {
        ExprKind::Var { var, .. } => *var == v,
        ExprKind::Const
        | ExprKind::Result { .. }
        | ExprKind::WithRecord(_)
        | ExprKind::RoutineAddr(_) => false,
        ExprKind::Field { base, .. } => mentions_var(base, v),
        ExprKind::Index { base, index, .. } => mentions_var(base, v) || mentions_var(index, v),
        ExprKind::Deref(x) | ExprKind::Unary { operand: x, .. } | ExprKind::Transfer(x) => {
            mentions_var(x, v)
        }
        ExprKind::Binary { lhs, rhs, .. } => mentions_var(lhs, v) || mentions_var(rhs, v),
        ExprKind::SetCons(items) => items
            .iter()
            .any(|(a, b)| mentions_var(a, v) || b.as_ref().is_some_and(|b| mentions_var(b, v))),
        ExprKind::Call(c) => {
            c.args.iter().any(|a| mentions_var(&a.expr, v))
                || matches!(&c.callee, SCallee::Pointer(x) if mentions_var(x, v))
        }
        ExprKind::Builtin { args, .. } => args.iter().any(|a| mentions_var(a, v)),
    }
}
