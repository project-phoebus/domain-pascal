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
//!   Not so under Rev 8.89, which reads it from its register too
//!   ([`fold_copies`]).
//!   L is M, or, for M
//!   through an address register that a `movea.l` loaded from a variable
//!   V and that has not changed since, "V's pointer + d", so that the
//!   entry outlives the base register (`p^.f := x; ...; y := p^.f` with
//!   `p` loaded again);
//! - it ends at a write of R, a write of a register M's address uses
//!   (when L is not named by V), a memory write that may overlap L or V
//!   (below), a label some branch to which comes from before the entry or
//!   from after the label (R7's rule; F4), the instruction after an
//!   unconditional transfer unless it is a label some branch reaches, where
//!   what every branch there agrees on lives on (an `else` part reads what
//!   its test loaded: DIR_$FIX_DIR 0xE53EEC `move.l D0,(A3)` after the
//!   `then` part's call; data registers only, and a `tst` there reads
//!   memory: XNS_IDP_$OPEN 0xE187FA; not a copy loaded into a register
//!   cleared wider for it, [`widened`]; at the next join only with every
//!   branch there still holding it; beads domain-pascal-f7nf8, -se7wk), a call (a stored local is pushed from its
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
use crate::regs::{access, liveness, rename, RegKey};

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
        Insn::Fpu(x) => (x.writes()?, Size::L),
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

#[derive(Clone)]
struct Entry {
    loc: Loc,
    size: Size,
    reg: Reg,
    at: usize,
    /// Made by a store, not by a load.
    stored: bool,
    /// Kept from a branch into the part after an unconditional transfer.
    from_branch: bool,
}

/// The cache's state over the instructions walked so far.
#[derive(Clone, Default)]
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

    /// Whether entry `e` of another path is live here too.
    fn holds(&self, e: &Entry) -> bool {
        self.entries
            .iter()
            .any(|f| f.at == e.at && f.reg == e.reg && f.size == e.size && f.loc == e.loc)
    }

    /// Keep what `o`, the state on another path to the same label, holds
    /// too, made by the same instruction.
    fn meet(&mut self, o: &State) {
        self.entries.retain(|e| o.holds(e));
        self.base.retain(|a, v| o.base.get(a) == Some(v));
    }

    fn clear(&mut self) {
        self.entries.clear();
        self.base.clear();
    }
}

/// Whether `e` was loaded into a register cleared wider for it first (`clr.w
/// D0; ...; move.b (-6,A6),D0` for a set test's `btst D0,D1`): the image
/// does not take such a copy into the part after an unconditional transfer
/// (cc.a88k alias_$ind_for_captured_lvalue compares the byte in memory
/// again, `cmpi.b #14,(-6,A6)`; Reported by domain-c; bead
/// domain-pascal-8l3v6), where it does a plain load (DIR_$FIX_DIR
/// 0xE53EEC).
fn widened(out: &[Insn], e: &Entry) -> bool {
    if e.stored {
        return false;
    }
    for i in out[..e.at].iter().rev() {
        if matches!(i, Insn::Label(_)) {
            return false;
        }
        if access(i).defs.contains(&e.reg) {
            let bytes = |z: Size| match z {
                Size::B => 1,
                Size::W => 2,
                Size::L => 4,
            };
            return matches!(i, Insn::Clr { size, dst: Ea::Reg(r) }
                    if *r == e.reg && bytes(*size) > bytes(e.size))
                || matches!(i, Insn::Moveq { value: 0, dst }
                    if Reg::D(*dst) == e.reg && e.size != Size::L);
        }
    }
    false
}

/// How many bytes after `e` the location `l` is, both rooted at one place.
fn byte_of(e: &Loc, l: &Loc) -> Option<i32> {
    match (e, l) {
        (Loc::Field(v, a), Loc::Field(w, b)) if v == w => Some(b - a),
        (Loc::Plain(Ea::AbsL(x, _)), Loc::Plain(Ea::AbsL(y, _))) if x != y => None,
        (Loc::Plain(x), Loc::Plain(y)) => {
            let ((r, a), (q, b)) = (root(x)?, root(y)?);
            (r == q).then_some(b - a)
        }
        _ => None,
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

/// Two branches on one compare, `if a <= b then if a = b then ..`: Rev 8.89
/// compares once, two registers, and the second branch reads the same
/// flags.  Here the operand in memory goes into a register that is free; [`repeated_compares`] then drops the second compare.
///
/// Verified by a scan (`tmp/lead/twobr.py`): where a branch falls into the
/// compare that came before it, cc.a88k compares once at 33 sites, cc.m68k
/// at 24, 32 and 23 of them two registers (sort_ap_table, cc.a88k 0x26AD22
/// `move.b (28,A1),D1; ..; move.b (28,A0),D0; cmp.b D1,D0; bcs.s; bne.s`),
/// and neither repeats a compare of registers there.  The one compare with
/// memory that comes twice, bin_$advance_to_location 0x222F94 `cmp.l
/// (100,A5),D2; bgt.s; cmp.l (100,A5),D2; bge.s`, follows a loop: its
/// first branch goes back.  Reported by domain-c (calc_ln); bead
/// domain-pascal-w1o09.  Returns the places to which an instruction was
/// added, the branches after them one later.
pub fn load_compared(out: &mut [Insn], exit: &[Reg], volatile: &[usize]) -> Vec<usize> {
    let mut at = Vec::new();
    for k in 0..out.len().saturating_sub(3) {
        if !compared_twice(out, k) || volatile.contains(&k) || volatile.contains(&(k + 2)) {
            continue;
        }
        let Insn::Cmp { size, src, dst } = out[k].clone() else {
            continue;
        };
        if root(&src).is_none() {
            continue;
        }
        let live = liveness(out, exit, &[]);
        // A saved register only where the routine writes it anyway
        // (gen_unwind_$add_scope, cc.a88k 0x7C300, has D4).
        let free = (0..8).find(|&d| {
            d != dst
                && !live[k].contains(&RegKey(Reg::D(d)))
                && (d < 2 || out.iter().any(|i| access(i).defs.contains(&Reg::D(d))))
        });
        let Some(d) = free else { continue };
        out[k + 2] = out[k + 1].clone();
        out[k] = Insn::Move {
            size,
            src,
            dst: Ea::Reg(Reg::D(d)),
        };
        out[k + 1] = Insn::Cmp {
            size,
            src: Ea::Reg(Reg::D(d)),
            dst,
        };
        at.push(k);
    }
    at
}

/// Whether the compare at `k` comes again after the branch that follows
/// it, for another branch.
fn compared_twice(out: &[Insn], k: usize) -> bool {
    let cond = |i: Option<&Insn>, forward: bool| {
        matches!(i, Some(Insn::Branch { cond, back, .. }) if *cond != Cond::T && !(forward && *back))
    };
    matches!(out[k], Insn::Cmp { .. })
        && cond(out.get(k + 1), true)
        && out.get(k + 2) == Some(&out[k])
        && cond(out.get(k + 3), false)
}

/// The second of two compares of the same two registers with only a
/// branch between ([`load_compared`]), to drop.
pub fn repeated_compares(out: &[Insn]) -> Vec<usize> {
    (0..out.len())
        .filter(|&k| {
            matches!(&out[k], Insn::Cmp { src: Ea::Reg(_), .. }) && compared_twice(out, k)
        })
        .map(|k| k + 2)
        .collect()
}

/// Before allocation, Rev 8.89: a value loaded from the same place through
/// the same pointer as an earlier load is that load's value, where nothing
/// between can change it or come in from elsewhere (no store or call;
/// conditional branches pass, and a label after a transfer that one earlier
/// branch reaches has that branch's values).  A load is the move and the
/// mask, shifts and extension that take a field out of it.  The later one
/// is dropped (left as empty [`Insn::Words`]) and its indices returned, its
/// register renamed to the first one's, which the values loaded between
/// then avoid: OPT_VEC_$PROCESS_LOOP, cc.m68k 0x967C0, `movea.l (56,A2),A0;
/// ...; movea.l (48,A2),A1; ...; movea.l (40,A0),A1`;
/// VARN_FROM_FORTRAN_SYMBOL, cc.a88k 0xAA0C6, a nibble compared with 3,
/// then in the `else` part with 5, then stored (domain-c's gap 122, bead
/// domain-pascal-07mtr; docs/register-model.md F2).  Only registers nothing
/// else writes, and nothing `volatile`.  A label a non-local `goto` reaches
/// is followed by an [`Insn::SymLabel`], which keeps nothing.
///
/// `ind`: before Rev 8.89, only a pointer at `(An)`, `movea.l (An),Am` (a
/// pointer passed by reference, or one at the start of what `An` points
/// to), and no label is passed.  In nine SR10.2 images such a pointer is
/// read from its register 337 times past a branch and never loaded again
/// while a register holds it; one at an offset, `(d,An)`, goes either way
/// (/sys/mgrs/dds 0x84B2 `movea.l (A2),A0; btst #0,(1,A0); beq.s; pea
/// (4,A0)`; reported by ../source; bead domain-pascal-5mr5s,
/// codegen-patterns 12.4 R8).
///
/// Also returns the registers renamed, `(dropped load's, first load's)`.
pub fn share_loads(out: &mut [Insn], volatile: &[usize], ind: bool) -> (Vec<usize>, Vec<(Reg, Reg)>) {
    let key = |r: Reg| match r {
        Reg::A(a) => (true, a),
        Reg::D(d) => (false, d),
    };
    let mut defs: HashMap<(bool, RegNo), usize> = HashMap::new();
    let mut branches: HashMap<u32, Vec<usize>> = HashMap::new();
    for (k, i) in out.iter().enumerate() {
        for d in crate::regs::access(i).defs {
            *defs.entry(key(d)).or_default() += 1;
        }
        match i {
            Insn::Branch { label, .. } | Insn::Dbf { label, .. } | Insn::DbfFwd { label, .. } => {
                branches.entry(*label).or_default().push(k)
            }
            Insn::TableJump { targets, .. } => {
                for t in targets {
                    branches.entry(*t).or_default().extend([k, k]);
                }
            }
            Insn::TableEntry { target, .. } => branches.entry(*target).or_default().extend([k, k]),
            _ => {}
        }
    }
    let base = |ea: &Ea| match ea {
        Ea::Ind(a) | Ea::Disp(_, a) if *a != 7 => Some(*a),
        _ => None,
    };
    // The load starting at `k`: its instructions, the register it leaves
    // the value in and the pointer it goes through.
    let group = |out: &[Insn], k: usize| -> Option<(usize, Reg, RegNo)> {
        if ind && !matches!(&out[k], Insn::Movea { size: Size::L, src: Ea::Ind(_), .. }) {
            return None;
        }
        let (j, mut b) = match &out[k] {
            Insn::Movea { size: Size::L, src, dst } => (Reg::A(*dst), Some(base(src)?)),
            Insn::Move { src: Ea::Imm(_), dst: Ea::Reg(r @ Reg::D(_)), .. } => (*r, None),
            Insn::Moveq { dst, .. } => (Reg::D(*dst), None),
            Insn::Move { src, dst: Ea::Reg(r @ Reg::D(_)), .. } => (*r, Some(base(src)?)),
            _ => return None,
        };
        if !crate::regs::is_virtual(j) {
            return None;
        }
        let mut n = 1;
        while matches!(j, Reg::D(_)) && k + n < out.len() {
            match &out[k + n] {
                Insn::Alu { op: crate::insn::AluOp::And, src, dst, .. } if Reg::D(*dst) == j && b.is_none() => {
                    b = Some(base(src)?)
                }
                Insn::Shift { count: crate::insn::ShiftCount::Imm(_), dst, .. } if Reg::D(*dst) == j && b.is_some() => {}
                Insn::Ext { dst, .. } if Reg::D(*dst) == j && b.is_some() => {}
                _ => break,
            }
            n += 1;
        }
        (defs.get(&key(j)) == Some(&n) && !(k..k + n).any(|i| volatile.contains(&i)))
            .then_some((n, j, b?))
    };
    type Held = Vec<(Vec<Insn>, Reg, RegNo)>;
    let mut dropped = Vec::new();
    let mut renamed = Vec::new();
    let mut held: Held = Vec::new();
    let mut at_label: HashMap<u32, Held> = HashMap::new();
    let mut k = 0;
    while k < out.len() {
        if let Some((n, j, b)) = group(out, k) {
            let found = held.iter().find(|h| {
                h.2 == b && h.0.len() == n && key(h.1).0 == key(j).0
                    && (0..n).all(|m| {
                        let mut x = out[k + m].clone();
                        crate::regs::rename(&mut x, &|q| if q == j { h.1 } else { q });
                        x == h.0[m]
                    })
            });
            if let Some(i) = found.map(|h| h.1) {
                for x in out[k + n..].iter_mut() {
                    crate::regs::rename(x, &|q| if q == j { i } else { q });
                }
                for x in &mut out[k..k + n] {
                    *x = Insn::Words(Vec::new());
                }
                dropped.extend(k..k + n);
                renamed.push((j, i));
            } else {
                held.retain(|h| Reg::A(h.2) != j);
                held.push((out[k..k + n].to_vec(), j, b));
            }
            k += n;
            continue;
        }
        match &out[k] {
            Insn::Label(l) => {
                let one = branches.get(l).is_some_and(|b| b.len() == 1);
                let after = k > 0
                    && matches!(&out[k - 1], Insn::Branch { cond: crate::insn::Cond::T, .. } | Insn::Rts);
                held = at_label.remove(l).filter(|_| one && after && !ind).unwrap_or_default();
            }
            Insn::Branch { cond, label, .. } => {
                at_label.insert(*label, held.clone());
                if *cond == crate::insn::Cond::T {
                    held.clear();
                }
            }
            Insn::Move { .. } | Insn::Movea { .. } | Insn::Lea { .. } | Insn::Moveq { .. }
            | Insn::Tst { .. } | Insn::Cmp { .. } | Insn::Cmpi { .. } | Insn::Cmpa { .. }
            | Insn::CmpaZero(_) | Insn::CmpaImm(..) | Insn::Btst { .. } | Insn::BtstImm { .. }
            | Insn::Alu { .. } | Insn::AluImm { .. } | Insn::Ext { .. } | Insn::Shift { .. }
            | Insn::Pea(_) | Insn::Clr { .. } | Insn::Scc { .. } | Insn::Swap(_)
            | Insn::Addq { .. } | Insn::Subq { .. } | Insn::Unary { .. }
            | Insn::Bfextu { .. } | Insn::Bftst { .. } | Insn::Mul { .. } | Insn::Words(_)
                if mem_write(&out[k]).is_none_or(|w| matches!(w.0, Ea::PreDec(7))) => {}
            _ => held.clear(),
        }
        let acc = crate::regs::access(&out[k]);
        held.retain(|h| !acc.defs.iter().any(|d| *d == h.1 || *d == Reg::A(h.2)));
        k += 1;
    }
    (dropped, renamed)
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
    rev_8_89: bool,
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
    let mut snaps: HashMap<u32, State> = HashMap::new();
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
        // The state each forward branch takes to its label.
        match &out[k] {
            Insn::Branch { label, .. } => match snaps.get_mut(label) {
                Some(sn) => sn.meet(&st),
                None => {
                    snaps.insert(*label, st.clone());
                }
            },
            Insn::Dbf { label, .. } | Insn::DbfFwd { label, .. } => {
                snaps.insert(*label, State::default());
            }
            Insn::TableJump { targets, .. } => {
                for t in targets {
                    snaps.insert(*t, State::default());
                }
            }
            Insn::TableEntry { target, .. } => {
                snaps.insert(*target, State::default());
            }
            _ => {}
        }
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
                let snap = snaps.remove(&l);
                if !fallthrough && src.iter().all(|&s| s < k) {
                    st = snap.unwrap_or_default();
                    st.entries.retain(|e| matches!(e.reg, Reg::D(_)) && !widened(out, e));
                    for e in &mut st.entries {
                        e.from_branch = true;
                    }
                    if src.len() > 1 {
                        st.base.clear();
                    }
                    continue;
                }
                st.entries.retain(|e| !src.iter().any(|&s| s < e.at || s > k));
                // One kept from a branch is not live all the way from where it
                // was made: the part before this one, whose branch comes
                // here too, may have lost it (MMAP_$INIT, the second test of
                // a word after an `if` with an `else` part; bead
                // domain-pascal-se7wk).
                let there = |e: &Entry| snap.as_ref().is_some_and(|o| o.holds(e));
                st.entries.retain(|e| !e.from_branch || src.is_empty() || there(e));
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
                    .filter(|e| !(e.from_branch && matches!(out[k], Insn::Tst { .. })))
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
                // A member of a set, read in memory as its byte alone
                // (codegen-patterns 5.1), where a register holds the word or
                // longword the byte is in: `btst` on the register
                // (TTY_$I_RCV 0xE1BBC2 `move.w (22,A2),D1; btst #9,D1; bne.w;
                // btst #3,D1; beq.s; btst #4,D1`, whose other blocks have
                // `btst #0,(23,A2)`; PROC2_$SET_PGROUP 0xE4115E.  No byte is
                // tested in memory while a register holds its word: SAU2
                // and SAU7, `btst` with an immediate; bead
                // domain-pascal-5x3e4).
                Insn::BtstImm { bit, dst } => st.loc(dst).and_then(|l| {
                    st.entries.iter().rev().find_map(|e| {
                        let Reg::D(d) = e.reg else { return None };
                        let n = bytes(e.size);
                        let k = byte_of(&e.loc, &l).filter(|k| (0..n).contains(k) && n > 1)?;
                        Some(Insn::BtstImm {
                            bit: bit % 8 + 8 * (n - 1 - k) as u8,
                            dst: Ea::Reg(Reg::D(d)),
                        })
                    })
                }),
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
        // A real stored is no longword: its write of an unknown place.
        let written = mem_write(&out[k]).filter(|_| !matches!(out[k], Insn::Fpu(_))).and_then(|(w, ws)| Some((st.loc(w)?, ws, w.clone())));
        let unknown_write = mem_write(&out[k]).is_some() && written.is_none();
        // Writes of registers.
        let acc = access(&out[k]);
        if !acc.defs.is_empty() {
            let defs: Vec<RegNo> = acc.defs.iter().map(|&r| reg_code(r)).collect();
            st.entries.retain(|e| {
                !defs.contains(&reg_code(e.reg))
                    && match &e.loc {
                        // A field through a pointer that is itself read
                        // through a register (`p^.sub^.kind`): with the
                        // register changed it is another pointer.
                        Loc::Plain(ea) | Loc::Field(ea, _) => {
                            !addr_regs(ea).iter().any(|r| defs.contains(r))
                        }
                    }
            });
            st.base.retain(|a, v| {
                !defs.contains(a) && !addr_regs(v).iter().any(|r| defs.contains(r))
            });
        }
        // Writes of memory.
        if let Some((w, ws, _)) = &written {
            let wb = bytes(*ws);
            st.entries
                .retain(|e| !may_overlap(w, wb, &e.loc, bytes(e.size), frame_escaped));
            // The pointer variables the write may change: a field read
            // through one is another object's then, whether or not a
            // register is still known to hold the pointer (Reported by
            // domain-fortran; bead domain-pascal-zw5go).
            let gone = |v: &Ea| may_overlap(w, wb, &Loc::Plain(v.clone()), 4, frame_escaped);
            st.entries.retain(|e| !matches!(&e.loc, Loc::Field(v, _) if gone(v)));
            st.base.retain(|_, v| !gone(v));
        } else if unknown_write {
            if let Some((w, _)) = mem_write(&out[k]) {
                let w = Loc::Plain(w.clone());
                let wb = if matches!(out[k], Insn::Fpu(_)) { 8 } else { 4 };
                st.entries
                    .retain(|e| !may_overlap(&w, wb, &e.loc, bytes(e.size), frame_escaped));
                let gone = |v: &Ea| may_overlap(&w, wb, &Loc::Plain(v.clone()), 4, frame_escaped);
                st.entries.retain(|e| !matches!(&e.loc, Loc::Field(v, _) if gone(v)));
                st.base.retain(|_, v| !gone(v));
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
                        from_branch: false,
                    });
                }
            }
            // Rev 8.89 reads a pointer it has loaded from its register too:
            // of the 224,000 lines of cc.a88k 23 load a static or frame
            // pointer that a register still holds (`tmp/lead/reload.py`;
            // jmp_br_setup, cc.m68k 0x0BA8C4..0x0BA8D8, one load for two
            // tests and the store after them; reported by domain-c, bead
            // domain-pascal-aviui).
            if let Insn::Movea { size: Size::L, src, dst } = &out[k] {
                if rev_8_89 && root(src).is_some() && !addr_regs(src).contains(dst) {
                    if let Some(l) = st.loc(src) {
                        st.entries.push(Entry {
                            loc: l,
                            size: Size::L,
                            reg: Reg::A(*dst),
                            at: k,
                            stored: false,
                            from_branch: false,
                        });
                    }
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
                            from_branch: false,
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

/// Rev 8.89 reads a held pointer in the register it was loaded into
/// (cc.a88k: 2,666 reads so, 7 reloads into another register with nothing
/// stored between; bead domain-pascal-nzt7b), where the selector's reload
/// takes the other register and [`store_cache`] makes it a copy,
/// `movea.l A0,A1`.  Such a copy (`copies`, by index) is not written: the
/// uses of its register to the end of the block name the first one.
/// Returns the copies to drop.  A copy stays where its register is
/// changed, or read past the block, or the first one changes before its
/// last use.
pub fn fold_copies(out: &mut [Insn], exit: &[Reg], copies: &[usize]) -> Vec<usize> {
    let mut dead = Vec::new();
    for &k in copies {
        let Insn::Movea { src: Ea::Reg(a @ Reg::A(_)), dst, .. } = out[k] else {
            continue;
        };
        let b = Reg::A(dst);
        let live = liveness(out, exit, &[]);
        let mut last = None;
        for j in k + 1..out.len() {
            let acc = access(&out[j]);
            if matches!(out[j], Insn::Label(_)) || acc.defs.contains(&b) {
                break;
            }
            if !live[j].contains(&RegKey(b)) {
                // Dead after `j`: every use is in `k + 1..=j`.
                last = Some(j);
                break;
            }
            // `a` changed with `b` still to be read.
            if acc.defs.contains(&a)
                || matches!(
                    out[j],
                    Insn::Branch { .. } | Insn::Dbf { .. } | Insn::DbfFwd { .. } | Insn::TableJump { .. }
                        | Insn::Words(_) | Insn::Encoded { .. } | Insn::MovemOne { .. } | Insn::NosaveWrites
                )
            {
                break;
            }
        }
        let Some(last) = last else { continue };
        // The last use may step the first register only if it is not read
        // there too.
        let acc = access(&out[last]);
        if acc.defs.contains(&a) && acc.uses.contains(&a) {
            continue;
        }
        for i in &mut out[k + 1..=last] {
            rename(i, &|r| if r == b { a } else { r });
        }
        dead.push(k);
    }
    dead
}
