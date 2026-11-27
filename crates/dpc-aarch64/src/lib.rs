//! The aarch64 target: Mach-O assembly that runs in user mode on macOS
//! (owner, 2026-11-12; CLAUDE.md 4.5; docs/aarch64.md).
//!
//! Unlike `dpc-m68k`, this backend reproduces nothing of Apollo's: it aims
//! at correct code under Apple's arm64 calling convention, so that Pascal
//! and C call each other directly.  The owner's decisions: pointers are 8
//! bytes, data is little-endian, calls follow Apple's arm64 ABI
//! (2026-11-12; explicitly the hidden result pointer in x8 and reals
//! through routine pointers, 2026-11-27).

pub mod dwarf;
pub mod emit;

use dpc_target::{RecordArg, Target};

/// The aarch64 target description (macOS, Mach-O).
#[derive(Debug, Default, Clone, Copy)]
pub struct Aarch64;

impl Target for Aarch64 {
    fn name(&self) -> &'static str {
        "aarch64"
    }

    fn pointer_size(&self) -> u32 {
        8
    }

    /// Every argument takes one 8-byte slot, which is one of x0-x7 or a
    /// stack slot (docs/aarch64.md, "Calls").
    fn arg_slot_size(&self) -> u32 {
        8
    }

    fn arg_area_align(&self) -> u32 {
        8
    }

    /// Little-endian: a small value sits at its slot's lowest address.
    fn small_arg_offset_in_slot(&self, _size: u32) -> u32 {
        0
    }

    /// Apple's arm64 convention: x0-x7, then the stack, each argument at
    /// its natural size and alignment (a 2-byte value takes 2 bytes).
    fn packed_stack_args(&self) -> Option<usize> {
        Some(8)
    }

    /// Apple's arm64 convention: a real value argument in v0-v7, counted
    /// apart from the integer and pointer arguments' x0-x7.
    fn fp_arg_registers(&self) -> usize {
        8
    }

    /// Argument 1's slot is right above the frame record (saved x29, x30):
    /// the callee stores its register arguments there on entry
    /// (docs/aarch64.md, "Frames").
    fn first_arg_offset(&self) -> i32 {
        16
    }

    /// Ref 5.5.7, p. 5-19: "four bytes or less in size (on 680x0
    /// workstations)".  Kept at 4 on aarch64 (Uncertain: the reference
    /// gives no other target's figure), so that `dpc-sema`'s result rules
    /// (a record of up to 4 bytes in a register, a larger one through a
    /// hidden address) carry over.  A pointer (8 bytes) still goes by
    /// value under `val_param`, as on the 680x0 (`dpc-sema` `param_conv`).
    fn val_param_max_size(&self) -> u32 {
        4
    }

    /// The reference's predeclared names (ref 4.7, p. 4-46), all false:
    /// this is neither an MC680x0 nor an Apollo a88k nor COFF.
    fn predeclared_cond_vars(&self) -> &'static [(&'static str, bool)] {
        &[
            ("_ISP__M68K", false),
            ("_ISP__A88K", false),
            ("_BFMT__COFF", false),
            ("isp_$m68k", false),
            ("isp_$a88k", false),
            ("obj_$coff", false),
            ("obj_$bin", false),
        ]
    }

    /// Apple's arm64 convention for record results: the hidden address in
    /// x8, a small record in x0/x1 or (an HFA) v0-v3 (docs/aarch64.md,
    /// "Record results").
    fn native_record_results(&self) -> bool {
        true
    }

    /// AAPCS64 for a composite argument (B.3, C.10-C.15): a homogeneous
    /// floating point aggregate of up to four members in v registers, any
    /// other of 16 bytes or less in one or two x registers, a larger one
    /// by reference to a copy (docs/aarch64.md, "Records by value").
    fn c_param_record(&self, size: u32, floats: Option<(u32, u32)>) -> Option<RecordArg> {
        Some(match floats {
            Some((count, size)) if count <= 4 => RecordArg::FpRegs { count, size },
            _ if size <= 16 => RecordArg::IntRegs(size.div_ceil(8).max(1)),
            _ => RecordArg::Reference,
        })
    }

    fn unaligned_access(&self) -> bool {
        true
    }

    fn big_endian(&self) -> bool {
        false
    }

    fn program_extern_cells(&self) -> bool {
        false
    }

    fn runtime_library(&self) -> Option<&'static str> {
        Some("libdpcrt.a")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_description() {
        let t: &dyn Target = &Aarch64;
        assert_eq!(t.name(), "aarch64");
        assert_eq!(t.pointer_size(), 8);
        assert_eq!(t.first_arg_offset(), 16);
        assert!(!t.big_endian());
        assert!(!t.program_extern_cells());
        assert!(t.native_record_results());
    }

    /// AAPCS64's composites (B.3, C.10-C.15).
    #[test]
    fn c_param_records() {
        let t: &dyn Target = &Aarch64;
        assert_eq!(t.c_param_record(6, None), Some(RecordArg::IntRegs(1)));
        assert_eq!(t.c_param_record(12, None), Some(RecordArg::IntRegs(2)));
        assert_eq!(t.c_param_record(16, None), Some(RecordArg::IntRegs(2)));
        assert_eq!(t.c_param_record(20, None), Some(RecordArg::Reference));
        assert_eq!(
            t.c_param_record(32, Some((4, 8))),
            Some(RecordArg::FpRegs { count: 4, size: 8 })
        );
        assert_eq!(t.c_param_record(20, Some((5, 4))), Some(RecordArg::Reference));
    }
}
