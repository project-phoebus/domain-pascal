//! Target description (CLAUDE.md section 4.5).  ABI decisions that are not
//! fixed by the language (argument slot sizes, result registers, module-data
//! base, ...) are answered here, so the front end and the IR stay
//! target-neutral.
//!
//! Semantic analysis asks these questions when it lays out argument areas
//! and decides which parameters travel by value (crate `dpc-sema`).

/// What the rest of the compiler may ask about a target.
/// The first pseudo frame offset of a real value parameter that arrives
/// in a floating point register ([`Target::fp_arg_registers`]), 8 bytes
/// apart downward by register: where it arrives, which is no place in
/// memory.  `dpc-sema` gives such a parameter a home among the routine's
/// frame objects when it lays out the body, and the backend stores the
/// register there at entry.
pub const FP_ARG_HOME_BASE: i32 = -0x3000_0000;

/// How a record argument passed by value travels under a platform's C
/// convention ([`Target::c_param_record`]; aarch64: AAPCS64 B.3, C.10-C.15
/// with Apple's packing).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordArg {
    /// Its bytes in this many consecutive integer argument registers, as
    /// many 8-byte units as it needs; when not enough remain, on the stack
    /// at 8-byte alignment, its size rounded up to 8, and no later
    /// integer argument takes a register.
    IntRegs(u32),
    /// A homogeneous floating point aggregate: `count` reals of `size`
    /// bytes, one in each of as many consecutive floating point argument
    /// registers; when not enough remain, on the stack at the reals'
    /// alignment, and no later real takes a register.
    FpRegs { count: u32, size: u32 },
    /// The address of a copy the caller makes, as an integer argument.
    Reference,
}

/// The value that stands for a nested routine passed as a routine
/// parameter ([`Target::nested_pointer`]): the address of a block in the
/// frame of the routine that passes it, holding the routine's address and
/// its static link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NestedPointer {
    /// The block is code, written at entry (m68k; codegen-patterns 1.6).
    Trampoline,
    /// The routine's address and the static link, a pointer each; the
    /// value is the block's address with its lowest bit set, which a call
    /// through a routine pointer tests (aarch64, macOS: no code can be
    /// written in the frame).
    Tagged,
    /// A copy of the routine's 16-byte descriptor, then the static link
    /// (aarch64, Domain/OS user code).
    Descriptor,
}

pub trait Target {
    /// Short name, e.g. `"m68k"`.
    fn name(&self) -> &'static str;

    /// Size of a data pointer, in bytes.  Also the size of an argument
    /// passed by address.
    fn pointer_size(&self) -> u32;

    /// Smallest stack slot an argument occupies, in bytes.  A by-value
    /// argument's slot is its size rounded up to a multiple of this.
    fn arg_slot_size(&self) -> u32;

    /// The total size of pushed arguments is padded to a multiple of this.
    fn arg_area_align(&self) -> u32;

    /// Where a by-value argument smaller than its slot sits inside the
    /// slot, as a byte offset from the slot's lowest address.
    fn small_arg_offset_in_slot(&self, size: u32) -> u32;

    /// Frame offset of the first (leftmost) argument's slot, relative to
    /// the callee's frame pointer after its prologue.  Later arguments
    /// follow at increasing offsets (arguments are pushed right to left).
    fn first_arg_offset(&self) -> i32;

    /// Largest value and `in` parameter that `val_param` / `internal`
    /// routines receive by value (ref 5.5.7, p. 5-19: "four bytes or less
    /// in size (on 680x0 workstations)").
    fn val_param_max_size(&self) -> u32;

    /// The predeclared conditional variables (ref 4.7, p. 4-46) and their
    /// values, e.g. `("_ISP__M68K", true)`.  Names are case-insensitive,
    /// like all conditional variables.  The driver hands them to the
    /// preprocessor (`dpc_syntax::preprocess::Options::predeclared`),
    /// which refuses `%enable` and `-config` of them (p. 4-48).
    fn predeclared_cond_vars(&self) -> &'static [(&'static str, bool)];

    /// The predeclared variables `-config` may set to true all the same:
    /// none, by the reference (p. 4-48).  aarch64 lets a build ask for the
    /// SR10 68k record forms of Apollo's inserts (bead domain-pascal-v1dck).
    fn settable_cond_vars(&self) -> &'static [&'static str] {
        &[]
    }

    /// How many integer and pointer arguments travel in registers
    /// (aarch64: x0-x7), the callee giving each a home slot from the first
    /// argument offset up; the others go on the stack, after the homes.
    /// `None` (the default, the m68k): every argument on the stack, one
    /// slot after another.
    fn register_args(&self) -> Option<usize> {
        None
    }

    /// With [`Target::register_args`], whether the stack arguments are laid
    /// out at their natural size and alignment, packed (Apple's arm64
    /// convention: docs/aarch64.md, "Calls"; bead domain-pascal-z796),
    /// rather than one slot each (AAPCS64 C.12-C.16).
    fn packed_stack_args(&self) -> bool {
        false
    }

    /// Whether the frame of a routine nested in an `internal` one of a
    /// module has the internal one's slot as well as its own
    /// (codegen-patterns 6, "Frame"; bead domain-pascal-gvhlo): Apollo's
    /// m68k layout, which nothing reads.
    fn internal_parent_slot(&self) -> bool {
        false
    }

    /// The size of the slot of an argument that is an address: a pointer's
    /// size in whole slots (aarch64_be-apollo-domainos: a 4-byte pointer in
    /// an 8-byte slot).
    fn address_slot_size(&self) -> u32 {
        self.pointer_size().div_ceil(self.arg_slot_size()) * self.arg_slot_size()
    }

    /// How many floating point argument registers a real value
    /// parameter may take, counted apart from the other arguments (Apple's
    /// arm64 convention: v0-v7; bead domain-pascal-s6tc).  0 (the default,
    /// the m68k): a real travels like any other argument.
    fn fp_arg_registers(&self) -> usize {
        0
    }

    /// Whether the unit describes the headings of the routines it defines
    /// and calls (`dpc_ir::Heading`; Domain/OS user code on aarch64).
    fn call_headings(&self) -> bool {
        false
    }

    /// Whether a change of shared memory is a call
    /// (Domain/OS user code on aarch64): a store into a packed field whose
    /// record has a volatile part is then marked volatile too, since it
    /// writes the neighbours of its unit back.
    fn shared_changes(&self) -> bool {
        false
    }

    /// How a nested routine is passed as a routine parameter (ref 5.4);
    /// `None`: refused.
    fn nested_pointer(&self) -> Option<NestedPointer> {
        None
    }

    /// Whether real arithmetic is by instructions where the m68k's default
    /// is calls of the floating point interpreter (`-cpu mathchip`).
    fn native_reals(&self) -> bool {
        false
    }

    /// With [`Target::fp_arg_registers`], whether a double goes by address
    /// all the same, as on the m68k (ref 5.5.7, p. 5-19: four bytes or
    /// less by value), and comes back through the hidden result address.
    fn doubles_by_address(&self) -> bool {
        false
    }

    /// Whether record and array function results follow the platform's C
    /// convention (Apple's arm64 one: AAPCS64 with Apple's changes) rather
    /// than Apollo's m68k rules (owner, 2026-11-27).  When true:
    ///
    /// - every record or array result goes through the front end's hidden
    ///   result address (`dpc_sema::conv::ResultReg::Hidden`), except a
    ///   4-byte one that is no homogeneous floating point aggregate (in
    ///   the data register, as on the m68k);
    /// - that address takes no argument slot of its own: it travels in a
    ///   register apart (aarch64: x8, the indirect result register), and
    ///   the backend returns a small result in registers instead (aarch64:
    ///   16 bytes or less in x0/x1, an HFA of up to four members in
    ///   v0-v3), the callee then keeping the result in its own frame.
    ///
    /// `dpc-sema` lays out the parameters of such a routine after a home
    /// for the address at the first argument offset.  Default: false (the
    /// m68k: the address is the first argument, pushed last).
    fn native_record_results(&self) -> bool {
        false
    }

    /// How a record passed by value under `c_param` (ref 5.5.12, p. 5-21:
    /// "pass all record data types by value", for "Any Pascal procedure
    /// that calls or is called by a C program") travels under the
    /// platform's C convention, given its size and, when it is made only
    /// of reals of one precision, their number and size
    /// (`dpc_sema::TypeTable::float_aggregate`).  `None` (the default, the
    /// m68k): the front end's own by-value rule.
    fn c_param_record(&self, _size: u32, _floats: Option<(u32, u32)>) -> Option<RecordArg> {
        None
    }

    /// Whether a `for` loop compares its integer bounds at their own
    /// values, whatever the index's type (ISO 7185 6.8.3.9): the owner's
    /// answer for every target but the m68k, whose backend reproduces the
    /// original compiler, a bound cut to the index's word
    /// (reference-clarifications 47; codegen-patterns 7.4; bead
    /// domain-pascal-741l).
    fn exact_for_bounds(&self) -> bool {
        true
    }

    /// Whether a word or longword may be referenced at an odd address.
    /// The MC68010 traps on one, so a reference to a byte-aligned object
    /// (`aligned(0)`, ref 3.15.6.3) of more than one byte at an address
    /// not known to be even is refused (`dpc-ir` `check_even`); the
    /// MC68020 allows it, and the SAU9 kernel has such references
    /// (codegen-patterns 14, "Odd addresses"; bead domain-pascal-gkrx).
    fn unaligned_access(&self) -> bool {
        false
    }

    /// Whether the code for an object reached through a pointer or passed
    /// by address depends on the alignment its type declares (ref
    /// 3.15.6.6..3.15.6.8, pp. 3-74..3-76).  Not the m68k's: a word
    /// boundary is enough there.
    fn declared_alignment(&self) -> bool {
        false
    }

    /// Whether the target stores multi-byte integers most significant byte
    /// first.  The m68k is big-endian; aarch64 is little-endian (owner,
    /// 2026-11-12; docs/aarch64.md).  The language fixes some byte images
    /// whatever the target (a set larger than 4 bytes, ref 3.9.3 Figure
    /// 3-6; packed record fields, ref 3.10.7; strings); integers, pointers
    /// and register-sized sets follow this.  Default: big-endian.
    fn big_endian(&self) -> bool {
        true
    }

    /// Whether a main program reaches other units' variables through
    /// address cells below its data base, as Apollo's compiler does
    /// (codegen-patterns 4, "Main programs"; `dpc-ir` `extern_cell`),
    /// rather than by their symbols.  Default: true (m68k).
    fn program_extern_cells(&self) -> bool {
        true
    }

    /// The file name of the target's prebuilt run-time library, the
    /// object compiled code is linked with (like gcc's `libgcc.a`), or
    /// None when the target has none.  The driver looks for it in the
    /// runtime directory under [`Target::name`] (`dpc --print-runtime`;
    /// runtime/README.md).  Default: none.
    fn runtime_library(&self) -> Option<&'static str> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::Target;

    struct Dummy;

    impl Target for Dummy {
        fn name(&self) -> &'static str {
            "dummy"
        }
        fn pointer_size(&self) -> u32 {
            8
        }
        fn arg_slot_size(&self) -> u32 {
            8
        }
        fn arg_area_align(&self) -> u32 {
            16
        }
        fn small_arg_offset_in_slot(&self, _size: u32) -> u32 {
            0
        }
        fn first_arg_offset(&self) -> i32 {
            16
        }
        fn val_param_max_size(&self) -> u32 {
            8
        }
        fn predeclared_cond_vars(&self) -> &'static [(&'static str, bool)] {
            &[("_dummy", true)]
        }
    }

    #[test]
    fn trait_is_object_safe() {
        let t: &dyn Target = &Dummy;
        assert_eq!(t.name(), "dummy");
        assert_eq!(t.pointer_size(), 8);
        assert_eq!(t.first_arg_offset(), 16);
        assert_eq!(t.predeclared_cond_vars(), [("_dummy", true)]);
        assert_eq!(t.runtime_library(), None);
        assert!(t.big_endian());
    }
}
