//! Spilling (bead domain-pascal-qea9).
//!
//! **Best effort (not byte-identical): the original has no conventional
//! spills** (bead domain-pascal-ei42 asks what it does instead where dpc
//! runs out of registers; codegen-patterns 12.4, "Spilling").  When a
//! body does not colour even without its constraints of form and without
//! its holds through calls (`isel.rs`, `select_body_with`), values are
//! taken out of registers until it does:
//!
//! - the value is chosen among the one that found no register and the
//!   values of its class live where it is: the one live longest per
//!   instruction that names it;
//! - each instruction that reads it is preceded by a reload into a new
//!   value of the same class, which the instruction reads instead, and
//!   each one that writes it is followed by a store (and, when it writes
//!   only part of the register, a `move.w` or `move.b` into a data
//!   register, also preceded by a reload where an earlier write may have
//!   stored the rest; an `s<cc>`, which reads the flags, has its
//!   destination spilled only where no earlier write reaches it).  Where it goes ([`Form`]): an address value is
//!   parked in a new data value (`move.l At,Dw` / `movea.l Dw,At`; a load
//!   from a frame slot straight into Dw) where data registers look free
//!   over its range (the image keeps address values in data registers
//!   when A2-A4 are all in use, `docs/register-model.md`, "Step 4 begun";
//!   codegen-patterns 12.2, "Pointers in data registers"); else an address
//!   loaded once from a by-address parameter's slot is loaded from that
//!   slot again (no store); any other value
//!   goes to a 4-byte frame slot of its own below the locals (`move.l
//!   Rt,(d,A6)`, `move.l (d,A6),Dt` / `movea.l (d,A6),At`);
//! - a step by a constant is done where the value is ([`step_home`]);
//! - the condition codes are kept: a reload into a data register, which
//!   sets them, is not placed where they are live, and a store, which sets
//!   them too, only where they are dead or after a `move`, `moveq` or
//!   `clr` into the data register, whose flags a `tst` of that register
//!   after the store sets again; a value that would need either
//!   elsewhere is spilled only where no other can be, to a slot, with
//!   `movem.l` of the one register, which keeps the flags ([`Keep`]); a
//!   `case` dispatch's register is not spilled, and a `dbf` counter only
//!   where nothing else can be either, to a slot it counts in
//!   ([`spill_form_dbf`]);
//! - where the value that found no register is live across a call that
//!   writes D2-D5 or more (the floating point interpreter, an
//!   `options(nosave)` routine), the values live across such a call with
//!   it come first: others leave it as it is;
//! - the body is coloured again, until it colours (each spill removes one
//!   value of the body; the reloads' and stores' values are never
//!   spilled; a parked value may go to a slot later).
//!
//! The body's instructions keep their indices: the result gives them
//! (renamed) and, apart, the reloads before and the stores after each,
//! which the selector splices in after its checks (`isel.rs`).

use std::collections::{BTreeSet, HashMap};

use crate::insn::{AluOp, Ea, Insn, Reg, RegSet, Size};
use crate::regs::{access, allocate_blame, is_virtual, liveness, rename, RegKey};

/// Where an instruction of the rewritten body comes from: the body's own
/// instruction `k`, or a reload or store of a spilled value placed next to
/// it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tag {
    Orig(usize),
    Spill(usize),
}

/// A body coloured with spills.
#[derive(Debug)]
pub struct Spilled {
    /// The body's own instructions, renamed (as many as the input).
    pub insns: Vec<Insn>,
    /// The reloads before each instruction (also before a partial write
    /// that may follow an earlier write).
    pub before: Vec<Vec<Insn>>,
    /// The stores (and `tst`s) after each instruction.
    pub after: Vec<Vec<Insn>>,
    /// The body's own instructions that nothing needs any more: the one
    /// load of a parameter that is loaded from its slot at each use.
    pub dead: Vec<usize>,
    /// The callee-saved registers the colouring uses.
    pub saves: RegSet,
    /// The frame bytes the spill slots take below `base`.
    pub bytes: u32,
}

/// Colour `body` (over virtual registers, as `allocate_apart` takes it,
/// with no constraints of form and no holds) with values spilled to frame
/// slots at `(-(base + 4 (k + 1)),A6)`.  `remat`: the parameter slots
/// nothing writes, from which a parameter loaded once is loaded again.
/// `Err` when a value finds no
/// register and nothing it interferes with can be spilled.
pub fn allocate_spilling(
    body: &[Insn],
    exit: &[Reg],
    coalesce: &[(Reg, Reg)],
    base: u32,
    remat: &[i32],
) -> Result<Spilled, String> {
    let mut code: Vec<(Tag, Insn)> = body
        .iter()
        .cloned()
        .enumerate()
        .map(|(k, i)| (Tag::Orig(k), i))
        .collect();
    let mut next = Fresh::new(body);
    let mut temps: BTreeSet<RegKey> = BTreeSet::new();
    let mut slots: u32 = 0;
    let mut dead: Vec<usize> = Vec::new();
    loop {
        let mut insns: Vec<Insn> = code.iter().map(|(_, i)| i.clone()).collect();
        let failed = match allocate_blame(&mut insns, exit, &[], &[], None, &[], coalesce, &[]) {
            Ok(saves) => {
                let n = body.len();
                let mut own: Vec<Option<Insn>> = vec![None; n];
                let mut before: Vec<Vec<Insn>> = vec![Vec::new(); n];
                let mut after: Vec<Vec<Insn>> = vec![Vec::new(); n];
                for ((tag, _), insn) in code.iter().zip(insns) {
                    match *tag {
                        Tag::Orig(k) => own[k] = Some(insn),
                        Tag::Spill(k) if own[k].is_none() => before[k].push(insn),
                        Tag::Spill(k) => after[k].push(insn),
                    }
                }
                return Ok(Spilled {
                    insns: own
                        .into_iter()
                        .map(|i| i.expect("every instruction kept"))
                        .collect(),
                    before,
                    after,
                    dead,
                    saves,
                    bytes: 4 * slots,
                });
            }
            Err((_, Some(v))) => v,
            Err((what, None)) => return Err(what),
        };
        let plain: Vec<Insn> = code.iter().map(|(_, i)| i.clone()).collect();
        let Some((v, form)) = choose(&plain, exit, failed, &temps, remat) else {
            return Err("more values live at once than there are registers".into());
        };
        let off = base
            .checked_add(4 * (slots + 1))
            .filter(|&o| o <= 0x7fff)
            .ok_or("a spill slot beyond `link.w`'s reach")?;
        let off = -(off as i32);
        if matches!(form, Form::Remat(_)) {
            // Not where a branch reads the flags the load sets.
            let (_, cc_out) = cc_live(&plain);
            dead.extend(code.iter().zip(cc_out).filter_map(|((tag, i), cc)| {
                match tag {
                    Tag::Orig(k) if !cc && access(i).defs.contains(&v) => Some(*k),
                    _ => None,
                }
            }));
        }
        code = spill(&code, v, &form, off, &mut next, &mut temps)
            .ok_or("more values live at once than there are registers (no new virtual register)")?;
        if form == Form::Slot {
            slots += 1;
        }
    }
}

/// The local of `locals` (the registers of locals that have a frame place,
/// and of pass counters)
/// that gives its register up where `body` does not colour: of those live
/// where the value that found no register is (across a call that writes
/// D2-D5 or more, where there is one), the one live longest per reference,
/// a reference counted ten times for each loop around it.  `None` where
/// the body colours or no local competes.
///
/// Reported by ../source: /lib/gprlib spline gpr_$spline_cubic_x 0x77B2A
/// works on `idx` in its frame place and holds `k`, of the innermost loop,
/// in D6; gdm_dn3000_4 load_lut 0x23282, 0x232BA `first` and `p` in theirs,
/// the innermost loop's values in registers (gap 167, bead
/// domain-pascal-7glq).  Over the units of /lib and /com: 72 routines
/// nearer the image, 23 further; with unweighted references, or the fewest
/// references, as many but less near.  A parameter's load at entry counts
/// (SMD_$LOC_EVENT alone changes without it in the SAU2 kernel, away from
/// the image: its local stays in the frame there).  The pass counter of a
/// counted loop competes too, its `dbf` as three references: it goes where
/// little but the loop itself uses a register (MST_$FORK, VTOC_$FREE_INDIRECT
/// and PMAP_$FILL_WRITE_QBLKS nearer the image, DIR_$DO_OP_FIX_DIR further by
/// 0.002), but gdm_dn560 load_lut 0x26344 keeps its counter and works on
/// `first` in the frame, which two references would lose (bead
/// domain-pascal-mc2p).  On a tie the later one
/// (NETLOG_$LOG_IT 0xE71BFC, 0xE71C02: the last two of six parameters).
pub fn crowded_local(
    body: &[Insn],
    exit: &[Reg],
    coalesce: &[(Reg, Reg)],
    locals: &[Reg],
) -> Option<Reg> {
    let mut insns = body.to_vec();
    let failed = match allocate_blame(&mut insns, exit, &[], &[], None, &[], coalesce, &[]) {
        Err((_, Some(v))) => v,
        _ => return None,
    };
    let live_out = liveness(body, exit, &[]);
    let (near, across) = competing(body, &live_out, failed);
    let mut depth = vec![0; body.len()];
    for (k, next) in crate::regs::successors(body).iter().enumerate() {
        for &at in next.iter().flatten().filter(|&&at| at <= k) {
            for d in &mut depth[at..=k] {
                *d += 1;
            }
        }
    }
    // Instructions live against weighted references, compared crosswise.
    let cost = |r: Reg| {
        let mut live = 0u64;
        let mut refs = 0u64;
        for (j, insn) in body.iter().enumerate() {
            live += live_out[j].contains(&RegKey(r)) as u64;
            let a = access(insn);
            if a.uses.contains(&r) || a.defs.contains(&r) {
                // A pass counter in the frame is read, written and followed
                // by a branch of its own (`subq.w #1,(d,A6); bcc`).
                let w = if matches!(insn, Insn::Dbf { .. }) { 3 } else { 1 };
                refs += w * 10u64.pow(depth[j].min(4));
            }
        }
        (live, refs.max(1))
    };
    for set in [&across, &near] {
        let mut best: Option<(Reg, (u64, u64))> = None;
        for r in set.iter().map(|r| r.0) {
            if !locals.contains(&r) || !same_class(r, failed) {
                continue;
            }
            let c = cost(r);
            if best.is_none_or(|(_, b)| c.0 * b.1 >= b.0 * c.1) {
                best = Some((r, c));
            }
        }
        if let Some((r, _)) = best {
            return Some(r);
        }
    }
    None
}

/// The values live where `failed` is, and those live with it across a call
/// that writes D2-D5 or more: they alone compete with it for D6 and D7 (or
/// for no register at all).
fn competing(
    insns: &[Insn],
    live_out: &[BTreeSet<RegKey>],
    failed: Reg,
) -> (BTreeSet<RegKey>, BTreeSet<RegKey>) {
    let mut near: BTreeSet<RegKey> = BTreeSet::new();
    let mut across: BTreeSet<RegKey> = BTreeSet::new();
    near.insert(RegKey(failed));
    for (insn, live) in insns.iter().zip(live_out) {
        let a = access(insn);
        if a.defs.contains(&failed) {
            near.extend(live.iter().copied());
        }
        if live.contains(&RegKey(failed)) {
            near.extend(a.defs.iter().map(|&r| RegKey(r)));
            if !a.defs.contains(&failed) && a.defs.contains(&Reg::D(2)) {
                across.extend(live.iter().filter(|r| !a.defs.contains(&r.0)));
            }
        }
    }
    (near, across)
}

/// New virtual register numbers, after the highest the body uses.
struct Fresh {
    next_d: u16,
    next_a: u16,
}

impl Fresh {
    fn new(body: &[Insn]) -> Fresh {
        let mut f = Fresh {
            next_d: crate::regs::VBASE as u16,
            next_a: crate::regs::VBASE as u16,
        };
        for i in body {
            let a = access(i);
            for r in a.uses.iter().chain(a.defs.iter()) {
                match *r {
                    Reg::D(n) if is_virtual(*r) => f.next_d = f.next_d.max(n as u16 + 1),
                    Reg::A(n) if is_virtual(*r) => f.next_a = f.next_a.max(n as u16 + 1),
                    _ => {}
                }
            }
        }
        f
    }

    fn take(&mut self, like: Reg) -> Option<Reg> {
        let n = match like {
            Reg::D(_) => &mut self.next_d,
            Reg::A(_) => &mut self.next_a,
        };
        let r = *n;
        *n += 1;
        Some(match like {
            Reg::D(_) => Reg::D(r),
            Reg::A(_) => Reg::A(r),
        })
    }
}

/// Whether the condition codes are live into and out of each instruction
/// (`crate::sched`'s model, which takes physical registers: each virtual
/// one is read as the first of its class).
fn cc_live(insns: &[Insn]) -> (Vec<bool>, Vec<bool>) {
    let phys: Vec<Insn> = insns
        .iter()
        .map(|i| {
            let mut i = i.clone();
            rename(&mut i, &|r| match r {
                Reg::D(_) if is_virtual(r) => Reg::D(0),
                Reg::A(_) if is_virtual(r) => Reg::A(0),
                _ => r,
            });
            i
        })
        .collect();
    let out = crate::sched::cc_live_out(&phys);
    let inn = phys
        .iter()
        .zip(&out)
        .map(|(i, &o)| {
            let (reads, sets) = crate::sched::cc_effect(i);
            reads || (o && !sets)
        })
        .collect();
    (inn, out)
}

fn same_class(a: Reg, b: Reg) -> bool {
    std::mem::discriminant(&a) == std::mem::discriminant(&b)
}

/// Per instruction, whether some path from the entry to it passes a
/// write of `v`: where none does, a partial write needs no reload first
/// (the rest of the register is undefined either way).
fn written_before(insns: &[Insn], v: Reg) -> Vec<bool> {
    let succ = crate::regs::successors(insns);
    let defs: Vec<bool> = insns.iter().map(|i| access(i).defs.contains(&v)).collect();
    let mut inn = vec![false; insns.len()];
    loop {
        let mut changed = false;
        for j in 0..insns.len() {
            if !(inn[j] || defs[j]) {
                continue;
            }
            for s in succ[j].iter().flatten() {
                if !inn[*s] {
                    inn[*s] = true;
                    changed = true;
                }
            }
        }
        if !changed {
            return inn;
        }
    }
}

/// Whether `insn` writes all of `v` without reading it (no reload is
/// needed before it).
fn full_def(insn: &Insn, v: Reg) -> bool {
    match insn {
        Insn::Moveq { .. } | Insn::Movea { .. } | Insn::Lea { .. } | Insn::SubaSelf(_) => true,
        Insn::Move {
            size: Size::L,
            dst: Ea::Reg(r),
            ..
        }
        | Insn::Clr {
            size: Size::L,
            dst: Ea::Reg(r),
        } => *r == v,
        _ => false,
    }
}

/// The `tst` after a store that sets the flags `insn` set by writing the
/// data register `v` (`move`, `moveq`, `clr`: N and Z of the value, V and
/// C clear, X kept), or `None`.
fn retest(insn: &Insn, v: Reg) -> Option<Size> {
    match insn {
        Insn::Moveq { dst, .. } if Reg::D(*dst) == v => Some(Size::L),
        Insn::Move {
            size,
            dst: Ea::Reg(r),
            ..
        }
        | Insn::Clr {
            size,
            dst: Ea::Reg(r),
        } if *r == v && matches!(v, Reg::D(_)) => Some(*size),
        _ => None,
    }
}

/// How a value is spilled.
#[derive(Clone, Debug, PartialEq)]
enum Form {
    /// To a frame slot of its own: reloads before its reads, stores after
    /// its writes.
    Slot,
    /// Loaded again from where it was loaded: its one write is `insn`, a
    /// whole-register load of a parameter slot that holds an address
    /// (`remat`) and that the body never writes.  No slot and no store.
    Remat(Insn),
    /// An address value parked in a new data value: `move.l At,Dw` after
    /// its writes, `movea.l Dw,At` before its reads (the image keeps such
    /// values in data registers: the `with` temporary of msg_$openi in D2
    /// across SOCK_$OPEN; codegen-patterns 12.2, "Pointers in data
    /// registers").  Chosen where data registers are free over its range.
    Cross,
}

/// How `v` can be spilled in `insns`, or `None`: every reload and store
/// it needs keeps the condition codes, and no instruction that names it is
/// a `dbf` or a `case` dispatch.
#[cfg(test)]
fn spill_form(
    insns: &[Insn],
    v: Reg,
    cc_in: &[bool],
    cc_out: &[bool],
    live_out: &[BTreeSet<RegKey>],
    remat: &[i32],
) -> Option<Form> {
    spill_form_dbf(insns, v, cc_in, cc_out, live_out, remat, Keep::default())
}

/// What a spill may do beyond the plain forms ([`spill_form_dbf`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Keep {
    /// Reload or store a data value where the condition codes are live,
    /// with `movem.l`, which keeps them.  Best effort: no site.
    flags: bool,
    /// Count a `dbf` in the slot.
    dbf: bool,
}

/// [`spill_form`]; with `keep.flags`, also a value reloaded or stored
/// where the condition codes are live, to a frame slot; with `keep.dbf`,
/// also a `dbf` counter, to a frame slot
/// ([`Form::Slot`]): its `dbf`s become `subq.w #1,(d+2,A6); bcc` (the
/// same test: `dbf` branches unless the word was 0, where `subq` borrows),
/// where the condition codes are dead.  Best effort (not byte-identical):
/// only where nothing else can be spilled (a counter live across a call
/// of an `options(nosave)` routine, `regs::is_nosave_call`); no site.
fn spill_form_dbf(
    insns: &[Insn],
    v: Reg,
    cc_in: &[bool],
    cc_out: &[bool],
    live_out: &[BTreeSet<RegKey>],
    remat: &[i32],
    keep: Keep,
) -> Option<Form> {
    let dbf = keep.dbf;
    // Some reload or store keeps the flags: to a slot only ([`spill`]).
    let mut kept = false;
    if !is_virtual(v) {
        return None;
    }
    let mut defs: Vec<usize> = Vec::new();
    let mut counts = false;
    let written = written_before(insns, v);
    for (j, insn) in insns.iter().enumerate() {
        let a = access(insn);
        let (u, d) = (a.uses.contains(&v), a.defs.contains(&v));
        if !u && !d {
            continue;
        }
        if let Insn::Dbf {
            reg, until: None, ..
        } = insn
        {
            if dbf && Reg::D(*reg) == v && !cc_in[j] && !cc_out[j] {
                counts = true;
                continue;
            }
        }
        if matches!(
            insn,
            Insn::Dbf { .. } | Insn::TableIndex { .. } | Insn::TableJump { .. }
        ) {
            return None;
        }
        if d {
            defs.push(j);
        }
        let reload = u || (written[j] && !full_def(insn, v));
        // `movea` keeps the flags; `move` into a data register does not.
        if reload && matches!(v, Reg::D(_)) && cc_in[j] {
            if !keep.flags {
                return None;
            }
            kept = true;
        }
    }
    if keep.flags {
        kept |= defs
            .iter()
            .any(|&j| cc_out[j] && retest(&insns[j], v).is_none());
    }
    for &j in &defs {
        if counts && !kept && cc_out[j] && retest(&insns[j], v).is_none() {
            return None;
        }
    }
    if counts || kept {
        return Some(Form::Slot);
    }
    // A parameter's slot loaded once: its address, or its value as a whole.
    if let [j] = defs[..] {
        let load = match &insns[j] {
            Insn::Movea {
                size: Size::L,
                src: Ea::Disp(d, 6),
                dst,
            } if Reg::A(*dst) == v => Some(*d),
            Insn::Move {
                src: Ea::Disp(d, 6),
                dst: Ea::Reg(r),
                ..
            } if *r == v => Some(*d),
            _ => None,
        };
        if let Some(d) = load {
            if remat.contains(&d) {
                // Parked in a data register where one looks free, the
                // image's more common choice when A2-A4 are all in use (of
                // the longword slots of such routines, 212 are held in
                // D2-D7, 156 loaded again; docs/register-model.md, step
                // 4): loaded again otherwise.
                if matches!(v, Reg::A(_)) && !cc_out[j] && data_free(insns, v, live_out) {
                    return Some(Form::Cross);
                }
                return Some(Form::Remat(insns[j].clone()));
            }
        }
    }
    for &j in &defs {
        if cc_out[j] && retest(&insns[j], v).is_none() {
            return None;
        }
    }
    if matches!(v, Reg::A(_)) && data_free(insns, v, live_out) {
        return Some(Form::Cross);
    }
    Some(Form::Slot)
}

/// Whether a data register looks free wherever `v` is live: fewer than
/// eight data values live there, and fewer than six (D2-D7) across a
/// call.
fn data_free(insns: &[Insn], v: Reg, live_out: &[BTreeSet<RegKey>]) -> bool {
    insns.iter().zip(live_out).all(|(i, out)| {
        if !out.contains(&RegKey(v)) {
            return true;
        }
        let n = out.iter().filter(|r| matches!(r.0, Reg::D(_))).count();
        // None across a call of an `options(nosave)` routine, which writes
        // them all (`regs::is_nosave_call`).
        let limit = match i {
            Insn::Jsr(ea) if crate::regs::is_nosave_call(ea) || crate::regs::is_abnormal_call(ea) => 0,
            // D6 and D7 across the floating point interpreter, which
            // writes D2-D5 (`regs::fpp_clobbers`).
            Insn::Jsr(ea) if crate::regs::is_fpp_call(ea) => 2,
            // The same two calls through a cell (`--pic`).
            Insn::NosaveWrites => 0,
            Insn::Words(w) if !w.is_empty() => 2,
            Insn::Jsr(_) | Insn::Bsr { .. } => 6,
            _ => 8,
        };
        n < limit
    })
}

/// The value to spill when `failed` found no register, and how: among
/// `failed` and the values of its class that interfere with it, those
/// that can be spilled, the one live longest per instruction that names
/// it.
fn choose(
    insns: &[Insn],
    exit: &[Reg],
    failed: Reg,
    temps: &BTreeSet<RegKey>,
    remat: &[i32],
) -> Option<(Reg, Form)> {
    let live_out = liveness(insns, exit, &[]);
    let (cc_in, cc_out) = cc_live(insns);
    // One of the values live with `failed` across a call goes first, where
    // one can.
    let (near, across) = competing(insns, &live_out, failed);
    let mut span: HashMap<RegKey, usize> = HashMap::new();
    let mut names: HashMap<RegKey, usize> = HashMap::new();
    for (j, insn) in insns.iter().enumerate() {
        for r in &live_out[j] {
            *span.entry(*r).or_default() += 1;
        }
        let a = access(insn);
        let mut seen: Vec<Reg> = a.uses.clone();
        seen.extend(a.defs.iter().copied().filter(|d| !a.uses.contains(d)));
        for r in seen {
            *names.entry(RegKey(r)).or_default() += 1;
        }
    }
    let mut best: Option<(u64, RegKey, Form)> = None;
    // A value that needs the flags kept only where no other can go, a
    // `dbf` counter only where none of those can ([`spill_form_dbf`]).
    let keeps = [(false, false), (true, false), (true, true)].map(|(flags, dbf)| Keep { flags, dbf });
    let tries = [&across, &near]
        .into_iter()
        .flat_map(|set| keeps.map(|keep| (set, keep)));
    for (set, keep) in tries {
        for &r in set {
            if !same_class(r.0, failed) || temps.contains(&r) {
                continue;
            }
            let Some(form) = spill_form_dbf(insns, r.0, &cc_in, &cc_out, &live_out, remat, keep)
            else {
                continue;
            };
            // Live instructions per naming instruction, scaled to compare
            // as integers; ties go to the first in register order.
            let score = (span.get(&r).copied().unwrap_or(0) as u64 * 1024)
                / names.get(&r).copied().unwrap_or(1).max(1) as u64;
            if best.as_ref().is_none_or(|(b, _, _)| score > *b) {
                best = Some((score, r, form));
            }
        }
        if best.is_some() {
            break;
        }
    }
    best.map(|(_, r, form)| (r.0, form))
}

/// `insn`, a step of `v` by a constant, done where the spilled value is,
/// `home`: `addq.l #4,Dw`, `addq.l #4,(d,A6)`, `addi.l #k,...` for a step
/// `addq` cannot take (AST_$UPDATE_ASTE 0xE01652..0xE01660, its stepped
/// pointers at -160, -156 and -152 and in D5 and D4; DBUF_$INIT 0xE3ACD8
/// `addi.l #1024,D7`; DIR_$INIT 0xE3148E `addi.l #12,D4`; codegen-patterns
/// 12.4, "Spilling"; bead domain-pascal-z3jwz).  A step of an address
/// register leaves the condition codes, the others do not.
fn step_home(insn: &Insn, v: Reg, home: &Ea, cc_out: bool) -> Option<Insn> {
    let low = |size: Size| match home {
        Ea::Disp(d, n) => {
            let past = match size {
                Size::L => 0,
                Size::W => 2,
                Size::B => 3,
            };
            Ea::Disp(d + past, *n)
        }
        _ => home.clone(),
    };
    match insn {
        Insn::Addq { size, value, dst: Ea::Reg(r) } if *r == v => match v {
            Reg::A(_) if cc_out => None,
            Reg::A(_) => Some(Insn::Addq { size: Size::L, value: *value, dst: home.clone() }),
            Reg::D(_) => Some(Insn::Addq { size: *size, value: *value, dst: low(*size) }),
        },
        Insn::Subq { size, value, dst: Ea::Reg(r) } if *r == v => match v {
            Reg::A(_) if cc_out => None,
            Reg::A(_) => Some(Insn::Subq { size: Size::L, value: *value, dst: home.clone() }),
            Reg::D(_) => Some(Insn::Subq { size: *size, value: *value, dst: low(*size) }),
        },
        Insn::Lea { src: Ea::Disp(k, n), dst }
            if n == dst && Reg::A(*dst) == v && !cc_out && *k != 0 =>
        {
            Some(Insn::AluImm {
                op: if *k > 0 { AluOp::Add } else { AluOp::Sub },
                size: Size::L,
                imm: k.unsigned_abs() as i64,
                dst: home.clone(),
            })
        }
        _ => None,
    }
}

/// `code` with `v` spilled in `form` (to the frame slot `(off,A6)` for
/// [`Form::Slot`]): reloads before the instructions that read it, stores
/// after those that write it (see the module comment).  `None` when the
/// virtual register numbers run out.
fn spill(
    code: &[(Tag, Insn)],
    v: Reg,
    form: &Form,
    off: i32,
    next: &mut Fresh,
    temps: &mut BTreeSet<RegKey>,
) -> Option<Vec<(Tag, Insn)>> {
    let insns: Vec<Insn> = code.iter().map(|(_, i)| i.clone()).collect();
    let (cc_in, cc_out) = cc_live(&insns);
    let slot = Ea::Disp(off, crate::frame::FP);
    // The data value an address value is parked in.
    let park = match form {
        Form::Cross => Some(next.take(Reg::D(0))?),
        _ => None,
    };
    let written = written_before(&insns, v);
    let mut out = Vec::with_capacity(code.len() + 8);
    for (j, (tag, insn)) in code.iter().enumerate() {
        let a = access(insn);
        let (u, d) = (a.uses.contains(&v), a.defs.contains(&v));
        if !u && !d {
            out.push((*tag, insn.clone()));
            continue;
        }
        let k = match *tag {
            Tag::Orig(k) | Tag::Spill(k) => k,
        };
        // A `dbf` counter in its slot ([`spill_form_dbf`]): the low word
        // decremented in memory, then the branch while it did not borrow.
        if let (
            Insn::Dbf {
                reg,
                label,
                until: None,
            },
            Form::Slot,
        ) = (insn, form)
        {
            if Reg::D(*reg) == v {
                out.push((
                    *tag,
                    Insn::Subq {
                        size: Size::W,
                        value: 1,
                        dst: Ea::Disp(off + 2, crate::frame::FP),
                    },
                ));
                out.push((
                    Tag::Spill(k),
                    Insn::Branch {
                        cond: crate::insn::Cond::Cc,
                        label: *label,
                        short: true,
                        back: true,
                    },
                ));
                continue;
            }
        }
        // A parked value's load goes straight into its data register:
        // `move.l (d,A6),Dw` (MAC_OS_$OPEN 0xE0B24A, its parameters in
        // D6/D7).
        if let (
            Form::Cross,
            Insn::Movea {
                size: Size::L,
                src,
                dst,
            },
            false,
            false,
        ) = (form, insn, u, cc_out[j])
        {
            if Reg::A(*dst) == v && matches!(src, Ea::Disp(_, crate::frame::FP)) {
                out.push((
                    *tag,
                    Insn::Move {
                        size: Size::L,
                        src: src.clone(),
                        dst: Ea::Reg(park.expect("a parked value")),
                    },
                ));
                continue;
            }
        }
        // Where the value is, when an instruction can take it there: a
        // parked value's data register, its frame slot, a parameter's.
        let home = match form {
            Form::Cross => park.map(Ea::Reg),
            Form::Slot => Some(slot.clone()),
            Form::Remat(Insn::Movea {
                size: Size::L, src, ..
            }) => Some(src.clone()),
            Form::Remat(_) => None,
        };
        // An address compared with `nil`: `tst.l Dw`, no reload
        // (NET_IO module-local 0xE0E270 `tst.l D3`, copied to A3 only at
        // 0xE0E29E; SR10.2 /lib/gprlib gsr_$$open_virtual_device 0x4A41C
        // `tst.l D5`; codegen-patterns 12.2; bead domain-pascal-pwwx).
        // Pushed whole: `move.l Dw,-(SP)` (SR10.2 /lib/streams ios_$put
        // 0x37CB2, a by-address parameter's address held in a data
        // register; the kernel's EC2_$ADVANCE 0xE42CDA `move.l D0,-(SP)`,
        // codegen-patterns 12.2; bead domain-pascal-nkfu), or from its
        // slot, `move.l (d,A6),-(SP)` (VTOC_$ALLOCATE 0xE3890A; SAU2
        // pushes a longword parameter so 1034 times, its value or an
        // address, and `movea.l (d,A6),An; pea (An)` 4 times; bead domain-pascal-gsy6).
        let direct = match (insn, &home) {
            (Insn::CmpaZero(n), Some(h)) if Reg::A(*n) == v => Some(Insn::Tst {
                size: Size::L,
                dst: h.clone(),
            }),
            // `pea` keeps the condition codes, `move` does not.
            (Insn::Pea(Ea::Ind(n)), Some(h)) if Reg::A(*n) == v && !cc_out[j] => {
                Some(Insn::Move {
                    size: Size::L,
                    src: h.clone(),
                    dst: Ea::PreDec(crate::frame::SP),
                })
            }
            (i, Some(h)) if !matches!(form, Form::Remat(_)) => step_home(i, v, h, cc_out[j]),
            _ => None,
        };
        if let Some(i) = direct {
            out.push((*tag, i));
            continue;
        }
        let t = next.take(v)?;
        temps.insert(RegKey(t));
        let to_t = |i: &Insn| {
            let mut i = i.clone();
            rename(&mut i, &|r| if r == v { t } else { r });
            i
        };
        if u || (written[j] && !full_def(insn, v)) {
            let reload = match (form, t) {
                (Form::Remat(load), _) => to_t(load),
                (Form::Cross, Reg::A(n)) => Insn::Movea {
                    size: Size::L,
                    src: Ea::Reg(park.expect("a parked value")),
                    dst: n,
                },
                (Form::Cross, Reg::D(_)) => unreachable!("only address values are parked"),
                // The condition codes live here ([`Keep`]).
                (Form::Slot, Reg::D(_)) if cc_in[j] => Insn::MovemOne {
                    src: slot.clone(),
                    dst: Ea::Reg(t),
                },
                (Form::Slot, Reg::D(_)) => Insn::Move {
                    size: Size::L,
                    src: slot.clone(),
                    dst: Ea::Reg(t),
                },
                (Form::Slot, Reg::A(n)) => Insn::Movea {
                    size: Size::L,
                    src: slot.clone(),
                    dst: n,
                },
            };
            out.push((Tag::Spill(k), reload));
        }
        out.push((*tag, to_t(insn)));
        if d && *form == Form::Slot && cc_out[j] && retest(insn, v).is_none() {
            // The condition codes live on ([`Keep`]).
            out.push((
                Tag::Spill(k),
                Insn::MovemOne {
                    src: Ea::Reg(t),
                    dst: slot.clone(),
                },
            ));
        } else if d && matches!(form, Form::Slot | Form::Cross) {
            out.push((
                Tag::Spill(k),
                Insn::Move {
                    size: Size::L,
                    src: Ea::Reg(t),
                    dst: park.map_or(slot.clone(), Ea::Reg),
                },
            ));
            if cc_out[j] {
                let size = retest(insn, v).expect("checked by `spill_form`");
                out.push((
                    Tag::Spill(k),
                    Insn::Tst {
                        size,
                        dst: Ea::Reg(t),
                    },
                ));
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::insn::RegNo;
    use crate::insn::Cond;
    use crate::regs::VBASE;

    fn vd(k: RegNo) -> Reg {
        Reg::D(VBASE + k)
    }
    fn va(k: RegNo) -> Reg {
        Reg::A(VBASE + k)
    }
    fn an(r: Reg) -> RegNo {
        match r {
            Reg::A(n) => n,
            Reg::D(_) => unreachable!(),
        }
    }
    fn jsr() -> Insn {
        Insn::Jsr(Ea::AbsL("X".into(), 0))
    }
    fn lea(d: i32, r: Reg) -> Insn {
        Insn::Lea {
            src: Ea::Disp(d, 5),
            dst: an(r),
        }
    }
    fn ld(d: i32, r: Reg) -> Insn {
        Insn::Move {
            size: Size::L,
            src: Ea::Disp(d, 5),
            dst: Ea::Reg(r),
        }
    }
    /// `move.l rd,(ra)`.
    fn st(rd: Reg, ra: Reg) -> Insn {
        Insn::Move {
            size: Size::L,
            src: Ea::Reg(rd),
            dst: Ea::Ind(an(ra)),
        }
    }
    fn clr_through(ra: Reg) -> Insn {
        Insn::Clr {
            size: Size::L,
            dst: Ea::Ind(an(ra)),
        }
    }
    fn text(insns: &[Insn]) -> Vec<String> {
        insns.iter().map(|i| i.to_string()).collect()
    }
    /// The spliced body.
    fn spliced(s: &Spilled) -> Vec<String> {
        let mut out = Vec::new();
        for (k, i) in s.insns.iter().enumerate() {
            out.extend(text(&s.before[k]));
            out.push(i.to_string());
            out.extend(text(&s.after[k]));
        }
        out
    }
    fn physical(s: &Spilled) -> bool {
        s.insns
            .iter()
            .chain(s.before.iter().flatten())
            .chain(s.after.iter().flatten())
            .all(|i| {
                let a = access(i);
                a.uses.iter().chain(a.defs.iter()).all(|r| !is_virtual(*r))
            })
    }

    /// Seven data values and six address values live across a call: the
    /// address values do not all fit A2-A4 and the data registers are
    /// full, so some go to frame slots (`movea.l` reloads, `move.l`
    /// stores), and data values too.
    #[test]
    fn address_and_data_values_to_slots() {
        let mut body = Vec::new();
        for k in 0..7 {
            body.push(ld(4 * k as i32, vd(k)));
        }
        for k in 0..6 {
            body.push(lea(100 + 4 * k as i32, va(k)));
        }
        body.push(jsr());
        for k in 0..6 {
            body.push(st(vd(k), va(k)));
        }
        body.push(st(vd(6), va(0)));
        let s = allocate_spilling(&body, &[], &[], 8, &[]).unwrap();
        assert!(physical(&s));
        assert!(s.bytes >= 8 && s.bytes % 4 == 0);
        let t = spliced(&s);
        assert!(
            t.iter()
                .any(|l| l.starts_with("movea.l\t(-") && l.contains(",%fp),%a")),
            "{t:?}"
        );
        assert!(
            t.iter()
                .any(|l| l.starts_with("move.l\t%a") && l.ends_with(",%fp)")),
            "{t:?}"
        );
        // The first slot is just below the 8 bytes given.
        assert!(t.iter().any(|l| l.contains("(-0xc,%fp)")), "{t:?}");
        assert!(t.iter().all(|l| !l.contains("(-8,%fp)")), "{t:?}");
    }

    /// A step by a constant is done in the value's own place: its data
    /// register or its slot; not where the flags are live for an address.
    #[test]
    fn steps_in_place() {
        let slot = Ea::Disp(-12, 6);
        let addq = |size, r| Insn::Addq { size, value: 4, dst: Ea::Reg(r) };
        let at = |i: &Insn, r, h: &Ea, cc| step_home(i, r, h, cc).map(|i| i.to_string());
        let step = addq(Size::L, va(0));
        assert_eq!(at(&step, va(0), &slot, false).unwrap(), "addq.l\t#4,(-0xc,%fp)");
        assert_eq!(at(&step, va(0), &Ea::Reg(Reg::D(5)), false).unwrap(), "addq.l\t#4,%d5");
        assert_eq!(at(&step, va(0), &slot, true), None);
        assert_eq!(at(&step, va(1), &slot, false), None);
        let word = addq(Size::W, vd(0));
        assert_eq!(at(&word, vd(0), &slot, true).unwrap(), "addq.w\t#4,(-0xa,%fp)");
        let Reg::A(n) = va(0) else { unreachable!() };
        let lea = |k, m| Insn::Lea { src: Ea::Disp(k, m), dst: n };
        assert_eq!(at(&lea(12, n), va(0), &slot, false).unwrap(), "addi.l\t#0xc,(-0xc,%fp)");
        assert_eq!(at(&lea(-12, n), va(0), &slot, false).unwrap(), "subi.l\t#0xc,(-0xc,%fp)");
        assert_eq!(at(&lea(12, n + 1), va(0), &slot, false), None);
    }

    /// Four address values across a call with the data registers free:
    /// one is parked in a data register.
    #[test]
    fn address_value_parked_in_a_data_register() {
        let mut body = Vec::new();
        for k in 0..4 {
            body.push(lea(4 * k as i32, va(k)));
        }
        body.push(jsr());
        for k in 0..4 {
            body.push(clr_through(va(k)));
        }
        let s = allocate_spilling(&body, &[], &[], 0, &[]).unwrap();
        assert!(physical(&s));
        assert_eq!(s.bytes, 0);
        let t = spliced(&s);
        assert!(
            t.iter()
                .any(|l| l.starts_with("move.l\t%a") && l.contains(",%d")),
            "{t:?}"
        );
        assert!(t.iter().any(|l| l.starts_with("movea.l\t%d")), "{t:?}");
    }

    /// Address parameters live across a call: parked in data registers,
    /// each load straight into its register, no spill slot; loaded again
    /// from their slots where no data register looks free; to a parked
    /// value too where the body writes the slot.
    #[test]
    fn address_parameters_parked_or_loaded_again() {
        let mut body = Vec::new();
        for k in 0..4 as RegNo {
            body.push(Insn::Movea {
                size: Size::L,
                src: Ea::Disp(8 + 4 * k as i32, 6),
                dst: an(va(k)),
            });
        }
        body.push(jsr());
        for k in 0..4 {
            body.push(clr_through(va(k)));
        }
        let s = allocate_spilling(&body, &[], &[], 0, &[8, 12, 16, 20]).unwrap();
        assert!(physical(&s));
        assert_eq!(s.bytes, 0);
        let t = spliced(&s);
        assert!(
            t.iter()
                .any(|l| l.starts_with("move.l\t(") && l.contains(",%fp),%d")),
            "{t:?}"
        );
        assert!(t.iter().any(|l| l.starts_with("movea.l\t%d")), "{t:?}");
        let mut body2 = body.clone();
        body2.push(Insn::Clr {
            size: Size::L,
            dst: Ea::Disp(8, 6),
        });
        let live = liveness(&body2, &[], &[]);
        let (ci, co) = cc_live(&body2);
        assert_eq!(
            spill_form(&body2, va(0), &ci, &co, &live, &[8]),
            Some(Form::Cross)
        );
        assert_eq!(
            spill_form(&body2, va(1), &ci, &co, &live, &[12]),
            Some(Form::Cross)
        );
        // All eight data registers taken over its range: loaded again.
        let mut full = vec![body[1].clone()];
        for k in 0..8 as RegNo {
            full.push(Insn::Moveq {
                value: 0,
                dst: match vd(k) {
                    Reg::D(n) => n,
                    Reg::A(_) => unreachable!(),
                },
            });
        }
        full.push(clr_through(va(1)));
        for k in 0..8 as RegNo {
            full.push(Insn::Tst {
                size: Size::L,
                dst: Ea::Reg(vd(k)),
            });
        }
        let live = liveness(&full, &[], &[]);
        let (ci, co) = cc_live(&full);
        assert_eq!(
            spill_form(&full, va(1), &ci, &co, &live, &[12]),
            Some(Form::Remat(body[1].clone()))
        );
    }

    /// An address pushed whole or compared with `nil` is taken from where it
    /// is kept, without a reload (VTOC_$ALLOCATE 0xE3890A `move.l
    /// (16,A6),-(SP)`; bead domain-pascal-gsy6).
    #[test]
    fn address_pushed_and_tested_from_its_place() {
        let Reg::A(n) = va(0) else { unreachable!() };
        let load = Insn::Movea {
            size: Size::L,
            src: Ea::Disp(0x10, 6),
            dst: n,
        };
        let push = Insn::Pea(Ea::Ind(n));
        let code: Vec<(Tag, Insn)> = vec![load.clone(), Insn::CmpaZero(n), push]
            .into_iter()
            .enumerate()
            .map(|(k, i)| (Tag::Orig(k), i))
            .collect();
        let body: Vec<Insn> = code.iter().map(|(_, i)| i.clone()).collect();
        for (form, at) in [(Form::Remat(load), "(0x10,%fp)"), (Form::Slot, "(-4,%fp)")] {
            let mut next = Fresh::new(&body);
            let out = spill(&code, va(0), &form, -4, &mut next, &mut BTreeSet::new()).unwrap();
            let t: Vec<String> = out.iter().map(|(_, i)| i.to_string()).collect();
            let n = t.len();
            assert_eq!(
                t[n - 2..],
                [format!("tst.l\t{at}"), format!("move.l\t{at},-(%sp)")]
            );
        }
    }

    /// A word write that an earlier write of the value reaches (around a
    /// loop) is preceded by a reload of the slot.
    #[test]
    fn partial_write_after_a_write_reloads() {
        let w = |src: Ea| Insn::Move {
            size: Size::W,
            src,
            dst: Ea::Reg(vd(0)),
        };
        let body = vec![
            Insn::Label(1),
            w(Ea::Disp(8, 6)),
            jsr(),
            Insn::Move {
                size: Size::L,
                src: Ea::Reg(vd(0)),
                dst: Ea::Disp(-2, 5),
            },
            Insn::Branch {
                cond: Cond::Ne,
                label: 1,
                short: true,
                back: true,
            },
        ];
        let code: Vec<(Tag, Insn)> = body
            .iter()
            .cloned()
            .enumerate()
            .map(|(k, i)| (Tag::Orig(k), i))
            .collect();
        let mut next = Fresh::new(&body);
        let mut temps = BTreeSet::new();
        let out = spill(&code, vd(0), &Form::Slot, -4, &mut next, &mut temps).unwrap();
        let t: Vec<String> = out.iter().map(|(_, i)| i.to_string()).collect();
        let k = t
            .iter()
            .position(|l| l.starts_with("move.w\t(8,%fp)"))
            .unwrap();
        assert!(t[k - 1].starts_with("move.l\t(-4,%fp),%d"), "{t:?}");
    }

    /// The condition codes: a store after a `move` whose flags a branch
    /// reads is followed by a `tst`; an address value written where the
    /// flags are live, and a `dbf` counter, are not spilled.
    #[test]
    fn condition_codes_kept() {
        let body = vec![
            Insn::Moveq {
                value: 3,
                dst: VBASE + 1,
            },
            Insn::Move {
                size: Size::W,
                src: Ea::Disp(8, 6),
                dst: Ea::Reg(vd(0)),
            },
            Insn::Movea {
                size: Size::L,
                src: Ea::Disp(10, 6),
                dst: an(va(0)),
            },
            Insn::Branch {
                cond: Cond::Mi,
                label: 1,
                short: true,
                back: false,
            },
            st(vd(0), va(0)),
            Insn::Label(1),
            Insn::Dbf {
                reg: VBASE + 1,
                label: 1,
                until: None,
            },
        ];
        let live = liveness(&body, &[], &[]);
        let (ci, co) = cc_live(&body);
        assert_eq!(spill_form(&body, va(0), &ci, &co, &live, &[]), None);
        assert_eq!(spill_form(&body, vd(1), &ci, &co, &live, &[]), None);
        assert_eq!(
            spill_form(&body, vd(0), &ci, &co, &live, &[]),
            Some(Form::Slot)
        );
        let code: Vec<(Tag, Insn)> = body
            .iter()
            .cloned()
            .enumerate()
            .map(|(k, i)| (Tag::Orig(k), i))
            .collect();
        let mut next = Fresh::new(&body);
        let mut temps = BTreeSet::new();
        let out = spill(&code, vd(0), &Form::Slot, -4, &mut next, &mut temps).unwrap();
        let t: Vec<String> = out.iter().map(|(_, i)| i.to_string()).collect();
        let k = t
            .iter()
            .position(|l| l.starts_with("move.w\t(8,%fp)"))
            .unwrap();
        // A word write that no earlier write reaches: no reload first;
        // stored whole, the flags set again.
        assert!(!t[k - 1].contains("(-4,%fp)"), "{t:?}");
        assert!(
            t[k + 1].starts_with("move.l\t%d") && t[k + 1].ends_with(",(-4,%fp)"),
            "{t:?}"
        );
        assert!(t[k + 2].starts_with("tst.w\t%d"), "{t:?}");
    }

    /// A `dbf` counter live across a call of an options(nosave) routine,
    /// which writes every register (bead domain-pascal-7c4j): it goes to
    /// a slot, its `dbf` becomes `subq.w #1,(d+2,A6); bcc` back.
    #[test]
    fn dbf_counter_across_nosave_call() {
        let _n = crate::regs::NosaveScope::enter(&["X".to_string()]);
        let body = vec![
            Insn::Moveq {
                value: 3,
                dst: VBASE,
            },
            Insn::Label(1),
            jsr(),
            Insn::Dbf {
                reg: VBASE,
                label: 1,
                until: None,
            },
        ];
        let s = allocate_spilling(&body, &[], &[], 8, &[]).unwrap();
        assert!(physical(&s));
        assert_eq!(s.bytes, 4);
        assert_eq!(
            spliced(&s),
            [
                "moveq\t#3,%d0",
                "move.l\t%d0,(-0xc,%fp)",
                "1:",
                "jsr\t(X).l",
                "subq.w\t#1,(-0xa,%fp)",
                "bcc.s\t1b",
            ]
        );
    }
}
