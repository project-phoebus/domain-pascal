//! Semantic analysis: symbol tables, types, data layout and
//! parameter-passing conventions (CLAUDE.md section 4.2).  This phase owns
//! every ABI-relevant decision that comes from the *language*; the backend
//! only executes them.  Numbers that come from the ABI rather than the
//! language are asked of [`dpc_target::Target`] (CLAUDE.md 4.5).
//!
//! - [`types`]: types and their layout (ref chapter 3);
//! - [`conv`]: parameter and result conventions (ref 5.2 Table 5-1, 5.5);
//! - [`program`]: the annotated program handed to IR lowering;
//! - `check`: the checker that builds it.

mod check;
pub mod consts;
pub mod conv;
pub mod program;
pub mod types;

#[cfg(test)]
mod tests;

use dpc_syntax::ast::CompilationUnit;
use dpc_syntax::Diagnostic;
use dpc_target::Target;

pub use program::*;

/// Check a parsed compilation unit for `target`.  On success the program
/// carries any warnings; on failure every error is returned, with its
/// source position.
pub fn analyze(unit: &CompilationUnit, target: &dyn Target) -> Result<Program, Vec<Diagnostic>> {
    analyze_with(unit, target, &Options::default())
}

/// Compiler options that semantic analysis follows.
#[derive(Debug, Default, Clone)]
pub struct Options {
    /// `-natural` (ref 6.4.22, pp. 6-25..6-26): the unit starts in natural
    /// alignment, "the same effect as the %natural_alignment compiler
    /// directive" (p. 6-26) at its start.  Default off (`-nnatural`).
    pub natural: bool,
    /// `--size-class-layout` (a per-unit build setting): the unit's
    /// statics and its routines' frame locals are laid out by size class,
    /// each class in reverse declaration order, as the SR10.2 /com
    /// compiler did (Reported by ../source from /com/siotf and /com/siorf,
    /// whose sources Apollo shipped; codegen-patterns 2 "Frame layout"
    /// and 11 "Module data").  Default off: declaration order, as the
    /// kernel's units are laid out.
    pub size_class_layout: bool,
    /// `--size-class-frames` (a per-unit build setting): the frames alone
    /// by size class, as the kernel's compiler laid them out: 8 bytes or
    /// more, 4 to 7, 2 and 3, then 1, whatever the type; in each class the
    /// locals in reverse declaration order, then the value parameters'
    /// copies, last parameter first (bead domain-pascal-g1jug;
    /// codegen-patterns 2 "Frame layout").  Default off: declaration
    /// order, which ../source's declarations were fitted to.
    pub size_class_frames: bool,
    /// `--data-temps=BYTES` (a per-unit build setting, with
    /// `size_class_layout` only): bytes set aside in the unit's data
    /// section between the size classes and the large statics, a stand-in
    /// for the compiler temporaries an SR10.2 /com program keeps there
    /// (stepped element pointers of the action part, which `dpc` does not
    /// make: bead domain-pascal-46wh), so that the large statics land
    /// where the image has them (Reported by ../source: /com/pst's 0x5C
    /// bytes at +0x35BC, /com/ctnode's 0x10 at +0x33C8).  Default 0.
    pub data_temps: u32,
    /// `--compiler-date=YYYY-MM-DD` as YYYYMMDD (`Program::compiler_date`):
    /// with `size_class_layout`, which build's rule decides that a static
    /// is large (`check.rs`, `LargeRule`).  `None`: the latest.
    pub compiler_date: Option<u32>,
    /// `--compiler-revision=REV` (`Program::compiler_revision`): with
    /// `size_class_layout`, the rule of a revision whose threshold differs
    /// from its date's (`check.rs`, `LargeRule`).
    pub compiler_revision: Option<String>,
}

/// [`analyze`] with compiler options.
pub fn analyze_with(
    unit: &CompilationUnit,
    target: &dyn Target,
    opts: &Options,
) -> Result<Program, Vec<Diagnostic>> {
    let mut c = check::Checker::new(target);
    c.set_natural(opts.natural);
    c.set_size_class_layout(opts.size_class_layout);
    c.set_size_class_frames(opts.size_class_frames);
    c.set_data_temps(opts.data_temps);
    c.set_compiler_date(opts.compiler_date);
    c.set_compiler_revision(opts.compiler_revision.clone());
    c.unit(unit)
}
