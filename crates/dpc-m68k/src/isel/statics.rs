//! A program's own variables held in registers across its action part
//! (bead domain-pascal-2w9l; [`dpc_ir::BodyStatic`]).
//!
//! Apollo's compiler treats the variables of a program's data block that
//! only the action part names as it treats the body's locals: the
//! register allocation of codegen-patterns 12.5 ([`super::register_locals`])
//! takes them as candidates.  Reported (../source's /com sweep,
//! 2026-11-26), and checked here on dlf (SR10.2 /com/dlf, body 0x81F8):
//!
//! - `list` and `abort` in D2 and D3 (`clr.b D2; move.b D2,D3` for
//!   `list := false; abort := false`), `kind` in D5, `sev` in D6, `name_len`
//!   in D4, `this_sev` in D0 (no call while it is live): never stored, or
//!   stored only for a call that takes the variable's address;
//! - the home is written right before such a call, when the body assigns
//!   the variable (`kind`: 0x8412 `move.w D5,(0x80a,A5)` before the pushes
//!   for `cl_$get_name`; `sev`: 0x8462 `move.w D6,(0x808,A5)` for
//!   `pgm_$set_severity`), and the register read back from it right after
//!   the call when the parameter may be written (`name_len`, an `out`
//!   parameter of `cl_$get_name`: 0x8430 `move.w (0x810,A5),D4` after the
//!   pop); `name_len` itself, never assigned by the body, is never stored;
//! - a variable whose every read is such a call's argument stays in the
//!   block (`flag_count`, `force`, `when_unlocked`, `name_len32`), as a
//!   local read only as pushed arguments stays in its frame slot (12.5).
//!
//! Here the held variables become pseudo frame locals (from
//! [`dpc_ir::BODY_STATIC_BASE`] down) for the selector's own allocation;
//! a call that takes one's address keeps `Addr::Static`, and
//! [`super::Selector::call`] stores and reloads around it.
//!
//! `dpc`'s own restrictions (not seen in the image either way): the
//! variable must be assigned (or written by a call through its address)
//! on some path before each read.

use super::{addrs_mut, walk, Node};
use dpc_ir::{Addr, Arg, BodyStatic, Cond, Expr, Function, Stmt, StmtKind, ValueParam};

/// The candidates of `f` ([`Function::body_statics`]) that every reference
/// of the body allows to hold, and that have a value before every read:
/// indexes into `f.body_statics`.
pub(super) fn candidates(f: &Function) -> Vec<usize> {
    if f.body_statics.is_empty() || f.body_statics.len() > 64 {
        return Vec::new();
    }
    let shape: Vec<bool> = f
        .body_statics
        .iter()
        .map(|b| plain_refs(f, b) || index_only(f, b))
        .collect();
    let homes: Vec<(i32, bool)> = f
        .body_statics
        .iter()
        .map(|b| (b.home, assigned(f, b.home)))
        .collect();
    let mut flow = Flow {
        homes: &homes,
        bad: 0,
    };
    flow.stmts(&f.body, 0);
    (0..f.body_statics.len())
        .filter(|&k| shape[k] && flow.bad & (1 << k) == 0)
        .collect()
}

/// `f` with the candidates `keep` (indexes into `f.body_statics`) as
/// pseudo frame locals: their loads and stores moved to the pseudo slot,
/// each added to [`Function::scalar_locals`] and given its
/// [`BodyStatic::local`].  Calls that take the address keep the home.
pub(super) fn hold(f: &Function, keep: &[usize]) -> Function {
    let mut g = f.clone();
    let mut map: Vec<(i32, i32)> = Vec::new();
    for (n, &k) in keep.iter().enumerate() {
        let local = dpc_ir::BODY_STATIC_BASE - 8 * n as i32;
        let b = &mut g.body_statics[k];
        b.local = Some(local);
        map.push((b.home, local));
        g.scalar_locals.push(ValueParam {
            offset: local,
            ty: b.ty,
        });
    }
    addrs_mut(&mut g.body, &mut |a| {
        if let Addr::Static(o) = a {
            if let Some(&(_, l)) = map.iter().find(|&&(h, _)| h == *o) {
                *a = Addr::Frame(l);
            }
        }
    });
    for st in &mut g.body {
        dpc_ir::stmt_calls_mut(st, &mut |c| {
            for a in &mut c.args {
                if let Arg::Address { addr, .. } = a {
                    if let Addr::Frame(l) = addr {
                        if let Some(&(h, _)) = map.iter().find(|&&(_, x)| x == *l) {
                            *addr = Addr::Static(h);
                        }
                    }
                }
            }
        });
    }
    // A variable used only as a `for` index ([`index_only`]): the loop's
    // own index, as a local's ([`dpc_ir::ForLoop::home`] `None`).
    fn index_loops(body: &mut [Stmt], held: &[(i32, dpc_ir::Scalar)]) {
        for st in body {
            match &mut st.kind {
                StmtKind::For(l) => {
                    if let Some(Addr::Frame(o)) = l.home {
                        if let Some(&(_, ty)) = held.iter().find(|&&(x, _)| x == o) {
                            l.home = None;
                            l.index = ValueParam { offset: o, ty };
                        }
                    }
                    index_loops(&mut l.body, held);
                }
                StmtKind::If { then_, else_, .. } => {
                    index_loops(then_, held);
                    index_loops(else_, held);
                }
                StmtKind::While { body, .. } | StmtKind::Repeat { body, .. } => {
                    index_loops(body, held)
                }
                StmtKind::Case {
                    arms, otherwise, ..
                } => {
                    for a in arms {
                        index_loops(&mut a.body, held);
                    }
                    if let Some(o) = otherwise {
                        index_loops(o, held);
                    }
                }
                _ => {}
            }
        }
    }
    let held: Vec<(i32, dpc_ir::Scalar)> = g
        .body_statics
        .iter()
        .filter_map(|b| b.local.map(|l| (l, b.ty)))
        .collect();
    index_loops(&mut g.body, &held);
    drop_dead_reloads(&mut g);
    g
}

/// Whether `b` is only a `for` loop's index: the home of one or more
/// loops (ref p. 4-89: an index of another scope is kept in memory,
/// [`dpc_ir::ForLoop::home`]) and otherwise only read, whole, inside
/// those loops' bodies.  Apollo holds such a variable as the loop's own
/// register, as it does a local index (Reported, /com: fst `i` D4 and `j`
/// D0, rldev `unit` D2, lopstr `strid` D3; ../source's probe g6.pas).
pub(super) fn index_only(f: &Function, b: &BodyStatic) -> bool {
    let n = b.ty.bytes() as i32;
    let covers = |o: i32| b.home <= o && o < b.home + n;
    let mut total = 0;
    walk(&f.body, &mut |node| {
        if let Node::Addr(Addr::Static(o)) = node {
            if covers(*o) {
                total += 1;
            }
        }
    });
    let mut ok = 0;
    let mut loops = 0;
    dpc_ir::visit_stmts(&f.body, &mut |st| {
        if let StmtKind::For(l) = &st.kind {
            if l.home == Some(Addr::Static(b.home)) && l.index.ty.width == b.ty.width {
                loops += 1;
                ok += 1;
                walk(&l.body, &mut |node| {
                    if let Node::Expr(Expr::Load {
                        addr: Addr::Static(o),
                        ty,
                    }) = node
                    {
                        if *o == b.home && ty.width == b.ty.width {
                            ok += 1;
                        }
                    }
                });
            }
        }
    });
    loops > 0 && total == ok
}

/// The held variable whose pseudo local is at `o`, if any.
pub(super) fn held_at(f: &Function, o: i32) -> Option<&BodyStatic> {
    f.body_statics.iter().find(|b| b.local == Some(o))
}

/// Whether some call takes the address of the variable at `home` for a
/// parameter it may write ([`Arg::Address::writable`]).
pub(super) fn written_by_call(f: &Function, home: i32) -> bool {
    let mut found = false;
    walk(&f.body, &mut |n| {
        if let Node::Call(c) = n {
            found |= c.args.iter().any(|a| {
                matches!(a, Arg::Address { addr: Addr::Static(o), writable: true, .. } if *o == home)
            });
        }
    });
    found
}

/// Whether some call takes the address of the variable at `home`.
pub(super) fn passed_by_address(f: &Function, home: i32) -> bool {
    let mut found = false;
    walk(&f.body, &mut |n| {
        if let Node::Call(c) = n {
            found |= c
                .args
                .iter()
                .any(|a| matches!(a, Arg::Address { addr: Addr::Static(o), .. } if *o == home));
        }
    });
    found
}

/// Whether the body assigns the variable at `home` as a whole.
fn assigned(f: &Function, home: i32) -> bool {
    let mut found = false;
    dpc_ir::visit_stmts(&f.body, &mut |s| {
        found |= matches!(&s.kind, StmtKind::Store { addr: Addr::Static(o), .. } if *o == home);
    });
    found
}

/// Whether every reference of the body to `b`'s bytes is a load or a
/// store of the whole variable, or its address passed to a call.
fn plain_refs(f: &Function, b: &BodyStatic) -> bool {
    let n = b.ty.bytes() as i32;
    let covers = |o: i32| b.home <= o && o < b.home + n;
    let (mut total, mut plain) = (0, 0);
    walk(&f.body, &mut |node| match node {
        Node::Addr(Addr::Static(o)) if covers(*o) => total += 1,
        Node::Expr(Expr::Load {
            addr: Addr::Static(o),
            ty,
        }) if *o == b.home && ty.width == b.ty.width => plain += 1,
        Node::Call(c) => {
            plain += c
                .args
                .iter()
                .filter(|a| matches!(a, Arg::Address { addr: Addr::Static(o), .. } if *o == b.home))
                .count()
        }
        _ => {}
    });
    dpc_ir::visit_stmts(&f.body, &mut |s| {
        if let StmtKind::Store {
            addr: Addr::Static(o),
            value,
        } = &s.kind
        {
            if *o == b.home && value.ty().width == b.ty.width {
                plain += 1;
            }
        }
    });
    total > 0 && total == plain
}

/// Whether each candidate is assigned on some path before each read
/// (Apollo holds /com/fst's `unit`, assigned only on the `-u` path and
/// read under another test of that option; a read that no assignment
/// precedes on any path, which may want the variable's initial value, is
/// not seen held), statement by statement in execution order.  A bit per
/// candidate.
struct Flow<'a> {
    /// Each candidate's home and whether the body assigns it (then a call
    /// taking its address stores the register first, which reads it).
    homes: &'a [(i32, bool)],
    /// The candidates read where they may have no value.
    bad: u64,
}

impl Flow<'_> {
    fn bit(&self, o: i32) -> u64 {
        self.homes
            .iter()
            .position(|&(h, _)| h == o)
            .map_or(0, |k| 1 << k)
    }

    /// The candidates `e` reads, and those its calls write.
    fn expr(&self, e: &Expr) -> (u64, u64) {
        let (mut reads, mut writes) = (0, 0);
        super::walk_expr(e, &mut |n| self.node(n, &mut reads, &mut writes));
        (reads, writes)
    }

    fn cond(&self, c: &Cond) -> (u64, u64) {
        let (mut reads, mut writes) = (0, 0);
        super::walk_cond(c, &mut |n| self.node(n, &mut reads, &mut writes));
        (reads, writes)
    }

    fn node(&self, n: Node, reads: &mut u64, writes: &mut u64) {
        match n {
            Node::Expr(Expr::Load {
                addr: Addr::Static(o),
                ..
            }) => *reads |= self.bit(*o),
            Node::Call(c) => {
                for a in &c.args {
                    if let Arg::Address {
                        addr: Addr::Static(o),
                        writable,
                        ..
                    } = a
                    {
                        let k = self.bit(*o);
                        // Stored first when the body assigns it.
                        if self.homes.iter().any(|&(h, asg)| h == *o && asg) {
                            *reads |= k;
                        }
                        if *writable {
                            *writes |= k;
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// Check reads against `d` (the candidates with a value) and return
    /// the set after the writes.
    fn use_(&mut self, (reads, writes): (u64, u64), d: u64) -> u64 {
        self.bad |= reads & !d;
        d | writes
    }

    fn stmts(&mut self, body: &[Stmt], mut d: u64) -> u64 {
        for s in body {
            d = self.stmt(s, d);
        }
        d
    }

    fn stmt(&mut self, s: &Stmt, d: u64) -> u64 {
        match &s.kind {
            StmtKind::Store { addr, value } => {
                let d = self.use_(self.expr(value), d);
                let (r, w) = self.addr(addr);
                let d = self.use_((r, w), d);
                match addr {
                    Addr::Static(o) => d | self.bit(*o),
                    _ => d,
                }
            }
            StmtKind::If { cond, then_, else_ } => {
                let d = self.use_(self.cond(cond), d);
                self.stmts(then_, d) | self.stmts(else_, d)
            }
            StmtKind::While { cond, body } => {
                let d = self.use_(self.cond(cond), d);
                d | self.stmts(body, d)
            }
            StmtKind::Repeat { body, until } => {
                let after = self.stmts(body, d);
                // `exit` or `next` leave the body part way.
                let mut jumps = false;
                dpc_ir::visit_stmts(body, &mut |x| {
                    jumps |= matches!(x.kind, StmtKind::Exit | StmtKind::Next)
                });
                let at = if jumps { d } else { after };
                let at = match until {
                    Some(u) => self.use_(self.cond(u), at),
                    None => at,
                };
                at | after
            }
            StmtKind::For(l) => {
                let d = self.use_(self.expr(&l.from), d);
                let d = self.use_(self.expr(&l.to), d);
                // A held index has its value in the body (the loop's own
                // register).
                let inner = match &l.home {
                    Some(Addr::Static(o)) => d | self.bit(*o),
                    Some(h) => {
                        let x = self.addr(h);
                        self.use_(x, d)
                    }
                    None => d,
                };
                d | self.stmts(&l.body, inner)
            }
            StmtKind::Case {
                selector,
                arms,
                otherwise,
            } => {
                let d = self.use_(self.expr(selector), d);
                let mut out = match otherwise {
                    Some(o) => self.stmts(o, d),
                    None => d,
                };
                for a in arms {
                    out |= self.stmts(&a.body, d);
                }
                out
            }
            // A label a `goto` may reach from anywhere: every candidate
            // may have been assigned (/com/lvolfs's body, its failure
            // branch jumping to the outer loop's step, holds free D3,
            // total D2, j D4).
            StmtKind::Label(_) => {
                d | u64::MAX
                    .checked_shr(64 - self.homes.len() as u32)
                    .unwrap_or(0)
            }
            // Every other statement: its reads first, then its calls'
            // writes.
            _ => {
                let (mut reads, mut writes) = (0, 0);
                walk(std::slice::from_ref(s), &mut |n| {
                    self.node(n, &mut reads, &mut writes)
                });
                self.use_((reads, writes), d)
            }
        }
    }

    /// The candidates an address reads (an index or a pointer).
    fn addr(&self, a: &Addr) -> (u64, u64) {
        let (mut reads, mut writes) = (0, 0);
        super::walk_addr(a, &mut |n| self.node(n, &mut reads, &mut writes));
        (reads, writes)
    }
}

/// Clear [`Arg::Address::writable`] on the arguments of the held
/// variables of `g` ([`hold`]) whose value the body does not read again
/// before assigning it, so [`super::Selector::call`] does not read the
/// register back: /com/args reads `arg_len` back into D2 after
/// `cl_$get_arg` (0x82C6, read by the loop body) but not after the
/// `cl_$get_flag` before the loop (0x8246), whose value the loop test's
/// call writes again.  A backward liveness over the statements; `exit`,
/// `next`, `return` and labels keep every variable live.
pub(super) fn drop_dead_reloads(g: &mut Function) {
    let held: Vec<(i32, i32)> = g
        .body_statics
        .iter()
        .filter_map(|b| b.local.map(|l| (b.home, l)))
        .collect();
    if held.is_empty() {
        return;
    }
    // The variables the body assigns: a call taking one's address stores
    // the register first, a read of it ([`super::Selector::call`]).
    let mut assigned = 0u64;
    dpc_ir::visit_stmts(&g.body, &mut |st| {
        if let StmtKind::Store {
            addr: Addr::Frame(o),
            ..
        } = &st.kind
        {
            if let Some(k) = held.iter().position(|&(_, l)| l == *o) {
                assigned |= 1 << k;
            }
        }
    });
    let mut live = Live {
        held: &held,
        assigned,
        dead: Vec::new(),
    };
    live.stmts(&g.body, 0);
    let dead = live.dead;
    if dead.is_empty() {
        return;
    }
    for st in &mut g.body {
        dpc_ir::stmt_calls_mut(st, &mut |c| {
            let key = c as *const dpc_ir::Call;
            for a in &mut c.args {
                if let Arg::Address {
                    addr: Addr::Static(h),
                    writable,
                    ..
                } = a
                {
                    if dead.contains(&(key, *h)) {
                        *writable = false;
                    }
                }
            }
        });
    }
}

/// The backward liveness of [`drop_dead_reloads`]: a bit per held variable.
struct Live<'a> {
    /// Home and pseudo local of each held variable.
    held: &'a [(i32, i32)],
    /// The held variables the body assigns.
    assigned: u64,
    /// The calls (by address) and homes whose read-back is dead.
    dead: Vec<(*const dpc_ir::Call, i32)>,
}

const ALL: u64 = u64::MAX;

/// A call, by address, and the held variables' homes it may write.
type CallWrites = (*const dpc_ir::Call, Vec<i32>);

impl Live<'_> {
    fn bit_local(&self, o: i32) -> u64 {
        self.held
            .iter()
            .position(|&(_, l)| l == o)
            .map_or(0, |k| 1 << k)
    }

    fn bit_home(&self, o: i32) -> u64 {
        self.held
            .iter()
            .position(|&(h, _)| h == o)
            .map_or(0, |k| 1 << k)
    }

    /// What a part of a statement reads (its loads, and the store before
    /// a call taking an address, which reads the register) and what its
    /// calls write, with each call (by address) and the homes it may write.
    fn part(&self, visit: &mut dyn FnMut(&mut dyn FnMut(Node))) -> (u64, u64, Vec<CallWrites>) {
        let (mut reads, mut writes) = (0, 0);
        let mut calls: Vec<CallWrites> = Vec::new();
        visit(&mut |n| match n {
            Node::Expr(Expr::Load {
                addr: Addr::Frame(o),
                ..
            }) => reads |= self.bit_local(*o),
            Node::Call(c) => {
                let mut homes = Vec::new();
                for a in &c.args {
                    if let Arg::Address {
                        addr: Addr::Static(h),
                        writable,
                        ..
                    } = a
                    {
                        let k = self.bit_home(*h);
                        reads |= k & self.assigned;
                        if *writable && k != 0 {
                            writes |= k;
                            homes.push(*h);
                        }
                    }
                }
                calls.push((c as *const _, homes));
            }
            _ => {}
        });
        (reads, writes, calls)
    }

    /// Record the read-backs of `calls` dead where `after` lacks them.
    fn mark(&mut self, calls: &[CallWrites], after: u64) {
        for (c, homes) in calls {
            for &h in homes {
                if after & self.bit_home(h) == 0 {
                    self.dead.push((*c, h));
                }
            }
        }
    }

    fn stmts(&mut self, body: &[Stmt], mut out: u64) -> u64 {
        for s in body.iter().rev() {
            out = self.stmt(s, out);
        }
        out
    }

    /// A loop's live-in: `f(head_in)` gives the head's live-in from the
    /// live-in of the loop's start; iterated to a fixed point.
    fn fix(&mut self, mut f: impl FnMut(&mut Self, u64) -> u64) -> u64 {
        let mut x = 0;
        for _ in 0..66 {
            let n = f(self, x);
            if n == x {
                break;
            }
            x = n;
        }
        x
    }

    fn stmt(&mut self, s: &Stmt, out: u64) -> u64 {
        match &s.kind {
            StmtKind::Store {
                addr: Addr::Frame(o),
                value,
            } if self.bit_local(*o) != 0 => {
                let (r, _, calls) = self.part(&mut |v| super::walk_expr(value, v));
                let after = (out & !self.bit_local(*o)) | r;
                self.mark(&calls, after);
                after
            }
            StmtKind::If { cond, then_, else_ } => {
                let t = self.stmts(then_, out);
                let e = self.stmts(else_, out);
                let (r, w, calls) = self.part(&mut |v| super::walk_cond(cond, v));
                self.mark(&calls, t | e | r);
                ((t | e) & !w) | r
            }
            StmtKind::While { cond, body } => {
                let (r, w, calls) = self.part(&mut |v| super::walk_cond(cond, v));
                let head = self.fix(|me, head| {
                    let body_in = me.stmts(body, head);
                    (((body_in | out) & !w) | r) | head
                });
                let body_in = self.stmts(body, head);
                self.mark(&calls, body_in | out | r);
                head
            }
            StmtKind::Repeat { body, until } => {
                let (r, w, calls) = match until {
                    Some(u) => self.part(&mut |v| super::walk_cond(u, v)),
                    None => (0, 0, Vec::new()),
                };
                let start = self.fix(|me, start| {
                    let until_in = ((out | start) & !w) | r;
                    me.stmts(body, until_in) | start
                });
                self.mark(&calls, out | start | r);
                let until_in = ((out | start) & !w) | r;
                self.stmts(body, until_in);
                start
            }
            StmtKind::For(l) => {
                let start = self.fix(|me, start| me.stmts(&l.body, start | out) | start);
                let (r, _, calls) = self.part(&mut |v| {
                    super::walk_expr(&l.from, v);
                    super::walk_expr(&l.to, v);
                });
                self.mark(&calls, start | out | r);
                start | out | r
            }
            StmtKind::Case {
                selector,
                arms,
                otherwise,
            } => {
                let mut acc = match otherwise {
                    Some(o) => self.stmts(o, out),
                    None => out,
                };
                for a in arms {
                    acc |= self.stmts(&a.body, out);
                }
                let (r, w, calls) = self.part(&mut |v| super::walk_expr(selector, v));
                self.mark(&calls, acc | r);
                (acc & !w) | r
            }
            StmtKind::Exit
            | StmtKind::Next
            | StmtKind::Return
            | StmtKind::Label(_)
            | StmtKind::Goto(_) => ALL,
            _ => {
                let (r, w, calls) = self.part(&mut |v| walk(std::slice::from_ref(s), v));
                self.mark(&calls, out | r);
                (out & !w) | r
            }
        }
    }
}
