//! The register-contents cache (register model F1, F2,
//! `docs/register-model.md`; epic domain-pascal-suii).
//!
//! After an assignment stores a register into a variable, the image reads
//! that register for the variable at 88% of later uses of every kind
//! (SAU2 305 / 42: pushes 83 / 4, operands 43 / 0, stores elsewhere 67 /
//! 3, compares 44 / 11), until something ends it.  It is opportunistic:
//! the allocator does not keep the register for it, and a value that takes
//! the register in between ends it (PROC1_$CREATE_P 0xE151A0: D0 stored
//! to `(-4,A6)`, then a `case` selector computed in D0, then `move.l
//! (-4,A6),-(SP)` twice).  So this runs on the allocated body, physical
//! registers, in the instructions' order:
//!
//! - an entry "register R holds the `size` bytes at location L" is made by
//!   `move.<size> R,M` (not into a volatile object), or by a load into a
//!   data register, `move.<size> M,Dn`: a loaded value is read from its
//!   data register as a stored one is (SAU2: as an operand 48 / 0, stored
//!   elsewhere 45 / 3, into another data register 35 / 5), while a pointer
//!   loaded into an address register is loaded again (6 / 84; 12.4 R8).
//!   L is M, or, for M
//!   through an address register that a `movea.l` loaded from a variable
//!   V and that has not changed since, "V's pointer + d", so that the
//!   entry outlives the base register (`p^.f := x; ...; y := p^.f` with
//!   `p` loaded again);
//! - it ends at a write of R, a write of a register M's address uses
//!   (when L is not named by V), a memory write that may overlap L or V
//!   (below), a label some branch to which comes from before the entry or
//!   from after the label (R7's rule; F4), the instruction after an
//!   unconditional transfer, a call (a stored local is pushed from its
//!   slot after one 38 times, from a callee-saved register 10: 12.5), and
//!   `Words`/`Encoded` instructions;
//! - while it lives, a read of L at its size is a read of R, where the
//!   instruction takes a register there (`tst`, `cmpi` and the logical
//!   operations only a data register; a push from an address register is
//!   `pea (An)`, codegen-patterns 1.5), but for a `tst` right after the
//!   store, which stays on memory (codegen-patterns 7.1);
//! - a load into the register that holds the value already is dropped,
//!   and so is a register load made dead by the rewrite (the base of the
//!   operand: `movea.l (-4,A6),A0` before `move.l (A0),-(SP)`).
//!
//! A push of a local stored by an earlier statement is also formed at
//! selection (`Selector::forwarded`): there the original keeps the
//! register (`docs/register-model.md`, "Step 3, F1").
//!
//! Overlap: a frame write ends the frame locations it overlaps (all of
//! them at a run-time index); a write of the unit's data (`(d,A5)`) the
//! unit locations it overlaps and every location through a pointer; a
//! write through a pointer the locations through the same pointer
//! variable at overlapping offsets, through any other pointer, the unit
//! and absolute ones, and the frame ones once a frame address is taken.

use std::collections::HashMap;

use crate::insn::{AluOp, Cond, Ea, Insn, Reg, RegNo, Size};
use crate::regs::{access, liveness, RegKey};

const FP: RegNo = 6;
const A5: RegNo = 5;
const SP: RegNo = 7;

/// What a plain memory operand is rooted at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Root {
    Frame,
    Unit,
    Abs,
    Ptr(RegNo),
}

/// A plain memory operand at an exact offset.
fn root(ea: &Ea) -> Option<(Root, i32)> {
    match ea {
        Ea::Disp(d, FP) => Some((Root::Frame, *d)),
        Ea::Ind(FP) => Some((Root::Frame, 0)),
        Ea::Disp(d, A5) => Some((Root::Unit, *d)),
        Ea::Ind(A5) => Some((Root::Unit, 0)),
        Ea::Disp(d, a) if *a != SP => Some((Root::Ptr(*a), *d)),
        Ea::Ind(a) if *a != SP => Some((Root::Ptr(*a), 0)),
        Ea::AbsL(_, d) => Some((Root::Abs, *d)),
        Ea::AbsW(d) => Some((Root::Abs, *d)),
        _ => None,
    }
}

/// A location: a plain operand that does not go through a pointer
/// register, or a field through the pointer a variable holds.
#[derive(Clone, PartialEq, Eq, Debug)]
enum Loc {
    Plain(Ea),
    Field(Ea, i32),
}

fn bytes(s: Size) -> i32 {
    match s {
        Size::B => 1,
        Size::W => 2,
        Size::L => 4,
    }
}

/// The memory operand an instruction writes and its size, if any.
fn mem_write(i: &Insn) -> Option<(&Ea, Size)> {
    let (dst, size) = match i {
        Insn::Move { dst, size, .. }
        | Insn::Clr { dst, size }
        | Insn::Unary { dst, size, .. }
        | Insn::Addq { dst, size, .. }
        | Insn::Subq { dst, size, .. }
        | Insn::AluImm { dst, size, .. }
        | Insn::AluToMem { dst, size, .. } => (dst, *size),
        Insn::Scc { dst, .. } => (dst, Size::B),
        Insn::BitImm { dst, .. } | Insn::Bit { dst, .. } => (dst, Size::L),
        _ => return None,
    };
    (!matches!(dst, Ea::Reg(_))).then_some((dst, size))
}

/// The registers an operand's address uses (`8 + n` for Dn).
fn addr_regs(ea: &Ea) -> Vec<RegNo> {
    match ea {
        Ea::Ind(a) | Ea::Disp(_, a) | Ea::PostInc(a) | Ea::PreDec(a) => vec![*a],
        Ea::Idx(_, a, x, _) | Ea::Idx2(_, a, x, _, _) => vec![*a, 8 + *x],
        _ => Vec::new(),
    }
}

fn reg_code(r: Reg) -> RegNo {
    match r {
        Reg::A(a) => a,
        Reg::D(d) => 8 + d,
    }
}

/// Whether a write of `wb` bytes at `w` may change the `eb` bytes at `e`.
fn may_overlap(w: &Loc, wb: i32, e: &Loc, eb: i32, frame_escaped: bool) -> bool {
    let over = |wo: i32, eo: i32| wo < eo + eb && eo < wo + wb;
    match (w, e) {
        (Loc::Field(wv, wo), Loc::Field(ev, eo)) => wv != ev || over(*wo, *eo),
        (Loc::Field(..), Loc::Plain(ea)) => match root(ea) {
            Some((Root::Frame, _)) => frame_escaped,
            _ => true,
        },
        (Loc::Plain(wa), Loc::Field(..)) => match root(wa) {
            Some((Root::Frame, _)) => false,
            Some(_) => true,
            None => match wa {
                Ea::PreDec(SP) => false,
                Ea::Idx(_, FP, ..) | Ea::Idx2(_, FP, ..) => false,
                _ => true,
            },
        },
        (Loc::Plain(wa), Loc::Plain(ea)) => {
            let Some((er, eo)) = root(ea) else {
                return true;
            };
            match root(wa) {
                Some((Root::Frame, wo)) => er == Root::Frame && over(wo, eo),
                Some((Root::Unit, wo)) => match er {
                    Root::Unit => over(wo, eo),
                    Root::Ptr(_) => true,
                    _ => false,
                },
                Some((Root::Abs, wo)) => match er {
                    Root::Abs => match (wa, ea) {
                        // Distinct symbols are distinct objects.
                        (Ea::AbsL(a, _), Ea::AbsL(b, _)) => a == b && over(wo, eo),
                        _ => over(wo, eo),
                    },
                    Root::Ptr(_) => true,
                    _ => false,
                },
                Some((Root::Ptr(a), wo)) => match er {
                    Root::Ptr(b) if a == b => over(wo, eo),
                    Root::Frame => frame_escaped,
                    _ => true,
                },
                None => match wa {
                    Ea::PreDec(SP) => false,
                    Ea::Idx(_, FP, ..) | Ea::Idx2(_, FP, ..) => er == Root::Frame,
                    Ea::Idx(_, A5, ..) | Ea::Idx2(_, A5, ..) => {
                        matches!(er, Root::Unit | Root::Ptr(_))
                    }
                    _ => er != Root::Frame || frame_escaped,
                },
            }
        }
    }
}

struct Entry {
    loc: Loc,
    size: Size,
    reg: Reg,
    at: usize,
    /// Made by a store, not by a load.
    stored: bool,
}

/// The cache's state over the instructions walked so far.
struct State {
    entries: Vec<Entry>,
    /// The variable each address register was last loaded from with
    /// `movea.l`, while neither changed.
    base: HashMap<RegNo, Ea>,
}

impl State {
    fn loc(&self, ea: &Ea) -> Option<Loc> {
        let (r, d) = root(ea)?;
        Some(match r {
            Root::Ptr(a) => match self.base.get(&a) {
                Some(v) => Loc::Field(v.clone(), d),
                None => Loc::Plain(ea.clone()),
            },
            _ => Loc::Plain(ea.clone()),
        })
    }

    fn clear(&mut self) {
        self.entries.clear();
        self.base.clear();
    }
}

/// Whether instruction `k` comes right after the store of a live entry,
/// only loads of address registers between.
fn right_after_store(out: &[Insn], st: &State, k: usize) -> bool {
    st.entries.iter().any(|e| {
        e.stored
            && e.at < k
            && out[e.at + 1..k]
                .iter()
                .all(|i| matches!(i, Insn::Movea { src, .. } if root(src).is_some()))
    })
}

/// A longword of the frame tested against 0 and read again by the block
/// the branch falls into, as a store's source or a compare's operand, is
/// loaded into a data register instead of tested in memory, and the cache
/// takes the later read from it: `if status.all <> 0 then status_ret :=
/// status`, NAME_$OLD_ADD_ENTRY 0xE56734 `move.l (-56,A6),D0; beq.s;
/// move.l D0,(A3)`.  SAU2 stores 28 to 1 (0xE662CA), compares 10 to 3
/// (0xE0FECA; 0xE5D546); a push, a `pea` of it and a `movea.l` from it
/// leave the test on memory, 152 to 0 (codegen-patterns 7.1; bead
/// domain-pascal-vzjn).  Before a compare with a constant a word, and an
/// object elsewhere, too (`if x = 0 then .. else if x = k`:
/// MST_$LOOKUP_OBJECT 0xE43DC4 `move.l (A2),D0; beq.s; cmpi.l
/// #0x230001,D0; bne.s`; through a pointer none is tested in memory).
/// Also where the fall-through starts with a load of the object for a
/// compare with another value, `(x <> 0) and (x <= y)`: AREA_$GROW
/// 0xE08BFA `move.w (10,A6),D0; beq.s; cmp.w (1506,A5),D0`, words and
/// bytes 20 to 0, longwords 5 to 2 (0xE0DE50, 0xE449CA; bead
/// domain-pascal-3mbm).
/// Only where the load's register, D0 or D1 is free.
pub fn load_tested(out: &mut [Insn], exit: &[Reg], volatile: &[usize]) {
    let mut live = None;
    for k in 0..out.len() {
        let Insn::Tst {
            size: s,
            dst: m,
        } = &out[k]
        else {
            continue;
        };
        let Some((at, _)) = root(m) else { continue };
        if !matches!(out.get(k + 1), Some(Insn::Branch { cond, .. }) if *cond != Cond::T)
            || volatile.contains(&k)
        {
            continue;
        }
        let Some(u) = (k + 2..out.len()).find(|&j| {
            !matches!(&out[j], Insn::Movea { src, dst, .. } if src != m && !addr_regs(m).contains(&reg_code(Reg::A(*dst))))
        }) else {
            continue;
        };
        let read = match &out[u] {
            Insn::Move { size: Size::L, src, dst } => {
                *s == Size::L && at == Root::Frame && src == m && !matches!(dst, Ea::PreDec(SP) | Ea::Reg(_))
            }
            Insn::Cmpi { size, dst, .. } => size == s && *s != Size::B && dst == m,
            // Loaded for a compare with another value.
            Insn::Move {
                size,
                src,
                dst: Ea::Reg(Reg::D(r)),
            } => {
                u == k + 2
                    && size == s
                    && src == m
                    && matches!(&out.get(u + 1), Some(Insn::Cmp { size, src, dst })
                        if size == s && (dst == r || *src == Ea::Reg(Reg::D(*r))))
            }
            _ => false,
        };
        if !read || volatile.contains(&u) {
            continue;
        }
        let (size, m) = (*s, m.clone());
        let live: &Vec<_> = live.get_or_insert_with(|| liveness(out, exit, &[]));
        // The load's own register before D0 and D1.
        let own = match &out[u] {
            Insn::Move { dst: Ea::Reg(r), .. } => Some(*r),
            _ => None,
        };
        let free = own.into_iter().chain([Reg::D(0), Reg::D(1)]).find(|&r| {
            !live[k].contains(&RegKey(r))
                && !(k + 2..=u).any(|j| {
                    Some(r) != own && {
                        let a = access(&out[j]);
                        a.uses.contains(&r) || a.defs.contains(&r)
                    }
                })
        });
        if let Some(r) = free {
            out[k] = Insn::Move {
                size,
                src: m,
                dst: Ea::Reg(r),
            };
        }
    }
}

/// An integer in memory compared with a constant and, where the branch
/// falls through, with another is loaded once for both: `if (x = 1) or (x
/// = 3)`, NAME_$OLD_DELETE_ENTRYU 0xE56B44 `move.w (-200,A6),D0; cmpi.w
/// #1,D0; beq; cmpi.w #3,D0; bne`.  SAU2's compiled code loads at 88 such
/// pairs, 77 of them into D0 or D1, and compares memory twice at two
/// (0xE031BC, 0xE6668E; cause unknown).  Not where a label lies between
/// the compares (0xE05B14, 0xE408B2).  Only where D0 or D1 is free
/// (codegen-patterns 7.1; bead domain-pascal-es1u).
/// Returns the indices the loads were inserted at, ascending, as they are
/// in the new list.
pub fn load_compared(out: &mut Vec<Insn>, exit: &[Reg], volatile: &[usize]) -> Vec<usize> {
    let mut at: Vec<(usize, Insn)> = Vec::new();
    let mut live = None;
    let mut done = 0;
    for k in 0..out.len() {
        if k < done {
            continue;
        }
        let Insn::Cmpi { size, dst: m, .. } = &out[k] else {
            continue;
        };
        if root(m).is_none() || volatile.contains(&k) {
            continue;
        }
        // The compares of `m` along the fall-through, each by its branch.
        let mut last = k;
        while matches!(out.get(last + 1), Some(Insn::Branch { cond, .. }) if *cond != Cond::T)
            && matches!(out.get(last + 2), Some(Insn::Cmpi { size: z, dst, .. }) if z == size && dst == m)
            && !volatile.contains(&(last + 2))
        {
            last += 2;
        }
        if last == k {
            continue;
        }
        let live: &Vec<_> = live.get_or_insert_with(|| liveness(out, exit, &[]));
        let free = [Reg::D(0), Reg::D(1)]
            .into_iter()
            .find(|&r| !(k..=last).any(|j| live[j].contains(&RegKey(r))));
        done = last + 1;
        if let Some(r) = free {
            at.push((
                k,
                Insn::Move {
                    size: *size,
                    src: m.clone(),
                    dst: Ea::Reg(r),
                },
            ));
        }
    }
    let mut new = Vec::new();
    for (n, (k, load)) in at.into_iter().enumerate() {
        let k = k + n;
        let Insn::Move { src, dst, .. } = load.clone() else {
            unreachable!()
        };
        let mut j = k;
        while let Some(Insn::Cmpi { dst: d, .. }) = out.get_mut(j) {
            if *d != src {
                break;
            }
            *d = dst.clone();
            j += 2;
        }
        out.insert(k, load);
        new.push(k);
    }
    new
}

/// Rewrite the reads `out` can take from registers stores left holding
/// them, and return the indices of the loads that made dead (to drop).
/// `skip`: instructions already dropped; `volatile`: instructions that
/// reference volatile objects (never rewritten, never entries); `exit`:
/// the registers live at the end.
pub fn store_cache(
    out: &mut [Insn],
    exit: &[Reg],
    volatile: &[usize],
    skip: &[usize],
    pic: bool,
) -> Vec<usize> {
    let frame_escaped = out.iter().any(|i| {
        matches!(
            i,
            Insn::Pea(Ea::Disp(_, FP) | Ea::Ind(FP) | Ea::Idx(_, FP, ..))
                | Insn::Lea {
                    src: Ea::Disp(_, FP) | Ea::Ind(FP) | Ea::Idx(_, FP, ..),
                    ..
                }
        )
    });
    // The branches into each label, by index.
    let mut sources: HashMap<u32, Vec<usize>> = HashMap::new();
    for (k, i) in out.iter().enumerate() {
        match i {
            Insn::Branch { label, .. } | Insn::Dbf { label, .. } | Insn::DbfFwd { label, .. } => {
                sources.entry(*label).or_default().push(k)
            }
            Insn::TableJump { targets, .. } => {
                for t in targets {
                    sources.entry(*t).or_default().push(k);
                }
            }
            Insn::TableEntry { target, .. } => sources.entry(*target).or_default().push(k),
            _ => {}
        }
    }
    let before = liveness(out, exit, &[]);
    let mut rewritten = false;
    let mut st = State {
        entries: Vec::new(),
        base: HashMap::new(),
    };
    let mut prev_transfer = false;
    let mut self_loads: Vec<usize> = Vec::new();
    // A position-independent unit's cells held in address registers: a
    // cell's value never changes, and the image keeps it in A0/A1 across
    // statements until a call (Reported by ../source: db run 5a, get_a7
    // 0x19906, 0x1992E, 0x19956; display_registers 0x19438, 0x19470;
    // set_machine_id A1 from 0x1A394), where a kernel pointer is loaded
    // again.  Address register -> the cell's offset below A5.
    let mut cells: HashMap<RegNo, i32> = HashMap::new();
    // The cells held where each forward branch leaves, by its target: a
    // label keeps what every path into it agrees on (db's display_registers
    // 0x1949E, `pea (92,A0)` in the `else` part from the test's A0).
    let mut cell_snaps: HashMap<u32, HashMap<RegNo, i32>> = HashMap::new();
    let meet = |a: &HashMap<RegNo, i32>, b: &HashMap<RegNo, i32>| -> HashMap<RegNo, i32> {
        a.iter().filter(|(r, o)| b.get(r) == Some(o)).map(|(r, o)| (*r, *o)).collect()
    };
    for k in 0..out.len() {
        if skip.contains(&k) {
            continue;
        }
        let fallthrough = !prev_transfer;
        if prev_transfer {
            st.clear();
            if !matches!(out[k], Insn::Label(_)) {
                cells.clear();
            }
        }
        prev_transfer = matches!(
            out[k],
            Insn::Branch { cond: Cond::T, .. } | Insn::Jmp(_) | Insn::Rts | Insn::TableJump { .. }
        );
        if pic {
            match &out[k] {
                Insn::Label(l) => {
                    let forward = sources.get(l).is_none_or(|src| src.iter().all(|&b| b < k));
                    let snap = cell_snaps.remove(l);
                    cells = match (forward, fallthrough, snap) {
                        (false, ..) => HashMap::new(),
                        (true, true, Some(sn)) => meet(&cells, &sn),
                        (true, true, None) => cells,
                        (true, false, Some(sn)) => sn,
                        (true, false, None) => HashMap::new(),
                    };
                }
                Insn::Branch { label, .. } | Insn::DbfFwd { label, .. } => {
                    let sn = match cell_snaps.get(label) {
                        Some(prev) => meet(prev, &cells),
                        None => cells.clone(),
                    };
                    cell_snaps.insert(*label, sn);
                }
                // A `case` table's targets: nothing known there.
                Insn::TableJump { targets, .. } => {
                    for t in targets {
                        cell_snaps.insert(*t, HashMap::new());
                    }
                    cells.clear();
                }
                Insn::TableEntry { target, .. } => {
                    cell_snaps.insert(*target, HashMap::new());
                }
                Insn::Jmp(_) | Insn::Rts => cells.clear(),
                Insn::Jsr(_) | Insn::Bsr { .. } => cells.clear(),
                Insn::Movea {
                    size: Size::L,
                    src: Ea::Disp(d, A5),
                    dst,
                } if *d < 0 => {
                    if cells.get(dst) == Some(d)
                        && !matches!(
                            out.get(k + 1),
                            Some(Insn::Branch { .. } | Insn::Scc { .. } | Insn::Dbf { .. })
                        )
                    {
                        self_loads.push(k);
                        rewritten = true;
                        continue;
                    }
                    let (d, dst) = (*d, *dst);
                    cells.retain(|_, o| *o != d);
                    cells.insert(dst, d);
                }
                other => {
                    for r in access(other).defs {
                        if let Reg::A(a) = r {
                            cells.remove(&a);
                        }
                    }
                }
            }
        }
        if let Insn::Label(l) = out[k] {
            if let Some(src) = sources.get(&l) {
                st.entries.retain(|e| !src.iter().any(|&s| s < e.at || s > k));
                // Which register holds which pointer is not tracked across
                // joins.
                st.base.clear();
            }
            continue;
        }
        if matches!(out[k], Insn::Words(_) | Insn::NosaveWrites | Insn::MovemOne { .. } | Insn::Encoded { .. }) {
            st.clear();
            continue;
        }
        if matches!(out[k], Insn::Jsr(_) | Insn::Bsr { .. }) {
            // A call ends every entry: a stored local is pushed from its
            // slot after a call 38 times, from a callee-saved register 10
            // (codegen-patterns 12.5, "Stored locals pushed from the
            // register").
            st.clear();
            continue;
        }
        let vol = volatile.contains(&k);
        // Reads.
        if !vol && !st.entries.is_empty() {
            let find = |m: &Ea, s: Size, data: bool| -> Option<Reg> {
                let l = st.loc(m)?;
                st.entries
                    .iter()
                    .rev()
                    .find(|e| e.loc == l && e.size == s)
                    .map(|e| e.reg)
                    .filter(|r| !data || matches!(r, Reg::D(_)))
                    .filter(|r| !(s == Size::B && matches!(r, Reg::A(_))))
            };
            let new = match &out[k] {
                // A push from an address register is `pea (An)`, never
                // `move.l An,-(SP)` (codegen-patterns 1.5, "A longword
                // held in an address register": 99 by-value pointer
                // pushes, none by `move.l`); a word or byte one is not
                // taken from an address register.
                Insn::Move {
                    size,
                    src,
                    dst: Ea::PreDec(SP),
                } => find(src, *size, false).and_then(|r| match (r, size) {
                    (Reg::A(a), Size::L) => Some(Insn::Pea(Ea::Ind(a))),
                    (Reg::A(_), _) => None,
                    (r, _) => Some(Insn::Move {
                        size: *size,
                        src: Ea::Reg(r),
                        dst: Ea::PreDec(SP),
                    }),
                }),
                Insn::Move { size, src, dst } => find(src, *size, false).map(|r| Insn::Move {
                    size: *size,
                    src: Ea::Reg(r),
                    dst: dst.clone(),
                }),
                Insn::Movea { size, src, dst } => find(src, *size, false).map(|r| Insn::Movea {
                    size: *size,
                    src: Ea::Reg(r),
                    dst: *dst,
                }),
                // A `tst` right after the store (but for loads of the
                // pointer it goes through) stays on memory: 11 test the
                // memory against 9 the register (codegen-patterns 7.1, "A
                // test right after a store": 0xE0280A `move.w
                // D0,(1042,A0); tst.w (1042,A0)`; SAU9 CT_$CONTROL
                // 0x3C478198 `move.l D0,(A0); movea.l (20,A6),A0; tst.l
                // (A0)`).
                Insn::Tst { size, dst } if !right_after_store(out, &st, k) => {
                    find(dst, *size, true).map(|r| Insn::Tst {
                        size: *size,
                        dst: Ea::Reg(r),
                    })
                }
                Insn::Cmpi { size, imm, dst } => find(dst, *size, true).map(|r| Insn::Cmpi {
                    size: *size,
                    imm: *imm,
                    dst: Ea::Reg(r),
                }),
                Insn::Cmp { size, src, dst } => find(src, *size, false).map(|r| Insn::Cmp {
                    size: *size,
                    src: Ea::Reg(r),
                    dst: *dst,
                }),
                Insn::Cmpa { src, dst } => find(src, Size::L, false).map(|r| Insn::Cmpa {
                    src: Ea::Reg(r),
                    dst: *dst,
                }),
                Insn::Alu { op, size, src, dst } => {
                    let data = !matches!(op, AluOp::Add | AluOp::Sub);
                    find(src, *size, data).map(|r| Insn::Alu {
                        op: *op,
                        size: *size,
                        src: Ea::Reg(r),
                        dst: *dst,
                    })
                }
                _ => None,
            };
            if let Some(n) = new {
                let noop = match &n {
                    Insn::Move {
                        src: Ea::Reg(a),
                        dst: Ea::Reg(b),
                        ..
                    } => a == b,
                    Insn::Movea {
                        src: Ea::Reg(Reg::A(a)),
                        dst,
                        ..
                    } => a == dst,
                    _ => false,
                };
                if !noop {
                    out[k] = n;
                    rewritten = true;
                } else if !matches!(
                    out.get(k + 1),
                    Some(Insn::Branch { .. } | Insn::Scc { .. } | Insn::Dbf { .. })
                ) {
                    // The register holds the value already: the load is
                    // dropped (not where the next instruction reads its
                    // flags).
                    self_loads.push(k);
                    rewritten = true;
                }
            }
        }
        // The location a store writes, before its registers change.
        let written = mem_write(&out[k]).and_then(|(w, ws)| Some((st.loc(w)?, ws, w.clone())));
        let unknown_write = mem_write(&out[k]).is_some() && written.is_none();
        // Writes of registers.
        let acc = access(&out[k]);
        if !acc.defs.is_empty() {
            let defs: Vec<RegNo> = acc.defs.iter().map(|&r| reg_code(r)).collect();
            st.entries.retain(|e| {
                !defs.contains(&reg_code(e.reg))
                    && match &e.loc {
                        Loc::Plain(ea) => !addr_regs(ea).iter().any(|r| defs.contains(r)),
                        Loc::Field(..) => true,
                    }
            });
            for d in &defs {
                st.base.remove(d);
            }
        }
        // Writes of memory.
        if let Some((w, ws, _)) = &written {
            let wb = bytes(*ws);
            st.entries
                .retain(|e| !may_overlap(w, wb, &e.loc, bytes(e.size), frame_escaped));
            // The pointer variables the write may change.
            let gone: Vec<Ea> = st
                .base
                .values()
                .filter(|v| may_overlap(w, wb, &Loc::Plain((*v).clone()), 4, frame_escaped))
                .cloned()
                .collect();
            st.entries
                .retain(|e| !matches!(&e.loc, Loc::Field(v, _) if gone.contains(v)));
            st.base.retain(|_, v| !gone.contains(v));
        } else if unknown_write {
            if let Some((w, _)) = mem_write(&out[k]) {
                let w = Loc::Plain(w.clone());
                st.entries
                    .retain(|e| !may_overlap(&w, 4, &e.loc, bytes(e.size), frame_escaped));
                let gone: Vec<Ea> = st
                    .base
                    .values()
                    .filter(|v| may_overlap(&w, 4, &Loc::Plain((*v).clone()), 4, frame_escaped))
                    .cloned()
                    .collect();
                st.entries
                    .retain(|e| !matches!(&e.loc, Loc::Field(v, _) if gone.contains(v)));
                st.base.retain(|_, v| !gone.contains(v));
            }
        }
        // A pointer register loaded from a variable.
        if let Insn::Movea {
            size: Size::L,
            src,
            dst,
        } = &out[k]
        {
            if !vol {
                if let Some((r, _)) = root(src) {
                    if !matches!(r, Root::Ptr(a) if a == *dst) {
                        if let Some(Loc::Plain(v)) = st.loc(src) {
                            st.base.insert(*dst, v);
                        }
                    }
                }
            }
        }
        // A new entry.
        if !vol {
            if let (
                Insn::Move {
                    size,
                    src: Ea::Reg(r),
                    ..
                },
                Some((l, _, dst)),
            ) = (&out[k], &written)
            {
                if !addr_regs(dst).contains(&reg_code(*r)) {
                    st.entries.push(Entry {
                        loc: l.clone(),
                        size: *size,
                        reg: *r,
                        at: k,
                        stored: true,
                    });
                }
            }
            // A load into a data register (into an address register it is
            // no entry: the image loads a pointer again, 84 against 6).
            if let Insn::Move {
                size,
                src,
                dst: Ea::Reg(r @ Reg::D(_)),
            } = &out[k]
            {
                if root(src).is_some() {
                    if let Some(l) = st.loc(src) {
                        st.entries.push(Entry {
                            loc: l,
                            size: *size,
                            reg: *r,
                            at: k,
                            stored: false,
                        });
                    }
                }
            }
        }
    }
    if !rewritten {
        return Vec::new();
    }
    // The loads the rewrite left dead.
    // Liveness without the dropped self-loads (they define nothing new).
    let kept: Vec<Insn> = out
        .iter()
        .enumerate()
        .map(|(k, i)| {
            if self_loads.contains(&k) {
                Insn::Label(u32::MAX - 1)
            } else {
                i.clone()
            }
        })
        .collect();
    let after = liveness(&kept, exit, &[]);
    let mut dead = self_loads;
    for (k, i) in out.iter().enumerate() {
        if skip.contains(&k) || volatile.contains(&k) || dead.contains(&k) {
            continue;
        }
        let r = match i {
            Insn::Movea { src, dst, .. } if root(src).is_some() => Reg::A(*dst),
            Insn::Move {
                src,
                dst: Ea::Reg(r),
                ..
            } if root(src).is_some() => *r,
            _ => continue,
        };
        let key = RegKey(r);
        if before[k].contains(&key) && !after[k].contains(&key) {
            dead.push(k);
        }
    }
    dead
}
