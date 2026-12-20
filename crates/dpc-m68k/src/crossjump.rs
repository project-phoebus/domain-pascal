//! Cross-jumping: the identical instruction tails of the arms that reach
//! one join are merged, every arm but one ending in a `bra` into the
//! kept copy (bead domain-pascal-k1da; codegen-patterns 7.1, "Identical
//! ends of the two parts", 1.1, "Shared pop at a join").
//!
//! Ref 6.4.24, p. 6-27 lists "cross-jumping" among the `-opt` levels'
//! optimizations without saying more.  The image: SAU2 0xE06156 `bsr.w;
//! bra.s 0xE06194` where 0xE06194 is the other part's `addq.w #4,SP` (the
//! 56 shared pops of section 1.1; the 45 pairs whose pops differ in size
//! pop apart); RIP_$SEND_UPDATES 0xE688B8 `st -(SP); bra.s 0xE688BE` into
//! the other part's `jsr RIP_$BROADCAST`; LOG_$ADD 0xE176C8 `beq.s
//! 0xE176D2`, the `then` part gone, its one store the inner `if`'s copy;
//! PARITY_$CHK_IO 0xE0B1A4 `bne.s 0xE0B1AA` to the outer `else` part's
//! `clr.w D0`; NETWORK_$REPORT_FAILURE 0xE10428 `moveq #1,D0; bra.s` to
//! the other arm's `move.l D0,(772,A5)`; SAU9 SCSI_$C90_INT 0x3C4A5B36
//! `bra.s 0x3C4A5BA0` into the last `case` arm's `move.l D4,-(SP); pea
//! (A3); pea (A2); bsr.w; lea (16,SP),SP` from six arms, and 0x3C4A57E6
//! `pea (cell,PC); bra.s 0x3C4A580C` into the last `crash_system` call's
//! `jsr; addq.w #4,SP` (../source `evidence/domain_os/scsi/`, 2026-10-29).
//!
//! The rule: the arm that falls through to the join keeps the tail and
//! every other arm's identical suffix becomes a `bra` to it (forward from
//! the arms before it).  With no arm falling through, the **last** arm
//! keeps the copy, on every processor (Verified in the SAU2 image by
//! comparing instruction sequences: of the 75 routines of ../source the
//! choice touches, 54 are closer with the last copy than with the first,
//! 11 farther; TERM_$INQUIRE 0.51 to 0.85; TTY_$I_RCV 0xE1BA00 and
//! 0xE1BA1C `bra.s 0xE1BA38`, the third `case` arm's `pea (A2); bsr.w;
//! bra.w`; XPD_$CAPTURE_FAULT 0xE5B2A8 `bra.s 0xE5B304`; SAU9
//! SCSI_$C90_INT's seven arms).  One exception: an arm that is nothing
//! but the tail goes into a copy that starts at a join inside its arm,
//! earlier or not (ACL_$COPY 0xE49520 `beq.s 0xE494F8`; [`keeps`]).
//! Uncertain: sites that keep an earlier copy for no reason found
//! (TERM_$CONTROL 0xE66C24 `moveq #2,D0; bra.s 0xE66C10` back to the first
//! arm's; FILE_$LOCAL_LOCK_VERIFY 0xE608B6, 0xE608CC `beq.s 0xE6086A`;
//! DIR_$VALIDATE_PAGES 0xE53898).  An arm that
//! is nothing but the shared tail is dropped and the branches to it
//! retargeted (LOG_$ADD's `beq.s 0xE176D2`).  An instruction that
//! accesses memory at an absolute address is never shared
//! ([`absolute_access`]; bead domain-pascal-4t5e).
//!
//! The pass runs on the final instruction list of a routine, after
//! allocation and scheduling and before the branches are sized: a tail
//! is a run of straight-line instructions (no label, branch, loop
//! instruction, jump, table or data cell) equal in every operand.

use std::collections::{HashMap, HashSet};

use crate::insn::{Cond, Ea, Insn, Reg, Size};

/// Merge the identical tails of `out`'s joins (the module doc).
///
/// `last` (a program's routines): also drop a `bra` left before its own
/// target ([`drop_bra_to_next`]).
///
/// `back` (a program's routines, and position-independent code) takes the
/// arms ending in a `bra` back to one loop head as arms of a join there,
/// the last arm keeping the copy (Reported by ../source: SR10.2
/// /lib/swtlib swt_$fcopy 0xC346 `bra.s 0xC358`, the `then` arm into the
/// `else` arm's call; bead domain-pascal-a7sv; and:
/// SR10.2 /com/edacl's body, the 26 `makcmd` arms of a `case` in a
/// `repeat ... until false` sharing `bsr.w makcmd; lea (16,SP),SP;
/// move.w (264,A5),D2; bra.w <head>` at 0xADCE, each earlier arm a `bra`
/// to it); the code falling into the head from before the loop is no
/// arm of it.
///
/// `calls` (Rev 8.89): a tail without a call is merged from two
/// instructions up, and only without a push.  DOMAIN C 6.9's images leave
/// a tail of one instruction repeated 2744 times and one of two or more 53
/// times (Reported by domain-c: fetch_uc cc.m68k 0xEA276 `move.w
/// (16,A0),D0; bra.s` four times; usewalk's six arms `movea.l D5,A0;
/// move.b #-1,(-20,A0)` one copy at 0xE739C; merged obj_$open_t 0x89974
/// into 0x89A3C, a call).  An arm that was nothing but the tail leaves its
/// `bra` (0xE732A `bne next; bra 0xE739C`; 19 such in cc.m68k, 30 in
/// cc.a88k), where the kernel inverts the condition.  Uncertain: the 53,
/// many with the last copy falling into the join (0xA0384, 0xA03B4; beads
/// domain-pascal-qlz1, domain-pascal-acbl).
pub fn merge_tails(out: &mut Vec<Insn>, last: bool, back: bool, calls: bool) {
    let (mut emptied, mut fresh) = (Vec::new(), Vec::new());
    while merge_one(out, last || back, calls, &mut emptied, &mut fresh) {}
    invert_over_bra(out, &emptied, calls);
    if last {
        drop_bra_to_next(out);
    }
    fix_directions(out);
}

/// Rev 8.89: the pop after a call takes in the 2-byte pad of the next call
/// that follows it at once, `addq.l #6,SP` for `addq.w #8,SP; subq.l #2,SP`,
/// `lea (10,SP),SP` for 12 (Reported by domain-c, bead domain-pascal-djlu;
/// `tools/popad.py`): 1083 pops in cc.m68k and 4729 in cc.a88k, e.g.
/// lst_$prtlit 0x24F97C, against 2 and 1 left apart (0x4BACC, 0xBDEC4;
/// 0x4BD4C).  Not where the pad is a branch's target or anything comes
/// between.
pub fn fold_pads(out: &mut Vec<Insn>) {
    let sp = Ea::Reg(Reg::A(7));
    let mut i = 0;
    while i + 1 < out.len() {
        let pad = matches!(&out[i + 1], Insn::Subq { size: Size::L, value: 2, dst } if *dst == sp);
        let pop = match &out[i] {
            Insn::Addq { value, dst, .. } if *dst == sp => i32::from(*value),
            Insn::Lea {
                src: Ea::Disp(d, 7),
                dst: 7,
            } => i32::from(*d),
            _ => 0,
        };
        if pad && pop > 2 {
            out[i] = if pop - 2 <= 8 {
                Insn::Addq {
                    size: Size::L,
                    value: (pop - 2) as _,
                    dst: sp.clone(),
                }
            } else {
                Insn::Lea {
                    src: Ea::Disp((pop - 2) as _, 7),
                    dst: 7,
                }
            };
            out.remove(i + 1);
        }
        i += 1;
    }
}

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

/// In a program, `bra L` with only labels between it and `L`, left where a
/// merge moved the shared tail right after it: dropped (Reported by
/// ../source: SR10.2 /com/mtvol, `else begin argi := argi - 1; lv := 1 end` beside
/// an outer `else lv := 1`, the image's arm running into the shared `lv
/// := 1`, dpc's left a `bra.w` to the next instruction).
fn drop_bra_to_next(out: &mut Vec<Insn>) {
    let mut k = 0;
    while k < out.len() {
        if let Insn::Branch {
            cond: Cond::T,
            label,
            ..
        } = out[k]
        {
            let mut j = k + 1;
            let mut hit = false;
            while let Some(Insn::Label(l)) = out.get(j) {
                if *l == label {
                    hit = true;
                    break;
                }
                j += 1;
            }
            if hit {
                out.remove(k);
                continue;
            }
        }
        k += 1;
    }
}

/// `b<cc> L1; bra L2; L1:` after a merge (an arm that was nothing but the
/// shared tail, entered by falling through its condition's branch) is
/// `b<!cc> L2` (SIO_$K_SET_PARAM 0xE68258 `cmpi.w #3,(20,A2); bhi.s
/// 0xE682D4`, the three `in_range` checks sharing one status store;
/// LOG_$ADD 0xE176C8 `beq.s 0xE176D2`).  `left` (Rev 8.89): not for an arm
/// the merge emptied ([`merge_tails`]).
fn invert_over_bra(out: &mut Vec<Insn>, emptied: &[u32], left: bool) {
    let mut k = 0;
    while k + 2 < out.len() {
        // Labels no branch names may stand between the two branches: an
        // emptied arm's own label (Reported by ../source: SR10.2
        // /lib/streams pad_$create_icon 0x23EBA `cmpi.w #1023,D2; bgt.s`
        // straight to the shared part, the last test of an `or` whose
        // `then` part a later identical one took; bead domain-pascal-23bf).
        let mut j = k + 1;
        while matches!(&out[j], Insn::Label(m) if !named(out, *m)) && j + 2 < out.len() {
            j += 1;
        }
        if let (
            Insn::Branch {
                cond, label: l1, ..
            },
            Insn::Branch {
                cond: Cond::T,
                label: l2,
                ..
            },
            Insn::Label(l),
        ) = (&out[k], &out[j], &out[j + 1])
        {
            // Directly over a `bra`, whatever left it so: the SAU2 image has
            // no `b<cc> L1; bra L2; L1:` (`l1` may be a later one of the
            // labels there).
            let over = out[j + 1..]
                .iter()
                .take_while(|i| matches!(i, Insn::Label(_)))
                .any(|i| matches!(i, Insn::Label(m) if m == l1));
            if *cond != Cond::T
                && (j == k + 1 && over || l1 == l && emptied.contains(l))
                && (j == k + 1 || no_exit_before(out, j + 1, *l2))
                && !(left && emptied.contains(l1))
            {
                let (c, l2) = (cond.negate(), *l2);
                out[k] = Insn::Branch {
                    cond: c,
                    label: l2,
                    short: true,
                    back: false,
                };
                out.drain(k + 1..=j);
                continue;
            }
        }
        k += 1;
    }
}

/// Whether nothing between `from` and label `l` leaves the straight line:
/// no `bra`, `jmp` or `rts`.  The image shares a `then` part with the
/// next `if`'s identical one (AREA_$COPY, PROC1_$GET_INFO, DISK_$LV_UID), not across another statement's exit (SCSI_$ABORT_OPERATION
/// sau9 0x3C4A4F74, XPD_$PUT_REGISTERS 0xE5C410: arm inline; ../source
/// gate 23bf; bead domain-pascal-23bf).
fn no_exit_before(out: &[Insn], from: usize, l: u32) -> bool {
    let Some(p) = out.iter().position(|i| matches!(i, Insn::Label(m) if *m == l)) else {
        return false;
    };
    p > from
        && !out[from..p].iter().any(|i| {
            matches!(
                i,
                Insn::Branch { cond: Cond::T, .. } | Insn::Jmp(_) | Insn::Rts | Insn::Jsr(_) | Insn::Bsr { .. }
            )
        })
}

/// Whether any branch, loop instruction or table names label `l`.
fn named(out: &[Insn], l: u32) -> bool {
    out.iter().any(|i| match i {
        Insn::Branch { label, .. } => *label == l,
        Insn::Dbf { label, .. } | Insn::DbfFwd { label, .. } => *label == l,
        Insn::TableEntry { table, target, .. } => *table == l || *target == l,
        _ => false,
    })
}

/// Whether `i` may be part of a shared tail.
fn straight(i: &Insn) -> bool {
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

/// Whether nothing falls through `i` to the instruction after it.
fn terminator(i: &Insn) -> bool {
    matches!(
        i,
        Insn::Branch { cond: Cond::T, .. } | Insn::Jmp(_) | Insn::Rts | Insn::TableJump { .. }
    )
}

/// The length of the identical straight-line suffix before `a` and `b`.
///
/// An instruction that reads or writes memory at an absolute address is
/// never part of a shared tail ([`absolute_access`]).
///
/// A conditional branch to one place (`canon`: a label to the first of
/// its run) is shared too (Reported by ../source: /lib/gprlib intersect
/// 0x37A9C `cmp.l D6,D7; bra.s 0x37AD2` into the other arm's `bcc.s
/// 0x37AE4; add.w (-26,A6),D3; bra.s`; gap 77, bead domain-pascal-gwwc).
fn common_suffix(out: &[Insn], canon: &HashMap<u32, u32>, a: usize, b: usize) -> usize {
    let mut k = 0;
    while k < a && k < b {
        let (x, y) = (&out[a - 1 - k], &out[b - 1 - k]);
        let branches = match (x, y) {
            (
                Insn::Branch { cond, label, .. },
                Insn::Branch { cond: c, label: l, .. },
            ) => *cond != Cond::T && cond == c && canon.get(label) == canon.get(l),
            _ => false,
        };
        if !branches && (x != y || !straight(x) || absolute_access(x)) {
            break;
        }
        k += 1;
    }
    k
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
fn absolute_access(i: &Insn) -> bool {
    !matches!(
        i,
        Insn::Jsr(_) | Insn::Jmp(_) | Insn::Pea(_) | Insn::Lea { .. }
    ) && i
        .eas()
        .iter()
        .any(|e| matches!(e, Ea::AbsL(..) | Ea::AbsW(_)))
}

/// Drop the labels that a merge left with no branch to them in the middle
/// of an arm's code (`emptied`): the arms are compared on past them, so the
/// tail they share can have a join inside (bead domain-pascal-dl92m).
/// AUDIT_$CONTROL 0xE71652 `bra.s 0xE71662` into the other arm's `move.w
/// D1,(-2,A5,D0.w)`, the store before the inner `if`'s join 0xE71666;
/// reported by domain-c, cc.m68k 0x7AFE0 `bra.s 0x7AFF6`, seven labels in
/// the shared code.  A label after a branch stays: the `bra` after it may
/// still go ([`invert_over_bra`]).
fn drop_dead_labels(out: &mut Vec<Insn>, emptied: &[u32]) {
    let used: HashSet<u32> = out
        .iter()
        .filter_map(|i| match i {
            Insn::Branch { label: l, .. }
            | Insn::Dbf { label: l, .. }
            | Insn::DbfFwd { label: l, .. }
            | Insn::TableEntry { target: l, .. } => Some(*l),
            _ => None,
        })
        .collect();
    let mut i = 1;
    while i < out.len() {
        let dead = matches!(out[i], Insn::Label(l) if emptied.contains(&l) && !used.contains(&l));
        if dead && straight(&out[i - 1]) {
            out.remove(i);
        } else {
            i += 1;
        }
    }
}

/// One merge, if any join has one: `true` when `out` changed.
///
/// A join's predecessors are the forward `bra`s to its label and the
/// arm falling through to it.  An arm merges into the falling-through
/// arm when their tails agree, else into the last other arm [`keeps`]
/// lets it.
fn merge_one(
    out: &mut Vec<Insn>,
    back: bool,
    calls: bool,
    emptied: &mut Vec<u32>,
    fresh: &mut Vec<u32>,
) -> bool {
    drop_dead_labels(out, emptied);
    let at: HashMap<u32, usize> = out
        .iter()
        .enumerate()
        .filter_map(|(k, i)| match i {
            Insn::Label(l) => Some((*l, k)),
            _ => None,
        })
        .collect();
    // Labels next to each other are one join: the end of an `else if`
    // chain, each nested `if` ending there with a label of its own, is
    // reached from arms at every level (Reported by ../source: SR10.2
    // /com/obty's decode_type_uid shares one copy-and-fill tail among the
    // names of a length, its body every error tail; also date,
    // cvt_rec_uasc, sigp, help, fpat, lvolfs; the kernel's PARITY_$CHK_IO
    // 0xE0B1A4 `bne.s` into the outer `else` part's `clr.w D0`, above).
    // Each label maps to the first of its run.
    let mut canon: HashMap<u32, u32> = HashMap::new();
    let mut run: Option<u32> = None;
    for i in out.iter() {
        match i {
            Insn::Label(l) => {
                canon.insert(*l, *run.get_or_insert(*l));
            }
            _ => run = None,
        }
    }
    // Each join's predecessors, in textual order: the index of a forward
    // `bra` to one of its labels, or of its first label for the arm
    // falling through (`true`).
    let mut preds: HashMap<u32, Vec<(usize, bool)>> = HashMap::new();
    let mut order: Vec<u32> = Vec::new();
    // The heads that `bra`s go back to (`back`): their arms are those
    // `bra`s only, kept apart from the forward joins (`u32::MAX - head`).
    let back_key = |l: u32| u32::MAX - canon[&l];
    for (k, i) in out.iter().enumerate() {
        let (l, ft) = match i {
            Insn::Branch {
                cond: Cond::T,
                label,
                ..
            } if at.get(label).is_some_and(|&p| p > k) => (canon[label], false),
            Insn::Branch {
                cond: Cond::T,
                label,
                ..
            } if back && at.get(label).is_some_and(|&p| p < k) => (back_key(*label), false),
            Insn::Label(l)
                if k > 0
                    && !terminator(&out[k - 1])
                    && !matches!(out[k - 1], Insn::Label(_)) =>
            {
                (*l, true)
            }
            _ => continue,
        };
        if !preds.contains_key(&l) {
            order.push(l);
        }
        preds.entry(l).or_default().push((k, ft));
    }
    for l in order {
        let ps = &preds[&l];
        if ps.len() < 2 {
            continue;
        }
        let fall = ps.iter().position(|&(_, ft)| ft);
        let shared = |a: usize, b: usize| {
            let k = common_suffix(out, &canon, a, b);
            let call = |i: &Insn| matches!(i, Insn::Jsr(_) | Insn::Bsr { .. });
            let push = |i: &Insn| {
                matches!(i, Insn::Pea(_)) || i.eas().iter().any(|e| matches!(e, Ea::PreDec(7)))
            };
            // A copy already cut to a shared tail goes on into it only up to
            // its last call: il_utils_$adjust_uc cc.m68k 0x7DDF4..0x7DE12
            // and 0x7DE86..0x7DEA4, the same three calls, kept twice up to
            // the `bra` to the third's `bsr` (0x7DFE0; bead
            // domain-pascal-m8q6a).
            let k = if calls && fresh.contains(&l) {
                (0..k).find(|&i| call(&out[a - 1 - i])).unwrap_or(k)
            } else {
                k
            };
            let tail = &out[a - k..a];
            if calls && !tail.iter().any(call) {
                // The branch inside a boolean value's own code is no part
                // of a tail: `size in [1, 2, 4]` assigned in two arms keeps
                // both `bne end; st D0` (chk_sz_restr cc.m68k 0xB6952,
                // 0xB696A).
                let value = |i: usize| {
                    matches!(tail[i], Insn::Branch { .. })
                        && matches!(tail.get(i + 1), Some(Insn::Scc { cond: Cond::T, dst: Ea::Reg(_) }
                            | Insn::Clr { size: Size::B, dst: Ea::Reg(_) }))
                };
                let k = (0..k).rev().find(|&i| value(i)).map_or(k, |i| k - i - 1);
                let tail = &out[a - k..a];
                if k < 2 || tail.iter().any(push) {
                    0
                } else {
                    k
                }
            } else {
                k
            }
        };
        for (pi, &(pend, ft)) in ps.iter().enumerate() {
            if ft {
                continue;
            }
            let mut partner = None;
            if let Some(f) = fall {
                let k = shared(pend, ps[f].0);
                if k > 0 {
                    partner = Some((ps[f].0, k));
                }
            }
            if partner.is_none() {
                for q in (0..ps.len()).rev() {
                    let (qend, ft) = ps[q];
                    if q == pi || ft {
                        continue;
                    }
                    let k = shared(pend, qend);
                    if k > 0 && keeps(out, fresh, pend, qend, k) {
                        partner = Some((qend, k));
                        break;
                    }
                }
            }
            if let Some((rend, k)) = partner {
                apply(out, pend, rend, k, emptied, fresh);
                return true;
            }
        }
    }
    false
}

/// The index of the instruction before `s`, past the labels this pass
/// made (`fresh`: the arm is still entered as before it).
fn before(out: &[Insn], fresh: &[u32], s: usize) -> Option<usize> {
    (0..s)
        .rev()
        .find(|&i| !matches!(out[i], Insn::Label(l) if fresh.contains(&l)))
}

/// Whether the arm ending at `end` is nothing but its `k`-instruction
/// tail: entered after a branch, or at a label that nothing falls into.
fn whole(out: &[Insn], fresh: &[u32], end: usize, k: usize) -> bool {
    before(out, fresh, end - k)
        .is_none_or(|i| !straight(&out[i]) && !mid(out, fresh, end, k))
}

/// Whether the `k`-instruction tail before `end` starts at a join inside
/// its arm: a label that the arm's code before it falls into.
fn mid(out: &[Insn], fresh: &[u32], end: usize, k: usize) -> bool {
    before(out, fresh, end - k).is_some_and(|i| {
        matches!(out[i], Insn::Label(_)) && before(out, fresh, i).is_some_and(|j| straight(&out[j]))
    })
}

/// No arm falling through: whether the arm ending at `a` merges into the
/// one ending at `b` (`b` keeps the copy of their `k`-instruction tail):
/// the later keeps it, except that an arm that is nothing but the tail
/// goes into a copy that starts at a join inside its arm (ACL_$COPY
/// 0xE49520 `beq.s 0xE494F8`, the later arm, nothing but the call, into
/// the earlier arm's copy after its inner `if`'s join; TTY_$K_GET).
fn keeps(out: &[Insn], fresh: &[u32], a: usize, b: usize, k: usize) -> bool {
    let into = |x: usize, y: usize| whole(out, fresh, x, k) && mid(out, fresh, y, k);
    into(a, b) || b > a && !into(b, a)
}

/// Replace the `k` instructions before `pend` and the `bra` at `pend`
/// by a `bra` to the `k` instructions before `rend`.  `emptied`: the
/// labels of arms left as a lone `bra` ([`invert_over_bra`]); `fresh`:
/// the labels this pass made, which go with their copy.
fn apply(
    out: &mut Vec<Insn>,
    pend: usize,
    rend: usize,
    k: usize,
    emptied: &mut Vec<u32>,
    fresh: &mut Vec<u32>,
) {
    let mut target = rend - k;
    let mut inserted = false;
    let label = match target.checked_sub(1).map(|t| &out[t]) {
        Some(Insn::Label(l)) => *l,
        _ => {
            let l = fresh_label(out);
            fresh.push(l);
            out.insert(target, Insn::Label(l));
            target += 1;
            inserted = true;
            l
        }
    };
    // The arm's indices shift by one when a label went in before it.
    let shift = usize::from(inserted && pend > target);
    let (start, end) = (pend + shift - k, pend + shift);
    let bra = Insn::Branch {
        cond: Cond::T,
        label,
        short: true,
        back: end > target,
    };
    out.splice(start..=end, [bra]);
    // A copy this pass made that goes ([`keeps`]): the arms
    // branching to it go to the kept one, and its label goes (the arm is
    // entered as before).
    let mut start = start;
    while let Some(Insn::Label(l)) = start.checked_sub(1).map(|t| out[t].clone()) {
        if l == label || !fresh.contains(&l) {
            break;
        }
        retarget(out, l, label);
        out.remove(start - 1);
        start -= 1;
    }
    // An arm that was nothing but the tail, entered by falling through
    // its condition's branch over it: that branch inverts
    // ([`invert_over_bra`]).
    // Past the arm's own labels (bead domain-pascal-23bf).
    let mut before = start.checked_sub(1);
    while let Some(t) = before.filter(|&t| matches!(out[t], Insn::Label(_))) {
        before = t.checked_sub(1);
    }
    if let (Some(Insn::Branch { cond, label: x, .. }), Some(Insn::Label(y))) =
        (before.map(|t| &out[t]), out.get(start + 1))
    {
        if *cond != Cond::T && x == y {
            emptied.push(*x);
        }
    }
    // An arm that was nothing but the tail: its label's branches go
    // to the kept copy; entered by a branch only, the arm goes too.
    if let Some(Insn::Label(l)) = start.checked_sub(1).map(|t| out[t].clone()) {
        if l != label {
            let entered = start < 2 || !terminator(&out[start - 2]);
            retarget(out, l, label);
            if entered {
                emptied.push(l);
            } else {
                out.drain(start - 1..=start);
            }
        }
    }
}

/// Every branch and table entry to `from` goes to `to`.
fn retarget(out: &mut [Insn], from: u32, to: u32) {
    for i in out.iter_mut() {
        match i {
            Insn::Branch { label, .. }
            | Insn::Dbf { label, .. }
            | Insn::DbfFwd { label, .. }
            | Insn::TableEntry { target: label, .. }
                if *label == from =>
            {
                *label = to;
            }
            _ => {}
        }
    }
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
fn fix_directions(out: &mut [Insn]) {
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
