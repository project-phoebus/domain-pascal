//! Semantic-analysis tests (CLAUDE.md 6.1).
//!
//! - `layout`: sizes and offsets from the reference's own examples and
//!   from `_Static_assert`s in `../source/domain_os`;
//! - `table5_1`: the argument-passing conventions, row by row;
//! - `checks`: name resolution, type checking, diagnostics;
//! - `tst_lock`: the PROC1_$TST_LOCK module end to end;
//! - `rule_1988`: Apollo's 1988-10 record alignment rule (`--compiler-date`).

mod attrs;
mod checks;
mod layout;
mod packed;
mod packed_arrays;
mod rule_1988;
mod size_class;
mod table5_1;
mod tst_lock;

use dpc_syntax::preprocess::{preprocess, Options};
use dpc_syntax::SourceMap;
use dpc_target::Target;

use crate::program::{Program, Routine, Var};
use crate::types::{Field, TypeId, TypeKind};

/// The m68k numbers (mirrors `dpc_m68k::M68k`, which this crate cannot
/// depend on: dpc-m68k depends on dpc-ir, which depends on us).  The
/// driver test `crates/dpc/tests/driver.rs` runs the real one.
pub(crate) struct M68kAbi;

impl Target for M68kAbi {
    fn internal_parent_slot(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "m68k"
    }
    fn pointer_size(&self) -> u32 {
        4
    }
    fn arg_slot_size(&self) -> u32 {
        2
    }
    fn arg_area_align(&self) -> u32 {
        4
    }
    fn small_arg_offset_in_slot(&self, _size: u32) -> u32 {
        0
    }
    fn first_arg_offset(&self) -> i32 {
        8
    }
    fn val_param_max_size(&self) -> u32 {
        4
    }
    fn predeclared_cond_vars(&self) -> &'static [(&'static str, bool)] {
        &[]
    }
}

/// The m68k numbers for an MC68020 target (`-cpu mathchip`): the same,
/// with words and longwords readable at odd addresses.
pub(crate) struct M68020Abi;

impl Target for M68020Abi {
    fn internal_parent_slot(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "m68k"
    }
    fn pointer_size(&self) -> u32 {
        M68kAbi.pointer_size()
    }
    fn arg_slot_size(&self) -> u32 {
        M68kAbi.arg_slot_size()
    }
    fn arg_area_align(&self) -> u32 {
        M68kAbi.arg_area_align()
    }
    fn small_arg_offset_in_slot(&self, size: u32) -> u32 {
        M68kAbi.small_arg_offset_in_slot(size)
    }
    fn first_arg_offset(&self) -> i32 {
        M68kAbi.first_arg_offset()
    }
    fn val_param_max_size(&self) -> u32 {
        M68kAbi.val_param_max_size()
    }
    fn predeclared_cond_vars(&self) -> &'static [(&'static str, bool)] {
        M68kAbi.predeclared_cond_vars()
    }
    fn unaligned_access(&self) -> bool {
        true
    }
}

/// Analyse `src`; errors are rendered `t.pas:line:col: error: msg`.
pub(crate) fn analyze_src(src: &str) -> Result<Program, Vec<String>> {
    analyze_src_on(src, &M68kAbi)
}

/// [`analyze_src`] for `target`.
pub(crate) fn analyze_src_on(src: &str, target: &dyn Target) -> Result<Program, Vec<String>> {
    analyze_src_with(src, target, &crate::Options::default())
}

/// [`analyze_src`] for `target` with compiler options `opts`.
pub(crate) fn analyze_src_with(
    src: &str,
    target: &dyn Target,
    opts: &crate::Options,
) -> Result<Program, Vec<String>> {
    let mut sm = SourceMap::new();
    let f = sm.add("t.pas", src.to_string());
    let pp = preprocess(&mut sm, f, &Options::default());
    assert!(!pp.has_errors(), "preprocessor errors");
    let unit = dpc_syntax::parser::parse(&pp.tokens).unwrap_or_else(|ds| {
        panic!(
            "parse errors: {:#?}",
            ds.iter().map(|d| d.render(&sm, "dpc")).collect::<Vec<_>>()
        )
    });
    crate::analyze_with(&unit, target, opts)
        .map_err(|ds| ds.iter().map(|d| d.render(&sm, "dpc")).collect())
}

/// Analyse `src`, which must be free of errors.
pub(crate) fn ok(src: &str) -> Program {
    analyze_src(src).unwrap_or_else(|e| panic!("unexpected errors: {e:#?}"))
}

/// Analyse `src`, which must have errors; return them.
pub(crate) fn errs(src: &str) -> Vec<String> {
    match analyze_src(src) {
        Ok(_) => panic!("expected errors"),
        Err(e) => e,
    }
}

/// Assert that `src` fails with an error containing `needle`.
pub(crate) fn assert_err(src: &str, needle: &str) {
    let e = errs(src);
    assert!(
        e.iter().any(|m| m.contains(needle)),
        "no error containing {needle:?} in {e:#?}"
    );
}

/// `module m; <body>`, analysed.
pub(crate) fn module(body: &str) -> Program {
    ok(&format!("module m;\n{body}"))
}

/// [`module`] for the MC68020 target.
pub(crate) fn module_68020(body: &str) -> Program {
    analyze_src_on(&format!("module m;\n{body}"), &M68020Abi)
        .unwrap_or_else(|e| panic!("unexpected errors: {e:#?}"))
}

pub(crate) fn ty(p: &Program, name: &str) -> TypeId {
    p.types
        .find_named(name)
        .unwrap_or_else(|| panic!("no type {name}"))
}

pub(crate) fn size(p: &Program, name: &str) -> u32 {
    p.types.size(ty(p, name))
}

pub(crate) fn field<'p>(p: &'p Program, rec: &str, f: &str) -> &'p Field {
    match p.types.kind(ty(p, rec)) {
        TypeKind::Record(r) => r.field(f).unwrap_or_else(|| panic!("no field {f}")),
        k => panic!("{rec} is not a record: {k:?}"),
    }
}

pub(crate) fn offset(p: &Program, rec: &str, f: &str) -> u32 {
    field(p, rec, f).offset
}

pub(crate) fn var<'p>(p: &'p Program, name: &str) -> &'p Var {
    p.var(p.find_var(name).unwrap_or_else(|| panic!("no var {name}")))
}

pub(crate) fn routine<'p>(p: &'p Program, name: &str) -> &'p Routine {
    p.routine(
        p.find_routine(name)
            .unwrap_or_else(|| panic!("no routine {name}")),
    )
}
