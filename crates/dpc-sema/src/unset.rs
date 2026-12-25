//! The functions that can return without their result set (the driver's
//! `--list-unset-results`; asked for by ../source, bead
//! domain-pascal-vabgd).  On the m68k such a function gives what D0 or A0
//! happens to hold, often the last call's result, and Apollo's callers rely
//! on it in places; on another target it is a stray value.
//!
//! A forward analysis over the checked tree, whose state is whether the
//! result has been set on every path so far.  Any assignment to a part of a
//! record result counts as setting it.  A routine nested in the function
//! sets the result where each of its own paths does.  A path ends at a call
//! that does not come back: of a routine declared `noreturn`, or of one of
//! the unit none of whose paths returns, or of `pgm_$exit` or `pfm_$signal`,
//! which Apollo's insert files do not declare so.  Another external routine
//! that never comes back is not known: a path through it is listed.

use std::collections::HashMap;

use dpc_syntax::ast::ForDir;
use dpc_syntax::Span;

use crate::program::*;

/// A function found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unset {
    pub routine: RoutineId,
    /// Nothing sets the result, on any path.
    pub never: bool,
    /// The `return` statements reached without it.
    pub returns: Vec<Span>,
    /// The end of the body is reached without it.
    pub end: bool,
}

/// Whether the result is set at a place: `None`, the place is not reached.
type State = Option<bool>;

fn join(a: State, b: State) -> State {
    match (a, b) {
        (None, x) | (x, None) => x,
        (Some(a), Some(b)) => Some(a && b),
    }
}

/// Every function of `p` with a body that can return without its result.
pub fn unset_results(p: &Program) -> Vec<Unset> {
    let ids: Vec<RoutineId> = (0..p.routines.len() as u32).map(RoutineId).collect();
    // What a call does to the state: `None`, it does not come back; whether
    // it sets the result looked at.  From "does not come back" down to a
    // fixed point.
    let mut calls: HashMap<RoutineId, State> = ids
        .iter()
        .map(|&id| {
            let r = &p.routines[id.0 as usize];
            let gone = r.options.noreturn || matches!(r.name.as_str(), "pgm_$exit" | "pfm_$signal");
            (id, if r.body.is_some() || gone { None } else { Some(false) })
        })
        .collect();
    settle(p, &ids, None, &mut calls);
    let mut out = Vec::new();
    for &id in &ids {
        let r = &p.routines[id.0 as usize];
        if r.result.is_none() || r.body.is_none() {
            continue;
        }
        let inner = descendants(p, id);
        let mut own = calls.clone();
        for i in &inner {
            own.insert(*i, None);
        }
        settle(p, &inner, Some(id), &mut own);
        let mut w = Walk::new(p, id, Some(id), &own);
        w.run();
        if w.returns.is_empty() && !w.end {
            continue;
        }
        let never = !w.sets && !inner.iter().any(|&i| {
            let mut n = Walk::new(p, i, Some(id), &own);
            n.run();
            n.sets
        });
        out.push(Unset { routine: id, never, returns: w.returns, end: w.end });
    }
    out.sort_by_key(|u| p.routines[u.routine.0 as usize].span.lo);
    out
}

/// The routines nested in `id`, at any depth.
fn descendants(p: &Program, id: RoutineId) -> Vec<RoutineId> {
    let mut out = p.routines[id.0 as usize].nested.clone();
    let mut i = 0;
    while i < out.len() {
        out.extend(p.routines[out[i].0 as usize].nested.iter().copied());
        i += 1;
    }
    out
}

/// `calls` of the routines `ids` for the result of `target`, brought to a
/// fixed point: an entry only ever goes from `None` to true to false.
fn settle(p: &Program, ids: &[RoutineId], target: Option<RoutineId>, calls: &mut HashMap<RoutineId, State>) {
    loop {
        let mut changed = false;
        for &id in ids {
            let r = &p.routines[id.0 as usize];
            if r.body.is_none() || r.options.noreturn {
                continue;
            }
            let mut w = Walk::new(p, id, target, calls);
            let s = w.run();
            if calls[&id] != s {
                calls.insert(id, s);
                changed = true;
            }
        }
        if !changed {
            return;
        }
    }
}

struct Loop {
    exit: State,
    next: State,
}

struct Walk<'a> {
    p: &'a Program,
    body: &'a Block,
    /// The function whose result is looked at.
    target: Option<RoutineId>,
    calls: &'a HashMap<RoutineId, State>,
    /// The state at each label, by the jumps to it.
    labels: HashMap<String, State>,
    /// The labels that a nested routine jumps to: any call may.
    outer: Vec<String>,
    /// The `with` records that are the result or a part of it.
    withs: Vec<WithId>,
    loops: Vec<Loop>,
    st: State,
    /// The state at the returns.
    out: State,
    sets: bool,
    returns: Vec<Span>,
    end: bool,
}

impl<'a> Walk<'a> {
    fn new(p: &'a Program, id: RoutineId, target: Option<RoutineId>, calls: &'a HashMap<RoutineId, State>) -> Self {
        let body = p.routines[id.0 as usize].body.as_ref().expect("a routine with a body");
        let mut outer = Vec::new();
        for d in descendants(p, id) {
            if let Some(b) = &p.routines[d.0 as usize].body {
                gotos(&b.stmts, &mut outer);
            }
        }
        Walk {
            p,
            body,
            target,
            calls,
            labels: HashMap::new(),
            outer,
            withs: Vec::new(),
            loops: Vec::new(),
            st: None,
            out: None,
            sets: false,
            returns: Vec::new(),
            end: false,
        }
    }

    /// The state at the body's returns.
    fn run(&mut self) -> State {
        let body = self.body;
        loop {
            let before = self.labels.clone();
            self.st = Some(false);
            self.out = None;
            self.returns.clear();
            self.stmts(&body.stmts);
            self.end = self.st == Some(false);
            self.out = join(self.out, self.st);
            if self.labels == before {
                return self.out;
            }
        }
    }

    fn stmts(&mut self, body: &[Stmt]) {
        body.iter().for_each(|s| self.stmt(s));
    }

    fn jump(&mut self, label: &str) {
        let s = self.labels.entry(label.to_string()).or_insert(None);
        *s = join(*s, self.st);
    }

    /// `body` once or more, from the state at its head; the state at its
    /// end, `next` included, and that at its `exit`s.
    fn round(&mut self, body: &mut dyn FnMut(&mut Self)) -> (State, State) {
        let mut head = self.st;
        loop {
            self.st = head;
            self.loops.push(Loop { exit: None, next: None });
            body(self);
            let l = self.loops.pop().expect("pushed above");
            let end = join(self.st, l.next);
            // Into the body by a label, and round again.
            let again = join(head, end);
            if again == head {
                return (end, l.exit);
            }
            head = again;
        }
    }

    fn stmt(&mut self, s: &Stmt) {
        match &s.kind {
            StmtKind::Empty => {}
            StmtKind::Labeled { label, stmt } => {
                self.st = join(self.st, self.labels.get(label).copied().flatten());
                self.stmt(stmt);
            }
            StmtKind::Assign { target, value } => {
                self.expr(value);
                self.expr(target);
                self.set(target);
            }
            StmtKind::Call(c) => self.call(c),
            StmtKind::Builtin { args, .. } => {
                for a in args {
                    self.expr(a);
                    self.set(a);
                }
            }
            StmtKind::Compound(b) => self.stmts(&b.stmts),
            StmtKind::If { cond, then_branch, else_branch } => {
                self.expr(cond);
                let at = self.st;
                let known = truth(cond);
                self.st = if known == Some(false) { None } else { at };
                self.stmt(then_branch);
                let then = self.st;
                self.st = if known == Some(true) { None } else { at };
                if let Some(e) = else_branch {
                    self.stmt(e);
                }
                self.st = join(then, self.st);
            }
            StmtKind::Case { expr, arms, otherwise } => {
                self.expr(expr);
                let at = self.st;
                let mut out = None;
                for a in arms {
                    self.st = at;
                    self.stmt(&a.stmt);
                    out = join(out, self.st);
                }
                self.st = at;
                match otherwise {
                    Some(b) => self.stmts(b),
                    // A label for each value of the selector's type.
                    None if self.covers(expr, arms) => self.st = None,
                    None => {}
                }
                self.st = join(out, self.st);
            }
            StmtKind::While { cond, body } => {
                let mut left = None;
                let (_, exit) = self.round(&mut |w| {
                    w.expr(cond);
                    left = if truth(cond) == Some(true) { None } else { w.st };
                    if truth(cond) == Some(false) {
                        w.st = None;
                    }
                    w.stmt(body);
                });
                self.st = join(left, exit);
            }
            StmtKind::Repeat { body, cond } => {
                let mut left = None;
                let (_, exit) = self.round(&mut |w| {
                    w.stmts(body);
                    // `next` goes to the test.
                    let next = w.loops.last_mut().expect("in a loop").next.take();
                    w.st = join(w.st, next);
                    w.expr(cond);
                    left = if truth(cond) == Some(false) { None } else { w.st };
                    if truth(cond) == Some(true) {
                        w.st = None;
                    }
                });
                self.st = join(left, exit);
            }
            StmtKind::For { from, to, dir, body, .. } => {
                self.expr(from);
                self.expr(to);
                let at = self.st;
                let bounds = (ordinal(from), ordinal(to));
                let once = match (bounds, dir) {
                    ((Some(a), Some(b)), ForDir::To) => a <= b,
                    ((Some(a), Some(b)), ForDir::Downto) => a >= b,
                    _ => false,
                };
                let (end, exit) = self.round(&mut |w| w.stmt(body));
                self.st = join(join(end, exit), if once { None } else { at });
            }
            StmtKind::With { items, body } => {
                let n = self.withs.len();
                for (id, e) in items {
                    self.expr(e);
                    if self.part(e) {
                        self.withs.push(*id);
                    }
                }
                self.stmt(body);
                self.withs.truncate(n);
            }
            StmtKind::Goto(l) => {
                self.jump(l);
                self.st = None;
            }
            StmtKind::Exit => {
                if let Some(l) = self.loops.last_mut() {
                    l.exit = join(l.exit, self.st);
                }
                self.st = None;
            }
            StmtKind::Next => {
                if let Some(l) = self.loops.last_mut() {
                    l.next = join(l.next, self.st);
                }
                self.st = None;
            }
            StmtKind::Return => {
                if self.st == Some(false) {
                    self.returns.push(s.span);
                }
                self.out = join(self.out, self.st);
                self.st = None;
            }
        }
    }

    fn covers(&self, e: &Expr, arms: &[CaseArm]) -> bool {
        let Some((lo, hi)) = self.p.types.ordinal_range(e.ty) else {
            return false;
        };
        let mut all: Vec<i64> = arms
            .iter()
            .flat_map(|a| a.labels.iter().copied())
            .filter(|v| (lo..=hi).contains(v))
            .collect();
        all.sort_unstable();
        all.dedup();
        hi.checked_sub(lo).is_some_and(|n| all.len() as i64 == n + 1)
    }

    /// Whether the designator `e` is the result or a part of it.
    fn part(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Result { routine, .. } => Some(*routine) == self.target,
            ExprKind::WithRecord(w) => self.withs.contains(w),
            ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => self.part(base),
            ExprKind::Transfer(x) => self.part(x),
            _ => false,
        }
    }

    fn set(&mut self, e: &Expr) {
        if self.part(e) {
            self.sets = true;
            self.st = self.st.map(|_| true);
        }
    }

    fn call(&mut self, c: &Call) {
        if let Callee::Pointer(e) = &c.callee {
            self.expr(e);
        }
        for a in &c.args {
            self.expr(&a.expr);
        }
        for l in self.outer.clone() {
            self.jump(&l);
        }
        // A part of the result as an argument: the callee may set it.
        for a in &c.args {
            self.set(&a.expr);
        }
        if let Callee::Routine(r) = &c.callee {
            self.st = match (self.st, self.calls[r]) {
                (Some(a), Some(b)) => Some(a || b),
                _ => None,
            };
        }
    }

    /// `e` evaluated: only its calls matter.
    fn expr(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Const
            | ExprKind::Var { .. }
            | ExprKind::Result { .. }
            | ExprKind::WithRecord(_)
            | ExprKind::RoutineAddr(_) => {}
            ExprKind::Field { base: x, .. }
            | ExprKind::Deref(x)
            | ExprKind::Unary { operand: x, .. }
            | ExprKind::Transfer(x) => self.expr(x),
            ExprKind::Index { base, index, .. } => {
                self.expr(base);
                self.expr(index);
            }
            ExprKind::Binary { lhs, rhs, .. } => {
                self.expr(lhs);
                // The right operand may not be evaluated.
                let at = self.st;
                self.expr(rhs);
                self.st = join(at, self.st);
            }
            ExprKind::SetCons(items) => {
                for (a, b) in items {
                    self.expr(a);
                    if let Some(b) = b {
                        self.expr(b);
                    }
                }
            }
            ExprKind::Call(c) => self.call(c),
            ExprKind::Builtin { args, .. } => args.iter().for_each(|a| self.expr(a)),
        }
    }
}

fn ordinal(e: &Expr) -> Option<i64> {
    e.value.as_ref().and_then(|v| v.ordinal())
}

fn truth(e: &Expr) -> Option<bool> {
    ordinal(e).map(|v| v != 0)
}

/// The labels the `goto`s of `body` name.
fn gotos(body: &[Stmt], out: &mut Vec<String>) {
    for s in body {
        match &s.kind {
            StmtKind::Goto(l) => out.push(l.clone()),
            StmtKind::Labeled { stmt: b, .. }
            | StmtKind::While { body: b, .. }
            | StmtKind::For { body: b, .. }
            | StmtKind::With { body: b, .. } => gotos(std::slice::from_ref(b), out),
            StmtKind::Compound(b) => gotos(&b.stmts, out),
            StmtKind::Repeat { body, .. } => gotos(body, out),
            StmtKind::If { then_branch, else_branch, .. } => {
                gotos(std::slice::from_ref(then_branch), out);
                if let Some(e) = else_branch {
                    gotos(std::slice::from_ref(e), out);
                }
            }
            StmtKind::Case { arms, otherwise, .. } => {
                arms.iter().for_each(|a| gotos(std::slice::from_ref(&a.stmt), out));
                if let Some(b) = otherwise {
                    gotos(b, out);
                }
            }
            _ => {}
        }
    }
}
