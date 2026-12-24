//! The aarch64 targets (CLAUDE.md 4.5; docs/aarch64.md):
//!
//! - `arm64-apple-darwin`: Mach-O assembly that runs in user mode on
//!   macOS (owner, 2026-11-12);
//! - `aarch64_be-apollo-domainos`: big-endian, freestanding ELF, standard
//!   AAPCS64 with x18 left alone, ILP32 (4-byte pointers), for the native
//!   Domain/OS port (SAU 31; owner, 2026-12-17; beads domain-pascal-qz48,
//!   domain-pascal-xfqa).
//!
//! Unlike `dpc-m68k`, this backend reproduces nothing of Apollo's: it aims
//! at correct code under Apple's arm64 calling convention, so that Pascal
//! and C call each other directly.  The owner's decisions for macOS:
//! pointers are 8 bytes, data is little-endian, calls follow Apple's arm64 ABI
//! (2026-11-12; explicitly the hidden result pointer in x8 and reals
//! through routine pointers, 2026-11-27).

pub mod dwarf;
pub mod emit;

use dpc_target::{NestedPointer, RecordArg, Target};

/// Which aarch64 target: the operating system and object format.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    /// macOS user mode, Mach-O, Apple's arm64 ABI, little-endian.
    #[default]
    Darwin,
    /// Domain/OS on SAU 31: freestanding ELF, AAPCS64, big-endian.
    DomainOs,
}

/// The aarch64 target description.
#[derive(Debug, Default, Clone, Copy)]
pub struct Aarch64 {
    pub os: Os,
    /// Domain/OS user code, native programs and libraries
    /// (`--native-user`; ../source docs/sau31-native-format.md), rather
    /// than the kernel's or a PROM program's.
    pub user: bool,
    /// macOS with the m68k's data model (`--m68k-data`;
    /// docs/dcc-data-model.md): 4-byte pointers, the lower half of the
    /// address, and big-endian data.
    pub m68k_data: bool,
}

impl Aarch64 {
    /// 4-byte pointers and big-endian data.
    fn m68k_model(&self) -> bool {
        self.os == Os::DomainOs || self.m68k_data
    }
}

/// `arm64-apple-darwin`.
pub const DARWIN: Aarch64 = Aarch64 { os: Os::Darwin, user: false, m68k_data: false };

/// `arm64-apple-darwin` with `--m68k-data`.
pub const DARWIN_M68K_DATA: Aarch64 = Aarch64 { os: Os::Darwin, user: false, m68k_data: true };

/// `aarch64_be-apollo-domainos`.
pub const DOMAIN_OS: Aarch64 = Aarch64 { os: Os::DomainOs, user: false, m68k_data: false };

/// `aarch64_be-apollo-domainos` with `--native-user`.
pub const DOMAIN_OS_USER: Aarch64 = Aarch64 { os: Os::DomainOs, user: true, m68k_data: false };

impl Target for Aarch64 {
    fn name(&self) -> &'static str {
        match self.os {
            Os::Darwin => "aarch64",
            Os::DomainOs => "aarch64_be",
        }
    }

    /// Domain/OS is ILP32: an address is 4 bytes in memory, zero-extended
    /// in a register (everything is below 4 GB).
    fn pointer_size(&self) -> u32 {
        if self.m68k_model() {
            4
        } else {
            8
        }
    }

    /// Every argument takes one 8-byte slot, which is one of x0-x7 or a
    /// stack slot (docs/aarch64.md, "Calls").
    fn arg_slot_size(&self) -> u32 {
        8
    }

    fn arg_area_align(&self) -> u32 {
        8
    }

    /// Where a small value sits in its 8-byte slot: at the lowest address
    /// little-endian; at the slot's top big-endian, where AAPCS64 (C.16)
    /// puts an argument of less than 8 bytes on the stack and where a
    /// 64-bit store of its register leaves its bytes.  With the m68k's
    /// data model that is a register argument's home (`emit` stores the
    /// register's bytes turned round).
    fn small_arg_offset_in_slot(&self, size: u32) -> u32 {
        if self.m68k_model() {
            8 - size.min(8)
        } else {
            0
        }
    }

    /// By the counters of the kernel's page (`emit.rs`, `on_page`).
    fn shared_changes(&self) -> bool {
        self.user
    }

    /// No code is written at run time.  Not in the kernel, whose routine
    /// pointers are plain addresses of code.
    fn nested_pointer(&self) -> Option<NestedPointer> {
        match self.os {
            Os::Darwin => Some(NestedPointer::Tagged),
            _ if self.user => Some(NestedPointer::Descriptor),
            _ => None,
        }
    }

    /// x0-x7, then the stack.
    fn register_args(&self) -> Option<usize> {
        Some(8)
    }

    /// Apple's arm64 convention: each stack argument at its natural size
    /// and alignment (a 2-byte value takes 2 bytes).  AAPCS64 (Domain/OS):
    /// one 8-byte slot each.
    fn packed_stack_args(&self) -> bool {
        self.os == Os::Darwin
    }

    /// AAPCS64, Apple's too: a real value argument in v0-v7, counted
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

    fn settable_cond_vars(&self) -> &'static [&'static str] {
        // Apollo's /sys/ins files test `isp_$m68k` (gsr_types.ins.pas
        // `_ISP__M68K`) for "SR10 or later" and
        // give the pre-SR10 record forms without it (mutex_$lock_rec_t's
        // lock byte at 0 for 6).  Those records are shared with files, the
        // kernel and 68k programs, so a user-mode build sets it; false by
        // default, as this is no 68k (Reported by ../source; bead
        // domain-pascal-v1dck).
        &["isp_$m68k", "_ISP__M68K"]
    }

    /// The reference's predeclared names (ref 4.7, p. 4-46), all false:
    /// this is neither an MC680x0 nor an Apollo a88k nor COFF.  And dpc's
    /// own pair for the pointer size (owner, 2026-12-17), exactly one true.
    fn predeclared_cond_vars(&self) -> &'static [(&'static str, bool)] {
        macro_rules! vars {
            ($ptr32:expr) => {
                &[
                    ("_ISP__M68K", false),
                    ("_ISP__A88K", false),
                    ("_BFMT__COFF", false),
                    ("isp_$m68k", false),
                    ("isp_$a88k", false),
                    ("obj_$coff", false),
                    ("obj_$bin", false),
                    ("_PTR__32", $ptr32),
                    ("_PTR__64", !$ptr32),
                ]
            };
        }
        if self.m68k_model() {
            vars!(true)
        } else {
            vars!(false)
        }
    }

    /// Apple's arm64 convention for record results: the hidden address in
    /// x8, a small record in x0/x1 or (an HFA) v0-v3 (docs/aarch64.md,
    /// "Record results").  Not in Domain/OS user code: every hidden result
    /// address is the first argument, in x0, as it is the first on the
    /// 68k's stack, so that code of either kind calls the other
    /// (../source docs/sau31-native-format.md, 4.2).  The same with the
    /// m68k's data model, where a record of up to 4 bytes is a number in x0.
    fn native_record_results(&self) -> bool {
        !self.user && !self.m68k_data
    }

    /// Domain/OS user code: what the m68k passes by address goes by
    /// address, a double under `val_param` too, and a double result by the
    /// hidden address (../source docs/sau31-native-format.md, 4.1, 4.2).
    fn doubles_by_address(&self) -> bool {
        self.user
    }

    /// Domain/OS user code: for the descriptors and cells that let native
    /// and 68k code call each other (`emit`, "Descriptors and cells").
    fn call_headings(&self) -> bool {
        self.user
    }

    /// AAPCS64 for a composite argument (B.3, C.10-C.15): a homogeneous
    /// floating point aggregate of up to four members in v registers, any
    /// other of 16 bytes or less in one or two x registers, a larger one
    /// by reference to a copy (docs/aarch64.md, "Records by value").
    fn c_param_record(&self, size: u32, floats: Option<(u32, u32)>) -> Option<RecordArg> {
        if self.m68k_data {
            return None;
        }
        Some(match floats {
            Some((count, size)) if count <= 4 => RecordArg::FpRegs { count, size },
            _ if size <= 16 => RecordArg::IntRegs(size.div_ceil(8).max(1)),
            _ => RecordArg::Reference,
        })
    }

    /// Yes: records are laid out as for the MC68020, an `aligned(0)` field
    /// at any byte.  On Domain/OS they are shared with the PROM and lie as
    /// on SAU9 (../source's SAU 31 kernel, bead domain-pascal-0jxq); the
    /// emitter makes an access at an offset known to be odd in bytes, as
    /// the PROM runs programs with the MMU off, where an unaligned access
    /// faults (`emit`, "strict alignment").
    fn unaligned_access(&self) -> bool {
        true
    }

    /// Yes: an access that is not known to be aligned is made in pieces
    /// on Domain/OS (`emit`, "strict alignment").
    fn declared_alignment(&self) -> bool {
        true
    }

    fn big_endian(&self) -> bool {
        self.m68k_model()
    }

    fn program_extern_cells(&self) -> bool {
        false
    }

    /// Domain/OS is freestanding: no run time yet.
    fn runtime_library(&self) -> Option<&'static str> {
        match self.os {
            Os::Darwin => Some("libdpcrt.a"),
            Os::DomainOs => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_description() {
        let t: &dyn Target = &DARWIN;
        assert_eq!(t.name(), "aarch64");
        assert_eq!(t.pointer_size(), 8);
        assert_eq!(t.first_arg_offset(), 16);
        assert!(!t.big_endian());
        assert!(!t.program_extern_cells());
        assert!(t.native_record_results());
    }

    #[test]
    fn domain_os_description() {
        let t: &dyn Target = &DOMAIN_OS;
        assert_eq!(t.name(), "aarch64_be");
        assert_eq!(t.pointer_size(), 4);
        assert_eq!(t.arg_slot_size(), 8);
        assert_eq!(t.address_slot_size(), 8);
        assert!(t.big_endian());
        assert_eq!(t.register_args(), Some(8));
        assert!(!t.packed_stack_args());
        assert_eq!(t.small_arg_offset_in_slot(4), 4);
        assert_eq!(t.small_arg_offset_in_slot(2), 6);
        assert_eq!(t.small_arg_offset_in_slot(8), 0);
        assert_eq!(t.runtime_library(), None);
        assert!(t.unaligned_access());
    }

    /// `_PTR__32` and `_PTR__64` follow the pointer size.
    #[test]
    fn pointer_size_conditionals() {
        for t in [DARWIN, DOMAIN_OS] {
            let vars = t.predeclared_cond_vars();
            assert!(vars.contains(&("_PTR__32", t.pointer_size() == 4)), "{}", t.name());
            assert!(vars.contains(&("_PTR__64", t.pointer_size() == 8)), "{}", t.name());
        }
    }

    /// AAPCS64's composites (B.3, C.10-C.15).
    #[test]
    fn c_param_records() {
        let t: &dyn Target = &DARWIN;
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
