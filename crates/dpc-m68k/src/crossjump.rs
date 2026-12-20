//! Changes on a routine's final code, beside the peephole pass
//! ([`crate::peephole`]): the position-independent units' A5 in A0, the
//! copies of call results, and what that pass shares with them.

use std::collections::{HashMap, HashSet};

use crate::insn::{Ea, Insn};

/// Position-independent (`--pic`): the unit's A5 passed in A0 to a routine
/// of the unit that sets its A5 from A0, `movea.l A5,A0` right before the
/// `bsr`, after every argument (Reported by ../source: SR10.2
/// /com/send_alarm's remote_$netstat 0x890C `...; move.l (8,A6),-(SP);
/// movea.l A5,A0; bsr remote_$inet_netstat`).  On the final code, so that
/// the scheduler does not move it among the pushes.
///
/// Also before the `bsr` of any exported routine of the unit compiled
/// after the caller (`later`), whether or not it sets its A5 (Reported by
/// ../source: SR10.2 /lib/swtlib portlib, forward calls `movea.l A5,A0;
/// bsr` of routines that never touch A5, e.g. swt_$putint's, and no
/// backward call passing it: swtu_$makpat 0xB060, 11 calls, the 3 forward
/// ones passing A5; bead domain-pascal-2m4r).  Not of an `internal` one:
/// /lib/dialoglib appgpr$am$locator_stop_event 0xA162 is a bare `bsr.w`
/// to the later appgpr$$update_task_pos (0xA816).
pub fn pass_a5_in_a0(out: &mut Vec<Insn>, later: &HashSet<String>) {
    use crate::insn::{Ea, Reg, Size};
    // A `bsr` right after the entry's `movea.l A0,A5`, A0 still holding A5:
    // no `movea` (Reported by ../source, evidence/com/pic-survey: db
    // 0x12294, 6 such calls).
    let mut a0_is_a5 = false;
    let mut k = 0;
    while k < out.len() {
        let entry_copy = matches!(
            &out[k],
            Insn::Movea {
                src: Ea::Reg(Reg::A(0)),
                dst: 5,
                ..
            }
        );
        if let Insn::Bsr { target, .. } = &out[k] {
            if (crate::isel::A5_ENTRIES.with(|e| e.borrow().contains(target)) || later.contains(target))
                && !a0_is_a5
            {
                out.insert(
                    k,
                    Insn::Movea {
                        size: Size::L,
                        src: Ea::Reg(Reg::A(5)),
                        dst: 0,
                    },
                );
                k += 1;
            }
        }
        // Only right after the entry's copy: a wrapper that pushes its
        // arguments first still copies A5 into A0 (send_alarm's
        // remote_$netstat 0x890C, remote_$root_dir_name).
        a0_is_a5 = entry_copy;
        k += 1;
    }
}

/// In a program, a function's result assigned to a local and tested in the
/// next statement is tested in D0, the copy dropped when the local is
/// dead after the test: `jsr f; cmpi.l #k,D0; bne` for `v := f(..); if v
/// = k then`, `jsr f; tst.w D0; bne` where the copy's flags were the
/// test's (Reported by ../source, evidence/com/callcmp-87-survey.txt: 60
/// two-statement sites in 55 binaries, cmp/tst of D0 and a branch; /com/prf
/// 0x9964 `cmpi.l #10,D0; bne` with no store of the dead variable, cmf
/// 0x93A8 `tst.w D0; bne`; /com/ld isa_dir's dead store dropped).  Not
/// done when the local lives on (no site checked here).
pub fn fold_result_copies(out: &mut Vec<Insn>, f: &dpc_ir::Function) {
    use crate::insn::{Ea, Reg};
    let exit: Vec<Reg> = match f.result.as_ref().map(|r| r.class) {
        Some(dpc_ir::ResultClass::Data) => vec![Reg::D(0)],
        Some(dpc_ir::ResultClass::Address) => vec![Reg::A(0)],
        _ => Vec::new(),
    };
    let live = crate::regs::liveness(out, &exit, &[]);
    let is_call = |i: &Insn| matches!(i, Insn::Jsr(_) | Insn::Bsr { .. });
    let mut drop = Vec::new();
    for k in 1..out.len().saturating_sub(1) {
        let Insn::Move {
            size,
            src: Ea::Reg(Reg::D(0)),
            dst: Ea::Reg(v @ Reg::D(n)),
        } = out[k].clone()
        else {
            continue;
        };
        if n == 0 {
            continue;
        }
        // Right after the call, or after its pop.
        let after_call = is_call(&out[k - 1])
            || (k >= 2 && is_call(&out[k - 2]) && crate::regs::access(&out[k - 1]).defs.iter().all(|r| *r == Reg::A(7)));
        if !after_call {
            continue;
        }
        let key = crate::regs::RegKey(v);
        match &out[k + 1] {
            // The copy's flags tested: a `tst` of D0.
            Insn::Branch { cond, .. } if *cond != crate::insn::Cond::T && !live[k].contains(&key) => {
                out[k] = Insn::Tst {
                    size,
                    dst: Ea::Reg(Reg::D(0)),
                };
            }
            // A compare with a constant or test of the copy: of D0.  A
            // compare with a variable keeps the copy (/com/ulkob
            // unlock_uid `move.w D0,D1; move.w (-104,A6),D0; cmp.w D1,D2`).
            next @ (Insn::Cmpi { .. } | Insn::Tst { .. })
                if crate::regs::access(next).uses.contains(&v)
                    && !live[k + 1].contains(&key)
                    && matches!(out.get(k + 2), Some(Insn::Branch { .. })) =>
            {
                crate::regs::rename(&mut out[k + 1], &|r| if r == v { Reg::D(0) } else { r });
                drop.push(k);
            }
            _ => {}
        }
    }
    for k in drop.into_iter().rev() {
        out.remove(k);
    }
}

/// Whether `i` may be part of a shared tail.
pub(crate) fn straight(i: &Insn) -> bool {
    !matches!(
        i,
        Insn::Label(_)
            | Insn::Branch { .. }
            | Insn::Dbf { .. }
            | Insn::DbfFwd { .. }
            | Insn::Jmp(_)
            | Insn::Rts
            | Insn::Unlk
            | Insn::Link { .. }
            | Insn::Align4
            | Insn::PoolLabel(_)
            | Insn::SymLabel(_)
            | Insn::Words(_)
            | Insn::NosaveWrites
            | Insn::TableEntry { .. }
            | Insn::TableJump { .. }
            | Insn::TableIndex { .. }
    )
}

/// Whether `i` reads or writes memory at an absolute address (another
/// unit's variable, a device register, a static reached without A5).
///
/// Such an instruction ends a shared tail (Verified at the SAU2 sites;
/// codegen-patterns 7.1, "Identical ends of the two parts"): every
/// identical tail the SAU2 image's compiled code keeps apart ends in one
/// (TERM_$GET_REAL_LINE 0xE1A9F0/0xE1AA00 `move.w DTTY_$CTRL,D0`;
/// TERM_$CONTROL 0xE66A98, 0xE66AB8, 0xE66AD8 `move.w PROC1_$AS_ID,D0`,
/// the arms merged only after it at 0xE66ADE `lsl.w #3,D0`; FILE_$PRIV_
/// LOCK 0xE5F6E4/0xE5F6FA `move.l NODE_$ME,(-36,A6)`; RIP_$SERVER
/// 0xE68DFC/0xE68E14 `addq.w #1,RIP_$STATS+10`; the fifth, GET_BUILD_
/// TIME 0xE381A8/0xE381D2, is read by ../source as calls of two names
/// the map gives one address), and
/// NET_IO_$CREATE_PORT 0xE5A5B0/0xE5A688 keeps its two `move.w
/// PROC1_$AS_ID,(0,A5,Dn.l)` and shares what follows from 0xE5A690; SAU6
/// PEB_$INIT's nested routine 0x7803AB80/0x7803ABB0 keeps both `jsr
/// VFMT_$WRITE2; clr.l FP_$SAVEP; move.l #FIM_$UII,(0x2c)`.  Not so at
/// one site (Uncertain): RIP_$SERVER 0xE68AE0 `bne.s 0xE68B16` into the
/// second `if`'s whole `then` part, which starts with `addq.w
/// #1,RIP_$STATS+8`.  An address as a value (`pea`, `lea`, `movea.l
/// #sym`, TERM_$CONTROL 0xE66AE0) or a call target is no access.
pub(crate) fn absolute_access(i: &Insn) -> bool {
    !matches!(
        i,
        Insn::Jsr(_) | Insn::Jmp(_) | Insn::Pea(_) | Insn::Lea { .. }
    ) && i
        .eas()
        .iter()
        .any(|e| matches!(e, Ea::AbsL(..) | Ea::AbsW(_)))
}

/// A label number no instruction of `out` uses.
pub(crate) fn fresh_label(out: &[Insn]) -> u32 {
    out.iter()
        .filter_map(|i| match i {
            Insn::Label(l)
            | Insn::Branch { label: l, .. }
            | Insn::Dbf { label: l, .. }
            | Insn::DbfFwd { label: l, .. }
            | Insn::TableEntry { target: l, .. } => Some(*l),
            _ => None,
        })
        .max()
        .map_or(0, |m| m + 1)
}

/// Set every branch's and table entry's `back` flag from the positions.
pub(crate) fn fix_directions(out: &mut [Insn]) {
    let at: HashMap<u32, usize> = out
        .iter()
        .enumerate()
        .filter_map(|(k, i)| match i {
            Insn::Label(l) => Some((*l, k)),
            _ => None,
        })
        .collect();
    for k in 0..out.len() {
        match &mut out[k] {
            Insn::Branch { label, back, .. }
            | Insn::TableEntry {
                target: label,
                back,
                ..
            } => {
                if let Some(&p) = at.get(label) {
                    *back = p < k;
                }
            }
            _ => {}
        }
    }
}
