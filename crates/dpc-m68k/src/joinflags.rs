//! Tests whose outcome the flags already tell, dropped at a join.
//!
//! A `tst` of an object right after a label (or a conditional branch) is
//! dropped when on every way to it the last instruction that set the flags
//! moved or tested that object: the branch after it reads those flags
//! (Reported by ../source: SR10.2 /lib/gprlib remove_from_active_list row
//! 585 0x70444, `if e^.next <> nil` after an `if` whose two arms each end
//! in `move.l (8,A0),<ea>`, the join a bare `beq.s`; edge_goes_before rows
//! 1583 and 1595 0x712C2 `tst.l D0; bne.s`, `ble.s` at its target;
//! make_triangles row 936 0x7089A `tst.l D0; bmi.s; ble.s`; gap 91, bead
//! domain-pascal-0wi3).
//!
//! Verified in the SAU2 image (a scan for labels every way into which
//! moves or tests one object; scripts not kept): 43 such joins branch
//! without a test, 24 of them of memory (PARITY_$CHK 0xE0AF5A `bpl.s`,
//! MSG_$$SEND 0xE0DB06, VTOC_$ALLOCATE 0xE38A94) and 19 of a register
//! (AREA_$TOUCH 0xE0960A `ble.s`, FLP_DO_IO 0xE3DFA4, three ways in); 4
//! test, two of them loops on a device register (SMD_$DISPLAY_LOGO
//! 0xE7074E, 0xE707BA), and WIN_$INT 0xE19C7E and
//! rem_file_$send_request 0xE61356.
//!
//! A loop's own test at its bottom (its branch goes back to the body) is
//! dropped for a register (PROC2_$SET_SIG_MASK 0xE3F940, 0xE3F9C4, DMA_
//! 0xE2099A) and kept for memory (DISK_$SORT 0xE3C458, 0xE3C4B2,
//! FILE_$PRIV_LOCK 0xE5F2F8; /lib/swtlib aclm_$copy_uid 0x16BAA).
//!
//! The selector does the straight-line cases and an `if`'s label itself;
//! this pass runs on the routine's final code.

use crate::insn::{AluOp, Cond, Ea, Insn, Reg, Size};

/// Drop the known tests of `out`.  `memory`: of objects in memory too
/// (the routine refers to no volatile object, ref 3.15.1).  Labels may
/// stand between the test and its branch: an arm's `bra` after a store
/// already goes past the test (`isel.rs`, `thread_past_tests`).
pub fn drop_known_tests(out: &mut Vec<Insn>, memory: bool) {
    let mut k = 0;
    while k < out.len() {
        let known = match &out[k] {
            Insn::Tst { size, dst } if memory || matches!(dst, Ea::Reg(_)) => {
                k > 0
                    && matches!(out[k - 1], Insn::Label(_) | Insn::Branch { .. })
                    && matches!(out[k + 1..].iter().find(|i| !matches!(i, Insn::Label(_))), Some(Insn::Branch { cond, label, .. })
                        if *cond != Cond::T
                            && (matches!(dst, Ea::Reg(_)) || !out[..k].iter().any(|i| matches!(i, Insn::Label(l) if l == label))))
                    && flags_before(out, k, dst, *size, &mut Vec::new())
            }
            _ => false,
        };
        if known {
            out.remove(k);
        } else {
            k += 1;
        }
    }
}

/// Whether the flags are those of a test of `ea` (`size`) on every way to
/// the instruction at `k`.
fn flags_before(out: &[Insn], k: usize, ea: &Ea, size: Size, seen: &mut Vec<u32>) -> bool {
    let Some(p) = k.checked_sub(1) else {
        return false;
    };
    match &out[p] {
        Insn::Label(l) => {
            // A label being looked at: another way decides.
            if seen.contains(l) {
                return true;
            }
            seen.push(*l);
            let mut ways = 0;
            for (j, i) in out.iter().enumerate() {
                match i {
                    Insn::Branch { label, .. } if label == l => {
                        ways += 1;
                        if !flags_before(out, j, ea, size, seen) {
                            return false;
                        }
                    }
                    Insn::Dbf { label, .. } | Insn::DbfFwd { label, .. } if label == l => {
                        return false;
                    }
                    Insn::TableEntry { table, target, .. } if table == l || target == l => {
                        return false;
                    }
                    _ => {}
                }
            }
            let falls = p > 0
                && !matches!(
                    out[p - 1],
                    Insn::Branch { cond: Cond::T, .. }
                        | Insn::Jmp(_)
                        | Insn::Rts
                        | Insn::TableJump { .. }
                );
            if falls {
                flags_before(out, p, ea, size, seen)
            } else {
                ways > 0
            }
        }
        // A conditional branch leaves the flags; nothing falls through a
        // `bra`.
        Insn::Branch { cond, .. } => *cond != Cond::T && flags_before(out, p, ea, size, seen),
        Insn::Align4 => flags_before(out, p, ea, size, seen),
        i => sets(i, ea, size),
    }
}

/// Whether `i` leaves the flags a `tst.<size> ea` would: a test or move of
/// it, or an `and`/`or` into it (V and C clear).
fn sets(i: &Insn, ea: &Ea, size: Size) -> bool {
    match i {
        Insn::Tst { size: s, dst } | Insn::Clr { size: s, dst } => {
            *s == size && dst == ea && fixed(ea)
        }
        Insn::Move { size: s, src, dst } => {
            *s == size && fixed(src) && fixed(dst) && (dst == ea || src == ea && !overwrites(dst, ea))
        }
        Insn::Alu {
            op: AluOp::And | AluOp::Or,
            size: s,
            dst,
            ..
        } => *s == size && *ea == Ea::Reg(Reg::D(*dst)),
        Insn::AluImm {
            op: AluOp::And | AluOp::Or,
            size: s,
            dst,
            ..
        } => *s == size && dst == ea,
        _ => false,
    }
}

/// Whether reading or writing `ea` leaves its registers alone.
fn fixed(ea: &Ea) -> bool {
    !matches!(ea, Ea::PostInc(_) | Ea::PreDec(_))
}

/// Whether a store to `dst` changes a register `ea` is reached through.
fn overwrites(dst: &Ea, ea: &Ea) -> bool {
    match dst {
        Ea::Reg(r) => {
            let test = Insn::Tst {
                size: Size::W,
                dst: ea.clone(),
            };
            crate::regs::access(&test).uses.contains(r)
        }
        _ => false,
    }
}
