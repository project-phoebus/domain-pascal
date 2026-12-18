//! The names of an ELF object's output sections, shared by the targets that
//! write one: the m68k and aarch64_be-apollo-domainos, whose kernels'
//! linker scripts place the same names (bead domain-pascal-zsd9).

/// The Pascal default sections (ref 5.7.1, p. 5-24), as `dpc_sema` names
/// them when nothing names another.
pub const DEFAULT_CODE_SECTION: &str = ".text";
pub const DEFAULT_DATA_SECTION: &str = ".data";

/// The output section of unit `unit`'s code in Pascal code section
/// `sect`: `.text` for the default section, else
/// `.text.<UNIT>.<SECT>`, both names upper-cased like every external name
/// (codegen-patterns 11; the map's sections and segments are upper case:
/// `I E1471C PROC1_` in WIRED_PROC).
///
/// The `.text.` prefix is what `../source`'s link takes for code
/// (`tools/gen_layout_ld.py`, `section_kind`), which orders a code input
/// section by the earliest map symbol it defines, whatever its name, and
/// fails a section whose symbols straddle another's: one input section
/// per unit and code section is exactly the image's one segment per
/// module and section.  The unit name keeps two units' sections of the
/// same Pascal section apart, and the `.` between the two names keeps
/// them apart from every `.text.<symbol>` of `-ffunction-sections` and
/// of the hand-written assembly there.
pub fn code_section_name(unit: &str, sect: &str) -> String {
    if sect == DEFAULT_CODE_SECTION {
        DEFAULT_CODE_SECTION.into()
    } else {
        format!(".text.{}.{}", unit.to_uppercase(), sect.to_uppercase())
    }
}

/// The output section of unit `unit`'s static data area in Pascal data
/// section `sect`: `.bss.moddata.<UNIT>` (NOBITS) for the default
/// section, `.bss.moddata.<UNIT>.<SECT>` for another, upper-cased like
/// every external name (codegen-patterns 11); for the kernel's units
/// `<UNIT>` is the map's `D` segment name (`PROC1_`, `PROC2`) and
/// `<SECT>` its section (WIRED_DATA, OS_INIT_DATA).  A block with initial
/// values (`initialised`) is `.moddata.<UNIT>[.<SECT>]`, with contents.
///
/// Only the prefixes are `../source`'s: there a block is the input
/// section `.bss.moddata.<name>` (MODULE_DATA_DEFINE, zero-filled) or
/// `.moddata.<name>` (MODULE_DATA_DEFINE_INIT, "block with the image's
/// initial contents") where `<name>` is the C object of the site
/// (`PROC1_$DATA`, `PROC2_$UNWIRED_DATA`;
/// `../source/domain_os/arch/m68k/arch.h`), and `tools/gen_layout_ld.py`
/// orders a block by the address literal of that C site, never by the
/// map's segment name.  A section of ours would get no ordering key
/// there.  To link a unit into `../source`, the C object owns the bytes
/// and the unit refers to it (dpc-m68k's `Options::data_bases`, `dpc
/// --data-base`; `tests/link/README.md`).
pub fn data_section_name(unit: &str, sect: &str, initialised: bool) -> String {
    let prefix = if initialised {
        ".moddata"
    } else {
        ".bss.moddata"
    };
    if sect == DEFAULT_DATA_SECTION {
        format!("{prefix}.{}", unit.to_uppercase())
    } else {
        format!("{prefix}.{}.{}", unit.to_uppercase(), sect.to_uppercase())
    }
}
