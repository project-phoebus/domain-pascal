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
//! The rule (Verified at the sites above; which arms are merged when no
//! arm falls through to the join Uncertain, one site each): the arm that
//! falls through to the join keeps the tail and every other arm's
//! identical suffix becomes a `bra` to it (forward from the arms before
//! it, backward from one after it: TERM_$CONTROL 0xE66C24 `moveq #2,D0;
//! bra.s 0xE66C10` back to the first arm's `move.l D0,(-28,A6); bra.w`
//! where neither arm falls through, the first kept; SAU9 SCSI_$C90_INT's
//! seven arms all `bra` to the join and the last is kept).  Without a
//! falling-through arm the MC68020 code keeps the last arm's copy, and
//! the MC68010 code chooses by the arms' shapes ([`keeps`]).  An arm that
//! is nothing but the shared tail is dropped and the branches to it
//! retargeted (LOG_$ADD's `beq.s 0xE176D2`).  An instruction that
//! accesses memory at an absolute address is never shared
//! ([`absolute_access`]; bead domain-pascal-4t5e).
//!
//! The pass runs on the final instruction list of a routine, after
//! allocation and scheduling and before the branches are sized: a tail
//! is a run of straight-line instructions (no label, branch, loop
//! instruction, jump, table or data cell) equal in every operand.

use std::collections::HashMap;

use crate::insn::{Cond, Ea, Insn};
use crate::Cpu;

/// Merge the identical tails of `out`'s joins (the module doc).
///
/// `last`: with no arm falling through, keep the last arm's copy (the
/// MC68020 code, and a program's routines: Reported by ../source, SR10.2
/// /com/ppri's two `then` arms sharing `pea; jsr pgm_$set_severity; bra`,
/// the earlier arm branching into the later; sigp; edsd's write tails),
/// else the first's (the MC68010 kernel's TERM_$CONTROL 0xE66C24).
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
pub fn merge_tails(out: &mut Vec<Insn>, cpu: Cpu, last: bool, back: bool) {
    let (mut emptied, mut fresh) = (Vec::new(), Vec::new());
    while merge_one(out, cpu.is_68020() || last, last || back, &mut emptied, &mut fresh) {}
    invert_over_bra(out, &emptied);
    if last {
        drop_bra_to_next(out);
    }
    fix_directions(out);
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
pub fn pass_a5_in_a0(out: &mut Vec<Insn>, later: &std::collections::HashSet<String>) {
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
/// LOG_$ADD 0xE176C8 `beq.s 0xE176D2`).
fn invert_over_bra(out: &mut Vec<Insn>, emptied: &[u32]) {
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
            if *cond != Cond::T
                && l1 == l
                && emptied.contains(l)
                && (j == k + 1 || no_exit_before(out, j + 1, *l2))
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
fn common_suffix(out: &[Insn], a: usize, b: usize) -> usize {
    let mut k = 0;
    while k < a && k < b {
        let (x, y) = (&out[a - 1 - k], &out[b - 1 - k]);
        if x != y || !straight(x) || absolute_access(x) {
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

/// One merge, if any join has one: `true` when `out` changed.
///
/// A join's predecessors are the forward `bra`s to its label and the
/// arm falling through to it.  An arm merges into the falling-through
/// arm when their tails agree; otherwise, in MC68010 code, into another
/// arm as [`keeps`] decides, its order being the arms branching to the
/// innermost label of the join's run first, then textual order; in
/// MC68020 code into the latest arm after it (SCSI_$C90_INT 0x3C4A5B36).
fn merge_one(
    out: &mut Vec<Insn>,
    last: bool,
    back: bool,
    emptied: &mut Vec<u32>,
    fresh: &mut Vec<u32>,
) -> bool {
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
    // `depth`: a label's place in its run, 0 for the first (the end of
    // the innermost `if`).
    let mut canon: HashMap<u32, u32> = HashMap::new();
    let mut depth: HashMap<u32, usize> = HashMap::new();
    let mut run: Option<(u32, usize)> = None;
    for i in out.iter() {
        match i {
            Insn::Label(l) => {
                let (first, n) = run.map_or((*l, 0), |(f, n)| (f, n + 1));
                run = Some((first, n));
                canon.insert(*l, first);
                depth.insert(*l, n);
            }
            _ => run = None,
        }
    }
    // An arm's place among a join's arms when none falls through, in
    // MC68010 code: the arm branching to the innermost label first, then
    // textual order ([`merge_one`]'s doc).
    let place = |k: usize| match &out[k] {
        Insn::Branch { label, .. } => (depth.get(label).copied().unwrap_or(0), k),
        _ => (0, k),
    };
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
        // The arms of a loop head keep the last arm's copy, the earlier
        // ones branching into it (/com/edacl 0xADCE; swtlib's swt_$fcopy
        // 0xC346 `bra.s 0xC358`, the `then` arm into the `else` arm's
        // call, a library module whose forward joins keep the first:
        // clib unix_disk_$get_info).
        let last = last || (back && l > u32::MAX / 2);
        let fall = ps.iter().position(|&(_, ft)| ft);
        for (pi, &(pend, ft)) in ps.iter().enumerate() {
            if ft {
                continue;
            }
            let mut partner = None;
            if let Some(f) = fall {
                let k = common_suffix(out, pend, ps[f].0);
                if k > 0 {
                    partner = Some((ps[f].0, k));
                }
            }
            if partner.is_none() && last {
                for q in (pi + 1..ps.len()).rev() {
                    if ps[q].1 {
                        continue;
                    }
                    let k = common_suffix(out, pend, ps[q].0);
                    if k > 0 {
                        partner = Some((ps[q].0, k));
                        break;
                    }
                }
            } else if partner.is_none() {
                // The arms this one may merge into ([`keeps`]): first a
                // copy that stays (one that could not go without a branch
                // more, FILE_$LOCAL_LOCK_VERIFY 0xE608B6), then the others
                // in the order, except that of copies that could go the
                // last is taken (SIO_$K_SET_PARAM's four checks all branch
                // to the last one's store, 0xE682D4).
                let mut best: Option<((bool, isize, usize), usize, usize)> = None;
                for q in 0..ps.len() {
                    if q == pi || ps[q].1 {
                        continue;
                    }
                    let (qend, k) = (ps[q].0, common_suffix(out, pend, ps[q].0));
                    if k == 0 || !keeps(out, fresh, pend, qend, k, place(qend) < place(pend)) {
                        continue;
                    }
                    let (d, n) = place(qend);
                    let goes = whole(out, fresh, qend, k) && droppable(out, fresh, qend, k);
                    let key = if goes {
                        (true, -(n as isize), 0)
                    } else {
                        (false, d as isize, n)
                    };
                    if best.as_ref().is_none_or(|b| key < b.0) {
                        best = Some((key, qend, k));
                    }
                }
                partner = best.map(|(_, qend, k)| (qend, k));
            }
            if let Some((rend, k)) = partner {
                apply(out, pend, rend, k, emptied, fresh, !last);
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

/// MC68010, no arm falling through: whether the arm ending at `a` merges
/// into the one ending at `b` (`b` keeps the copy of their `k`-instruction
/// tail).  `ahead`: `b` comes first in [`merge_one`]'s order.
///
/// - A copy that starts at a join inside its arm is kept (ACL_$COPY
///   0xE49520 `beq.s 0xE494F8`, the later arm, nothing but the call, into
///   the earlier arm's copy after its inner `if`'s join);
/// - of two arms that are nothing but the tail, one that can go without
///   a branch more goes ([`droppable`]; the choice of the copy it goes
///   into is [`merge_one`]'s: SIO_$K_SET_PARAM 0xE68258 `bhi.s
///   0xE682D4`, RIP_$SERVER 0xE68AE0 `bne.s 0xE68B16`, VTOC_$GET_NAME_
///   DIRS 0xE39410 `beq.s 0xE39454`, PBU2_$ASSOC SAU3 0xE58C28 `bne.s
///   0xE58C50`, the earlier going into the later);
/// - else the order: the arm branching to the innermost label of the
///   join's run keeps the copy (DMA_$CHECK 0xE0A436 `bra.s 0xE0A43E`,
///   the outer arm into the inner one that is nothing but the tail;
///   DISK_INTERRUPT 0xE0AAE2, PROC2_$DEBUG 0xE4168A, NET_$FIND_HANDLER
///   0xE5A15C), and of arms to one label the first (TERM_$CONTROL
///   0xE66C24 `moveq #2,D0; bra.s 0xE66C10`; TTY_$I_RCV's `case` table
///   0xE1B9C0, two entries to 0xE1BB32 inside an earlier arm, the arm
///   that was nothing but its tail gone).
fn keeps(out: &[Insn], fresh: &[u32], a: usize, b: usize, k: usize, ahead: bool) -> bool {
    let (ma, mb) = (mid(out, fresh, a, k), mid(out, fresh, b, k));
    if ma != mb {
        mb
    } else if whole(out, fresh, a, k) && whole(out, fresh, b, k) {
        droppable(out, fresh, a, k)
    } else {
        ahead
    }
}

/// Whether the arm ending at `end`, nothing but its `k`-instruction tail,
/// can go without a branch more: entered at a label, or after a
/// conditional branch to the code right after it, which then inverts
/// ([`invert_over_bra`]).  Not so FILE_$LOCAL_LOCK_VERIFY 0xE6086A
/// `clr.l (A3); bra.s`, after `beq.s 0xE608D2` to the test of the loop
/// that follows: it keeps the copy and the two arms in the loop branch
/// back to it (0xE608B6, 0xE608CC `beq.s 0xE6086A`).
fn droppable(out: &[Insn], fresh: &[u32], end: usize, k: usize) -> bool {
    match before(out, fresh, end - k).map(|i| &out[i]) {
        Some(Insn::Label(_)) => true,
        Some(Insn::Branch { cond, label, .. }) => {
            *cond != Cond::T && matches!(out.get(end + 1), Some(Insn::Label(l)) if l == label)
        }
        _ => false,
    }
}

/// Replace the `k` instructions before `pend` and the `bra` at `pend`
/// by a `bra` to the `k` instructions before `rend`.  `emptied`: the
/// labels of arms left as a lone `bra` ([`invert_over_bra`]); `fresh`:
/// the labels this pass made, which go with their copy when
/// `drop_fresh`.
fn apply(
    out: &mut Vec<Insn>,
    pend: usize,
    rend: usize,
    k: usize,
    emptied: &mut Vec<u32>,
    fresh: &mut Vec<u32>,
    drop_fresh: bool,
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
    // A copy this pass made that goes (MC68010, [`keeps`]): the arms
    // branching to it go to the kept one, and its label goes (the arm is
    // entered as before, [`droppable`]).
    let mut start = start;
    while let Some(Insn::Label(l)) = start.checked_sub(1).map(|t| out[t].clone()) {
        if !drop_fresh || l == label || !fresh.contains(&l) {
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
fn fresh_label(out: &[Insn]) -> u32 {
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
