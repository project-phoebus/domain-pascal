//! Branch simplification and cross-jumping, after the peephole pass of
//! Apollo's compilers (beads domain-pascal-t5fsp, domain-pascal-no7s3).
//!
//! The algorithm is Rev 8.89's, as domain-c reconstructed it from the DOMAIN C 6.9
//! image (its `final.pas`; addresses in cc.m68k): `peepholer_ops`
//! 0x111950 goes over the routine's cells from the first to the last and
//! starts again while a pass changed something, goes over them once more,
//! and `peepholer_cleanup` 0x110982 does so a last time.  At
//!
//! - a label (`plab` 0x10BD9E): removed when nothing names it, the labels
//!   after it merged into it, and the code before each `bra` to it
//!   compared with the code before it;
//! - a `bra` (`puncondjmp` 0x10C0D2): the code after it up to a label
//!   removed, the `bra` taken on past other `bra`s, and the code before it
//!   compared with that before the label's other `bra`s;
//! - a conditional branch (`pcondjmp` 0x10B972): taken on past `bra`s,
//!   inverted over one.
//!
//! The first two pieces of code that agree over at least two instructions
//! (`crossjump` 0x10B5D2) are made one at once (`makejump` 0x10B22E): the
//! first gets a `bra` into the second.  What the images keep apart
//! follows from three points:
//!
//! - an instruction that the pass itself rewrites (`pea (An)` from the
//!   push of An, `clr` from a move of 0, `st`, `lea (n,SP),SP` from an
//!   add) is not the same as one it has not come to yet, so an arm agrees
//!   with a later one only after it in the first pass ([`rewritten`]);
//! - the label put before shared code (`setlabel` 0x10B12E) has no node,
//!   so `plab` passes it by: it is never removed, and the comparison stops
//!   at it when the code is compared again;
//! - the pop after the last call goes only when the pass comes to the
//!   `unlk` after the loop (`final_$unlink_opts`), so it counts as an
//!   instruction before that.
//!
//! print_opmod_use, cc.m68k 0x7F43A..0x7F6D6, is all of it: six arms end in
//! `pea (A2); bra` to the last one's `bsr print_rlen` (a pop of 8: an
//! `addq` from the start, so the first pass merges the two instructions),
//! seven share from the call before `jsr prtint` on (a pop of 12, rewritten
//! to a `lea`: the first pass finds nothing alike, the second all).
//!
//! The later compilers of SR10.2's kernel, /com and /lib follow the same
//! pass with these differences, each found by comparing the images'
//! instructions with and without it (SAU2, SAU7, /com and /lib; the code
//! of those compilers' own pass has not been looked for):
//!
//! - one instruction that agrees is enough (the kernel's 56 shared pops,
//!   codegen-patterns 1.1);
//! - the code before a `bra`'s label is looked at before that of the other
//!   `bra`s, and of these the last first (TERM_$INQUIRE, TTY_$I_RCV
//!   0xE1BA00 and 0xE1BA1C `bra.s 0xE1BA38`, the third `case` arm's);
//! - a pop does not take in the next call's pad (`addq.w #4,SP; subq.l
//!   #2,SP` at AST_$PAGE_ZERO 0xE00F04 and 348 more places of SAU2).

//!
//! Cross-jumping in the kernel's images (bead domain-pascal-k1da; ref
//! 6.4.24, p. 6-27 lists it among the `-opt` levels' optimizations without
//! saying more): SAU2 0xE06156 `bsr.w; bra.s 0xE06194`, the other part's
//! `addq.w #4,SP`; RIP_$SEND_UPDATES 0xE688B8 `st -(SP); bra.s 0xE688BE`
//! into the other part's `jsr RIP_$BROADCAST`; LOG_$ADD 0xE176C8 `beq.s
//! 0xE176D2`, the `then` part gone, its one store the inner `if`'s copy;
//! PARITY_$CHK_IO 0xE0B1A4 `bne.s 0xE0B1AA` to the outer `else` part's
//! `clr.w D0`; SAU9 SCSI_$C90_INT 0x3C4A5B36 `bra.s 0x3C4A5BA0` into the
//! last of seven `case` arms.  Uncertain: the sites that keep an earlier
//! copy for no reason found (FILE_$LOCAL_LOCK_VERIFY 0xE608B6, 0xE608CC
//! `beq.s 0xE6086A`; DIR_$VALIDATE_PAGES 0xE53898).  An instruction that
//! accesses memory at an absolute address is never shared
//! ([`absolute_access`]; bead domain-pascal-4t5e).

use std::collections::HashMap;

use crate::crossjump::{absolute_access, straight};
use crate::insn::{Cond, Ea, Insn, Reg, Size};

type Id = usize;
const HEAD: Id = 0;

struct Cell {
    insn: Insn,
    prev: Id,
    next: Id,
    /// A label's references, in the original's order (`getrefcell` appends;
    /// a moved one goes in after the first).
    refs: Vec<Id>,
    /// The label a branch or table entry goes to.
    to: Option<Id>,
    /// A label of `setlabel`'s.
    made: bool,
    /// The pass has been here.
    seen: bool,
    /// A pop that goes at the `unlk`.
    dead: bool,
    /// The filler before a loop's head: the original puts it in only in
    /// its last pass.
    align: bool,
}

struct Pass {
    cells: Vec<Cell>,
    /// Rev 8.89's pass: the module's comment says what differs.
    rev_8_89: bool,
    changed: bool,
    labels: u32,
}

fn sp() -> Ea {
    Ea::Reg(Reg::A(7))
}

/// The bytes a pop takes off the stack.
fn pop_bytes(i: &Insn) -> Option<i32> {
    match i {
        Insn::Addq { value, dst, .. } if *dst == sp() => Some(i32::from(*value)),
        Insn::Lea {
            src: Ea::Disp(d, 7),
            dst: 7,
        } => Some(i32::from(*d)),
        _ => None,
    }
}

fn pop(n: i32) -> Insn {
    if n <= 8 {
        Insn::Addq {
            size: if n % 4 == 0 { Size::W } else { Size::L },
            value: n as _,
            dst: sp(),
        }
    } else {
        Insn::Lea {
            src: Ea::Disp(n as _, 7),
            dst: 7,
        }
    }
}

/// The bytes `i` pushes.
fn push_bytes(i: &Insn) -> i32 {
    match i {
        Insn::Pea(_) => 4,
        Insn::Subq { value, dst, .. } if *dst == sp() => i32::from(*value),
        Insn::Move {
            size,
            dst: Ea::PreDec(7),
            ..
        }
        | Insn::Clr {
            size,
            dst: Ea::PreDec(7),
        } => {
            if *size == Size::L {
                4
            } else {
                2
            }
        }
        Insn::Scc {
            dst: Ea::PreDec(7), ..
        } => 2,
        _ => 0,
    }
}

/// Whether the pass makes `i` out of another instruction (`optmove`
/// 0x10DF52, `opta` 0x10F6C4).
fn rewritten(i: &Insn) -> bool {
    match i {
        Insn::Pea(Ea::Ind(_) | Ea::AbsW(_)) | Insn::Clr { .. } | Insn::SubaSelf(_) => true,
        Insn::Scc { cond: Cond::T, .. } => true,
        Insn::Lea {
            src: Ea::Disp(_, r),
            dst,
        } => r == dst,
        _ => false,
    }
}

fn is_label(i: &Insn) -> bool {
    matches!(i, Insn::Label(_))
}

fn is_br(i: &Insn) -> bool {
    matches!(i, Insn::Branch { .. })
}

fn is_bra(i: &Insn) -> bool {
    matches!(i, Insn::Branch { cond: Cond::T, .. })
}

/// `uncondjmpp` 0x10B7F8: a `bra` or a case jump.
fn uncond(i: &Insn) -> bool {
    is_bra(i) || matches!(i, Insn::TableJump { .. } | Insn::Jmp(_))
}

/// Code that is not the pass's to remove or look past.
fn fixed(i: &Insn) -> bool {
    matches!(
        i,
        Insn::TableJump { .. }
            | Insn::TableEntry { .. }
            | Insn::PoolLabel(_)
            | Insn::SymLabel(_)
            | Insn::Words(_)
    )
}

fn target_of(i: &Insn) -> Option<u32> {
    match i {
        Insn::Branch { label, .. } | Insn::Dbf { label, .. } | Insn::DbfFwd { label, .. } => Some(*label),
        Insn::TableEntry { target, .. } => Some(*target),
        _ => None,
    }
}

impl Pass {
    fn new(code: Vec<Insn>, rev_8_89: bool) -> Pass {
        let labels = 1 + code
            .iter()
            .filter_map(|i| if let Insn::Label(l) = i { Some(*l) } else { None })
            .max()
            .unwrap_or(0);
        let mut p = Pass {
            cells: Vec::new(),
            rev_8_89,
            changed: false,
            labels,
        };
        p.add(Insn::Rts, false);
        let mut align = false;
        for i in code {
            if matches!(i, Insn::Align4) {
                align = true;
                continue;
            }
            let c = p.add(i, false);
            p.cells[c].align = std::mem::take(&mut align);
            p.put_after(p.cells[HEAD].prev, c);
        }
        let mut at = HashMap::new();
        for (n, c) in p.cells.iter().enumerate().skip(1) {
            if let Insn::Label(l) = c.insn {
                at.insert(l, n);
            }
        }
        // Labels next to each other are one from the start (the original's
        // optimizer works on basic blocks): get_increment, cc.m68k 0x9427A
        // `bra` to the later of two equal arms of nested `if`s.
        let mut first: HashMap<u32, Id> = HashMap::new();
        for (&l, &n) in &at {
            let mut c = n;
            while p.cells[c].prev != HEAD && is_label(&p.cells[p.cells[c].prev].insn) {
                c = p.cells[c].prev;
            }
            first.insert(l, c);
        }
        let at = first;
        for n in 1..p.cells.len() {
            if let Some(&l) = target_of(&p.cells[n].insn).and_then(|l| at.get(&l)) {
                let mut l = l;
                for _ in 0..20 {
                    let t = p.nxtcc(l);
                    match p.cells[t].insn {
                        Insn::Branch { cond: Cond::T, label, .. } if t != n && t != HEAD && is_br(&p.cells[n].insn) => {
                            l = at[&label];
                        }
                        _ => break,
                    }
                }
                p.cells[n].to = Some(l);
                p.cells[l].refs.push(n);
            }
            // A `case` table's own label is named by its jump.
            if let Insn::TableEntry { table, .. } = p.cells[n].insn {
                if let Some(&t) = at.get(&table) {
                    p.cells[t].refs.push(n);
                }
            }
        }
        p.dead_pops();
        p
    }

    fn add(&mut self, insn: Insn, made: bool) -> Id {
        let id = self.cells.len();
        self.cells.push(Cell {
            insn,
            prev: id,
            next: id,
            refs: Vec::new(),
            to: None,
            made,
            seen: false,
            dead: false,
            align: false,
        });
        id
    }

    fn put_after(&mut self, a: Id, b: Id) {
        let n = self.cells[a].next;
        self.cells[b].prev = a;
        self.cells[b].next = n;
        self.cells[a].next = b;
        self.cells[n].prev = b;
    }

    /// The pops that isel leaves out before the `unlk`, put back: the bytes
    /// pushed and not popped at a call that no pop follows.
    fn dead_pops(&mut self) {
        let mut depth = 0;
        // Nothing but register saves so far (`pea (A2); move.l D2,-(SP)`).
        let mut prologue = true;
        let mut at: HashMap<Id, i32> = HashMap::new();
        let mut c = self.cells[HEAD].next;
        while c != HEAD {
            let next = self.cells[c].next;
            let insn = self.cells[c].insn.clone();
            if is_label(&insn) {
                if let Some(d) = at.get(&c) {
                    depth = *d;
                }
            }
            if matches!(insn, Insn::Link { .. } | Insn::MovemSave { .. } | Insn::Unlk) {
                depth = 0;
            }
            if let Some(l) = self.cells[c].to {
                at.entry(l).or_insert(depth);
            }
            let save = match &insn {
                Insn::Link { .. } | Insn::MovemSave { .. } => true,
                Insn::Pea(Ea::Ind(r)) => (2..6).contains(r),
                Insn::Move { size: Size::L, src: Ea::Reg(Reg::D(r)), dst: Ea::PreDec(7) } => *r >= 2,
                _ => false,
            };
            prologue &= save;
            if !prologue {
                depth += push_bytes(&insn);
            }
            if let Some(n) = pop_bytes(&insn) {
                depth = (depth - n).max(0);
            }
            if matches!(insn, Insn::Jsr(_) | Insn::Bsr { .. }) && pop_bytes(&self.cells[next].insn).is_none() {
                // Nothing pushed, or a pop shared further on.
                let gone = self.leaves(next);
                if gone && depth > 0 {
                    let p = self.add(pop(depth), false);
                    self.cells[p].dead = true;
                    self.put_after(c, p);
                    depth = 0;
                }
            }
            if uncond(&insn) || matches!(insn, Insn::Rts) {
                depth = 0;
            }
            c = next;
        }
    }

    /// Whether the code from `c` reaches the `unlk` without a push or pop.
    fn leaves(&self, mut c: Id) -> bool {
        for _ in 0..200 {
            if c == HEAD {
                return false;
            }
            let i = &self.cells[c].insn;
            if matches!(i, Insn::Unlk) {
                return true;
            }
            if push_bytes(i) > 0 || pop_bytes(i).is_some() || matches!(i, Insn::Jsr(_) | Insn::Bsr { .. }) {
                return false;
            }
            c = if is_bra(i) {
                match self.cells[c].to {
                    Some(t) => t,
                    None => return false,
                }
            } else {
                self.cells[c].next
            };
        }
        false
    }

    fn insn(&self, c: Id) -> &Insn {
        &self.cells[c].insn
    }

    /// `prvcc` 0x108B9E: the instruction before `c`, past labels.
    fn prvcc(&self, c: Id) -> Id {
        let mut p = self.cells[c].prev;
        while p != HEAD && is_label(self.insn(p)) {
            p = self.cells[p].prev;
        }
        p
    }

    /// `nxtcc` 0x108BEE.
    fn nxtcc(&self, c: Id) -> Id {
        let mut p = self.cells[c].next;
        while p != HEAD && is_label(self.insn(p)) {
            p = self.cells[p].next;
        }
        p
    }

    /// `br_target` 0x10ACBC: the instruction that branch `c` goes to.
    fn br_target(&self, c: Id) -> Id {
        self.cells[c].to.map_or(c, |l| self.nxtcc(l))
    }

    fn unref(&mut self, c: Id) {
        if let Some(l) = self.cells[c].to.take() {
            self.cells[l].refs.retain(|&r| r != c);
        }
    }

    /// `detach` 0x108A8C.
    fn detach(&mut self, c: Id) {
        let (p, n) = (self.cells[c].prev, self.cells[c].next);
        self.cells[p].next = n;
        self.cells[n].prev = p;
        if !is_label(self.insn(c)) {
            self.unref(c);
            self.changed = true;
        }
        self.cells[c].prev = c;
        self.cells[c].next = c;
    }

    /// `setlabel` 0x10B12E.
    fn setlabel(&mut self, c: Id) -> Id {
        if is_label(self.insn(c)) {
            return c;
        }
        let p = self.cells[c].prev;
        if p != HEAD && is_label(self.insn(p)) {
            return p;
        }
        let l = self.add(Insn::Label(self.labels), true);
        self.labels += 1;
        self.put_after(p, l);
        l
    }

    /// `moverefcell` 0x10B466: branch `c` goes to the code at `t`.
    fn moveref(&mut self, c: Id, t: Id) {
        self.changed = true;
        self.unref(c);
        let l = self.setlabel(t);
        self.cells[c].to = Some(l);
        let refs = &mut self.cells[l].refs;
        let at = refs.len().min(1);
        refs.insert(at, c);
    }

    /// `deltolab` 0x108B0E: what no branch reaches after a jump goes.
    fn deltolab(&mut self, mut c: Id) -> Id {
        while c != HEAD && !is_label(self.insn(c)) && !fixed(self.insn(c)) {
            let n = self.cells[c].next;
            self.detach(c);
            c = n;
        }
        c
    }

    /// Whether the cells at `x` and `y` are the same instruction now.
    fn same(&self, x: Id, y: Id) -> bool {
        let (a, b) = (&self.cells[x], &self.cells[y]);
        match (&a.insn, &b.insn) {
            (Insn::Branch { cond: c, .. }, Insn::Branch { cond: d, .. }) => c == d,
            // Loops whose bodies agree are one (the `dbcc_instyp` of
            // `crossjump`; cc.m68k pool_strings 0x6DB7E, 0x6DB9A into
            // 0x6DBB6, cc_walk_it 0x664EE into 0x664FE).
            (Insn::Dbf { reg: c, until: t, .. }, Insn::Dbf { reg: d, until: u, .. }) => self.rev_8_89 && c == d && t == u,
            (i, j) => {
                straight(i) && i == j && !absolute_access(i) && (a.seen == b.seen || !rewritten(i))
            }
        }
    }

    /// `crossjump` 0x10B5D2: the code before `a` and before `b` agrees over
    /// two instructions or more (later compilers: one): the cell before it
    /// at `a`, and its first cell at `b`.
    fn crossjump(&self, a: Id, b: Id, depth: u32) -> Option<(Id, Id)> {
        let mut x = self.cells[a].prev;
        if x == HEAD || is_label(self.insn(x)) {
            return None;
        }
        let mut sb = b;
        let mut y = self.prvcc(b);
        let mut n = 0;
        while y != HEAD && x != y && self.same(x, y) {
            if self.cells[x].to != self.cells[y].to {
                if depth > 20 {
                    break;
                }
                if let Some((xa, xb)) = self.crossjump(x, y, depth + 1) {
                    if self.br_target(y) == xb && self.br_target(x) == self.cells[xa].next {
                        return Some((xa, xb));
                    }
                }
                break;
            }
            sb = y;
            x = self.cells[x].prev;
            n += 1;
            if x == HEAD || is_label(self.insn(x)) || uncond(self.insn(x)) {
                break;
            }
            y = self.prvcc(y);
        }
        if n < if self.rev_8_89 { 2 } else { 1 } {
            return None;
        }
        Some((x, sb))
    }

    /// `makejump` 0x10B22E: a `bra` to `t` after `c`, for the code there.
    fn makejump(&mut self, c: Id, t: Id) -> Id {
        self.changed = true;
        let l = self.setlabel(t);
        let j = self.add(
            Insn::Branch {
                cond: Cond::T,
                label: 0,
                short: true,
                back: false,
            },
            false,
        );
        self.cells[j].to = Some(l);
        self.cells[l].refs.push(j);
        self.put_after(c, j);
        self.deltolab(self.cells[j].next)
    }

    /// `label_merge` 0x10B014.
    fn label_merge(&mut self, c: Id) {
        loop {
            let l = self.cells[c].next;
            if l == HEAD || !is_label(self.insn(l)) {
                return;
            }
            let moved = std::mem::take(&mut self.cells[l].refs);
            if !moved.is_empty() {
                self.changed = true;
                for &r in &moved {
                    // A table's own label keeps its name: see `new`.
                    if self.cells[r].to == Some(l) {
                        self.cells[r].to = Some(c);
                    }
                }
                let at = self.cells[c].refs.len().min(1);
                self.cells[c].refs.splice(at..at, moved);
            }
            self.cells[c].align |= self.cells[l].align;
            self.detach(l);
        }
    }

    /// `plab` 0x10BD9E.
    fn plab(&mut self, c: Id) -> Id {
        let next = self.cells[c].next;
        if self.cells[c].made || self.is_table(c) {
            return next;
        }
        if self.cells[c].refs.is_empty() {
            self.detach(c);
            return next;
        }
        self.label_merge(c);
        let mut refs = self.cells[c].refs.clone();
        if !self.rev_8_89 {
            refs.reverse();
        }
        for r in refs {
            if self.cells[r].to != Some(c) || !is_bra(self.insn(r)) {
                continue;
            }
            if let Some((pa, pb)) = self.crossjump(r, c, 0) {
                self.makejump(pa, pb);
            }
        }
        self.cells[c].next
    }

    /// Whether label `c` is a `case` table's.
    fn is_table(&self, c: Id) -> bool {
        let Insn::Label(l) = self.insn(c) else { return false };
        self.cells[c]
            .refs
            .iter()
            .any(|&r| matches!(self.insn(r), Insn::TableEntry { table, .. } if table == l))
            || matches!(self.insn(self.cells[c].next), Insn::TableEntry { .. })
    }

    /// `puncondjmp` 0x10C0D2.
    fn puncondjmp(&mut self, c: Id) -> Id {
        let next = self.deltolab(self.cells[c].next);
        let mut t = self.br_target(c);
        if t == c || t == HEAD {
            return next;
        }
        if self.nxtcc(c) == t {
            self.detach(c);
            return next;
        }
        while is_bra(self.insn(t)) {
            if t == c {
                return next;
            }
            if self.br_target(t) == t {
                break;
            }
            let Some(l) = self.cells[t].to else { break };
            self.moveref(c, l);
            t = self.br_target(c);
            if t == HEAD {
                return next;
            }
        }
        // Later compilers look at the code before the label first
        // (MMAP_$FREE_LIST 0xE0CB40: the `bra` past a `while`'s test goes
        // to the `move.l D2,D3` before it, 0xE0CB6A, and is not turned
        // into the test's branch inverted).
        if !self.rev_8_89 {
            if let Some((pa, pb)) = self.cells[c].to.and_then(|l| self.crossjump(c, l, 0)) {
                return self.makejump(pa, pb);
            }
        }
        let q = self.nxtcc(c);
        if let Insn::Branch { cond, .. } = self.insn(t) {
            if *cond != Cond::T && self.br_target(t) == q {
                let cond = cond.negate();
                if let Insn::Branch { cond: c, .. } = &mut self.cells[c].insn {
                    *c = cond;
                }
                let over = self.cells[t].next;
                self.moveref(c, over);
                return c;
            }
        }
        let Some(l) = self.cells[c].to else { return next };
        let refs = self.cells[l].refs.clone();
        let at = refs.iter().position(|&r| r == c).unwrap_or(0);
        let mut after = refs[at + 1..].to_vec();
        if !self.rev_8_89 {
            after.reverse();
        }
        for j in after {
            if is_bra(self.insn(j)) {
                if let Some((pa, pb)) = self.crossjump(c, j, 0) {
                    return self.makejump(pa, pb);
                }
            }
        }
        next
    }

    /// `pcondjmp` 0x10B972, without its conditions after conditions.
    fn pcondjmp(&mut self, c: Id) -> Id {
        let next = self.cells[c].next;
        let t = self.br_target(c);
        if t == c || t == HEAD {
            return next;
        }
        if self.nxtcc(c) == t {
            self.detach(c);
            return next;
        }
        if is_bra(self.insn(t)) && self.br_target(t) != t {
            if let Some(l) = self.cells[t].to {
                self.moveref(c, l);
            }
            return next;
        }
        if next != HEAD && is_bra(self.insn(next)) {
            if self.nxtcc(next) == t {
                if let Insn::Branch { cond, .. } = &mut self.cells[c].insn {
                    *cond = cond.negate();
                }
                let Some(l) = self.cells[next].to else { return next };
                self.moveref(c, l);
                let after = self.cells[next].next;
                self.detach(next);
                return after;
            } else if self.br_target(next) == t {
                self.detach(c);
            }
        }
        next
    }

    /// Any other instruction: the pop takes in the pad of the next call
    /// (`merge_stack_adjusts` 0x10EE1E).
    fn other(&mut self, c: Id) -> Id {
        self.cells[c].seen = true;
        let next = self.cells[c].next;
        if let (Some(n), Insn::Subq { size: Size::L, value: 2, dst }) = (pop_bytes(self.insn(c)), self.insn(next)) {
            if self.rev_8_89 && n > 2 && *dst == sp() && next != HEAD {
                self.cells[c].insn = if n - 2 <= 8 {
                    Insn::Addq {
                        size: Size::L,
                        value: (n - 2) as _,
                        dst: sp(),
                    }
                } else {
                    pop(n - 2)
                };
                self.detach(next);
            }
        }
        self.cells[c].next
    }

    fn pass(&mut self, unlink: bool) {
        let mut c = self.cells[HEAD].next;
        while c != HEAD {
            c = match self.insn(c) {
                Insn::Label(_) => self.plab(c),
                Insn::Branch { cond: Cond::T, .. } => self.puncondjmp(c),
                Insn::Branch { .. } => self.pcondjmp(c),
                Insn::Unlk if unlink => {
                    for k in 1..self.cells.len() {
                        if self.cells[k].dead && self.cells[k].next != k {
                            self.detach(k);
                        }
                    }
                    self.cells[c].next
                }
                _ => self.other(c),
            };
        }
    }

    fn finish(mut self) -> Vec<Insn> {
        for k in 1..self.cells.len() {
            if self.cells[k].dead && self.cells[k].next != k {
                self.detach(k);
            }
        }
        let mut out = Vec::new();
        let mut c = self.cells[HEAD].next;
        while c != HEAD {
            let mut i = self.insn(c).clone();
            let name = self.cells[c].to.map(|l| match self.insn(l) {
                Insn::Label(n) => *n,
                _ => unreachable!("a branch goes to a label"),
            });
            if let Some(n) = name {
                match &mut i {
                    Insn::Branch { label, .. } | Insn::Dbf { label, .. } | Insn::DbfFwd { label, .. } => *label = n,
                    Insn::TableEntry { target, .. } => *target = n,
                    _ => {}
                }
            }
            if self.cells[c].align {
                out.push(Insn::Align4);
            }
            if !(is_label(&i) && self.cells[c].refs.is_empty() && !self.is_table(c)) {
                out.push(i);
            }
            c = self.cells[c].next;
        }
        out
    }
}

/// The pass over one routine's code.
pub fn run(out: &mut Vec<Insn>, rev_8_89: bool) {
    let mut p = Pass::new(std::mem::take(out), rev_8_89);
    for n in 0..200 {
        p.changed = false;
        p.pass(false);
        // The original's first pass always finds something, as the code
        // comes to it with the branches from block to block that isel does
        // not write; what agrees only now ([`rewritten`]) is merged with
        // passes to follow (get_constant_size, cc.m68k: no `bra` left
        // behind the `case`'s tests).
        if !p.changed && n > 0 {
            break;
        }
    }
    p.pass(true);
    p.pass(false);
    *out = p.finish();
    crate::crossjump::fix_directions(out);
}
