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

/// An arm whose last instruction defines the data register its join tests
/// branches past that test: after a `move`, `moveq`, `and` or `or` on its
/// flags, after a widening (`ext`, `andi #255`) with a test of its own (`move.b (A0),D3; andi.l
/// #255,D3; tst.l D3; bra.s` past the join's `tst.l D3`).
///
/// Verified in the SAU2 image and 8 SR10.2 libraries and programs (a scan
/// of the forward `bra`s to a register's test or the branch after it;
/// script not kept): after a move into the register 25 of 26 go past
/// (0xE0BD42, 0xE1984C, 0xE3F934), after `moveq` 8 of 8, after `ext.l` 7
/// of 7 and after `andi.l #255` 6 of 6 with their own test (/lib/gprlib
/// 0x3CE82, 0x131DE), after a mask that is no widening without one
/// (SIO_$K_SET_PARAM 0xE682EC `andi.l #-8193,D2; bra.s`); gap 101, bead
/// domain-pascal-fqly.  After the arms' shared tails are merged: an arm
/// that shares one keeps it.
pub fn branch_past_tests(out: &mut Vec<Insn>) {
    let mut i = 1;
    while i < out.len() {
        let Insn::Branch {
            cond: Cond::T,
            label,
            back: false,
            ..
        } = out[i]
        else {
            i += 1;
            continue;
        };
        let Some((q, own)) = defines_tested(out, i, label) else {
            i += 1;
            continue;
        };
        // The target, after the test.
        let l = match &out[q + 1] {
            Insn::Label(l) => *l,
            _ => {
                let l = crate::crossjump::fresh_label(out);
                out.insert(q + 1, Insn::Label(l));
                l
            }
        };
        if let Insn::Branch { label, .. } = &mut out[i] {
            *label = l;
        }
        if own {
            let t = out[q].clone();
            out.insert(i, t);
            i += 1;
        }
        i += 1;
    }
}

/// The test at `label`, when the instruction before the `bra` at `i`
/// defines the data register it tests, and whether the arm then needs a
/// test of its own ([`branch_past_tests`]).
fn defines_tested(out: &[Insn], i: usize, label: u32) -> Option<(usize, bool)> {
    let p = (i + 1..out.len()).find(|&k| matches!(&out[k], Insn::Label(l) if *l == label))?;
    let q = (p..out.len()).find(|&k| !matches!(out[k], Insn::Label(_)))?;
    let Insn::Tst {
        size,
        dst: dst @ Ea::Reg(Reg::D(r)),
    } = &out[q]
    else {
        return None;
    };
    let branches = out[q + 1..].iter().find(|i| !matches!(i, Insn::Label(_)));
    if !matches!(branches, Some(Insn::Branch { cond, .. }) if *cond != Cond::T) {
        return None;
    }
    match &out[i - 1] {
        Insn::Move { size: s, dst: d, .. } if s == size && d == dst => Some((q, false)),
        Insn::Moveq { dst: d, .. } if d == r => Some((q, false)),
        Insn::Ext { size: s, dst: d } if s == size && d == r => Some((q, true)),
        Insn::AluImm {
            op: AluOp::And,
            size: s,
            dst: d,
            ..
        } if s == size && d == dst => Some((q, widens(&out[i - 1]))),
        Insn::Alu {
            op: AluOp::And | AluOp::Or,
            size: s,
            dst: d,
            ..
        } if s == size && d == r => Some((q, false)),
        _ => None,
    }
}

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

/// Whether `i` leaves the flags a `tst.<size> ea` would and the original
/// counts on it: a test or move of it, an `and` or `or` into it (not a
/// widening, [`branch_past_tests`]).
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
        } => *s == size && dst == ea && !widens(i),
        Insn::Moveq { dst, .. } => *ea == Ea::Reg(Reg::D(*dst)),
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

/// Whether `i` is the `andi` that widens an unsigned byte or word.
fn widens(i: &Insn) -> bool {
    matches!(i, Insn::AluImm { op: AluOp::And, imm: 0xff | 0xffff, .. })
}
