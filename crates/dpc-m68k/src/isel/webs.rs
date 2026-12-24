//! The webs of a variable a call may take the address of: its definitions
//! and the reads they reach, each a value of its own (bead
//! domain-pascal-cjlr4).
//!
//! Apollo's compiler holds each stretch of such a variable's life apart.
//! RING_$RCV_FROM_UNIT_PRIV stores both values it passes in the slot
//! (0xE76242 `move.l (576,A2),(-28,A6)`, 0xE7624A `clr.l (-28,A6)`) and
//! reads the one that comes back into D0 (0xE7626C); AST_$INIT computes
//! what it passes in D2 and stores it before the pushes (0xE2F094);
//! NAME_$DROP reads `out` values back right after the call (0xE4A2E8).

use super::{walk, walk_addr, walk_cond, walk_expr, Node};
use dpc_ir::{Addr, Arg, BinOp, Call, Cond, Expr, Function, Home, Stmt, StmtKind};
use std::collections::{HashMap, HashSet};

/// A definition, or a join of several.
#[derive(Default)]
struct Def {
    /// The definitions that meet here.
    from: Vec<usize>,
    /// An assignment of the body.
    assigned: bool,
    /// Read: whole, by an assignment of the variable itself, or by a call
    /// given the address.
    reads: usize,
    own: usize,
    passed: usize,
}

/// What [`webs`] found for one variable: the web of each reference, by
/// the address of its [`Addr`] in the body.
#[derive(Default)]
pub(super) struct Webs {
    /// A load or an assignment.
    pub refs: HashMap<*const Addr, usize>,
    /// A call's argument: the web whose value is passed, and the one the
    /// call defines.
    pub args: HashMap<*const Addr, (Option<usize>, Option<usize>)>,
    pub info: Vec<Web>,
    /// The web of the value at entry.
    pub entry: usize,
}

#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Web {
    /// Some definition is an assignment of the body.
    pub assigned: bool,
    /// Some read other than `x := x op y` and a call given the address.
    pub read: bool,
}

struct Walker {
    home: Home,
    addr: Addr,
    defs: Vec<Def>,
    refs: HashMap<*const Addr, usize>,
    args: HashMap<*const Addr, (Option<usize>, Option<usize>)>,
    exits: Vec<Vec<Option<usize>>>,
    nexts: Vec<Vec<Option<usize>>>,
}

/// The state at a point: not reached, or the definition in force (`None`
/// inside: no value yet).
type State = Option<Option<usize>>;

/// The webs of the variable at `home` in `f`'s body; `entry`: it has a
/// value at entry (a parameter).  `whole`: one web (the body has labels).
pub(super) fn webs(f: &Function, home: Home, entry: bool) -> Webs {
    let mut whole = false;
    dpc_ir::visit_stmts(&f.body, &mut |s| {
        whole |= matches!(s.kind, StmtKind::Label(_) | StmtKind::Goto(_))
    });
    let mut w = Walker {
        home,
        addr: home.addr(),
        defs: Vec::new(),
        refs: HashMap::new(),
        args: HashMap::new(),
        exits: Vec::new(),
        nexts: Vec::new(),
    };
    let start = entry.then(|| w.def(false));
    w.stmts(&f.body, Some(start));
    // The webs: what a read reaches is one.
    let n = w.defs.len();
    let mut root: Vec<usize> = (0..n).collect();
    fn find(root: &mut [usize], mut x: usize) -> usize {
        while root[x] != x {
            root[x] = root[root[x]];
            x = root[x];
        }
        x
    }
    let mut work: Vec<usize> = (0..n)
        .filter(|&d| w.defs[d].reads + w.defs[d].own + w.defs[d].passed > 0)
        .collect();
    let mut seen = vec![false; n];
    while let Some(d) = work.pop() {
        if std::mem::replace(&mut seen[d], true) {
            continue;
        }
        for &c in &w.defs[d].from {
            let (a, b) = (find(&mut root, c), find(&mut root, d));
            root[a] = b;
            work.push(c);
        }
    }
    if whole {
        for d in 1..n {
            let (a, b) = (find(&mut root, d), find(&mut root, 0));
            root[a] = b;
        }
    }
    let mut number: HashMap<usize, usize> = HashMap::new();
    let mut out = Webs::default();
    let mut web = |root: &mut [usize], info: &mut Vec<Web>, d: usize| {
        let r = find(root, d);
        *number.entry(r).or_insert_with(|| {
            info.push(Web::default());
            info.len() - 1
        })
    };
    for d in 0..n {
        let k = web(&mut root, &mut out.info, d);
        out.info[k].assigned |= w.defs[d].assigned;
        out.info[k].read |= w.defs[d].reads > 0;
    }
    if let Some(e) = start {
        out.entry = web(&mut root, &mut out.info, e);
    }
    for (&p, &d) in &w.refs {
        out.refs.insert(p, web(&mut root, &mut out.info, d));
    }
    for (&p, &(u, d)) in &w.args {
        let u = u.map(|u| web(&mut root, &mut out.info, u));
        let d = d.map(|d| web(&mut root, &mut out.info, d));
        out.args.insert(p, (u, d));
    }
    out
}

impl Walker {
    fn def(&mut self, assigned: bool) -> usize {
        self.defs.push(Def {
            assigned,
            ..Def::default()
        });
        self.defs.len() - 1
    }

    fn join(&mut self, a: State, b: State) -> State {
        match (a, b) {
            (None, x) | (x, None) => x,
            (Some(a), Some(b)) if a == b => Some(a),
            (Some(a), Some(b)) => {
                let j = self.def(false);
                self.defs[j].from.extend(a.into_iter().chain(b));
                Some(Some(j))
            }
        }
    }

    fn join_all(&mut self, mut s: State, more: Vec<Option<usize>>) -> State {
        for m in more {
            s = self.join(s, Some(m));
        }
        s
    }

    /// A part of a statement without control flow: its reads, then what
    /// its calls define.
    fn part(&mut self, st: State, own: bool, visit: &mut dyn FnMut(&mut dyn FnMut(Node))) -> State {
        self.part_of(st, own, false, visit)
    }

    /// The same; `plain`: see [`may_skip`].
    fn part_of(
        &mut self,
        st: State,
        own: bool,
        plain: bool,
        visit: &mut dyn FnMut(&mut dyn FnMut(Node)),
    ) -> State {
        let cur = st.flatten();
        let mut loads: Vec<*const Addr> = Vec::new();
        let mut args: Vec<(*const Addr, bool, bool)> = Vec::new();
        let (mut calls, mut inside) = (0, 0);
        let (home, addr) = (self.home, self.addr.clone());
        let skipped = may_skip(plain, visit);
        visit(&mut |n| match n {
            Node::Expr(Expr::Load { addr: a, .. }) if *a == addr => loads.push(a),
            Node::Call(c) => {
                calls += 1;
                let skip = skipped.contains(&(c as *const Call));
                for a in &c.args {
                    let mut v = |n: Node| {
                        if matches!(n, Node::Expr(Expr::Load { addr: a, .. }) if *a == addr) {
                            inside += 1;
                        }
                    };
                    match a {
                        Arg::Value { value, .. } | Arg::Temp { value, .. } => walk_expr(value, &mut v),
                        Arg::Address { addr, .. } => walk_addr(addr, &mut v),
                        Arg::Call { .. } => {}
                    }
                }
                for a in &c.args {
                    if let Arg::Address { addr, writable, .. } = a {
                        if Home::of(addr) == Some(home) {
                            args.push((addr, *writable, skip));
                        }
                    }
                }
            }
            _ => {}
        });
        // Of an assignment `x := x op y`, only that `x` is its own.
        let own = own && loads.len() == 1;
        for &p in &loads {
            if let Some(d) = cur {
                self.refs.insert(p, d);
                if own {
                    self.defs[d].own += 1;
                } else {
                    self.defs[d].reads += 1;
                }
            }
        }
        let mut out = cur;
        let mut skips = false;
        let written = args.iter().any(|a| a.1);
        // Several references around a call that writes the variable: one
        // register for all of them, the order of evaluation being the
        // selector's.
        let tied = written
            && if calls > 1 {
                loads.len() + args.len() > 1
            } else {
                loads.len() > inside
            };
        let mut all = cur;
        for (p, writable, skip) in args {
            if let Some(d) = cur {
                self.defs[d].passed += 1;
            }
            let back = writable.then(|| self.def(false));
            self.args.insert(p, (cur, back));
            if let Some(b) = back {
                if tied {
                    if let Some(a) = all {
                        self.defs[a].from.push(b);
                        self.defs[b].from.push(a);
                        self.defs[a].passed += 1;
                        self.defs[b].passed += 1;
                    }
                }
                all = Some(b);
                out = Some(b);
                skips |= skip;
            }
        }
        // A call the part may skip leaves the value before it in force.
        if skips {
            return self.join(st, st.map(|_| out));
        }
        st.map(|_| out)
    }

    fn cond(&mut self, c: &Cond, st: State) -> State {
        match c {
            Cond::Not(x) => self.cond(x, st),
            Cond::AndThen(a, b) | Cond::OrElse(a, b) => {
                let s = self.cond(a, st);
                let t = self.cond(b, s);
                self.join(s, t)
            }
            _ => self.part_of(st, false, plain_pair(c), &mut |v| walk_cond(c, v)),
        }
    }

    fn stmts(&mut self, body: &[Stmt], mut st: State) -> State {
        for s in body {
            st = self.stmt(s, st);
        }
        st
    }

    /// A loop's head: a join its ends are added to.
    fn head(&mut self, st: State) -> (State, usize) {
        let h = self.def(false);
        self.defs[h].from.extend(st.flatten());
        self.exits.push(Vec::new());
        self.nexts.push(Vec::new());
        (Some(Some(h)), h)
    }

    fn back(&mut self, h: usize, st: State) {
        if let Some(Some(d)) = st {
            if d != h {
                self.defs[h].from.push(d);
            }
        }
    }

    fn stmt(&mut self, s: &Stmt, st: State) -> State {
        match &s.kind {
            StmtKind::Store { addr, value } if *addr == self.addr => {
                // `x := x op y` alone does not keep x in a register.
                let own = matches!(value, Expr::Binary { op: BinOp::Add | BinOp::Sub, lhs, rhs, .. }
                    if matches!(&**lhs, Expr::Load { addr: a, .. } if a == addr)
                        || matches!(&**rhs, Expr::Load { addr: a, .. } if a == addr));
                self.part(st, own, &mut |v| walk_expr(value, v));
                let d = self.def(true);
                self.refs.insert(addr, d);
                st.map(|_| Some(d))
            }
            StmtKind::If { cond, then_, else_ } => {
                let s = self.cond(cond, st);
                let t = self.stmts(then_, s);
                let e = self.stmts(else_, s);
                self.join(t, e)
            }
            StmtKind::While { cond, body } => {
                let (st, h) = self.head(st);
                let c = self.cond(cond, st);
                let e = self.stmts(body, c);
                let n = self.nexts.pop().unwrap();
                let e = self.join_all(e, n);
                self.back(h, e);
                let x = self.exits.pop().unwrap();
                self.join_all(c, x)
            }
            StmtKind::Repeat { body, until } => {
                let (st, h) = self.head(st);
                let e = self.stmts(body, st);
                let n = self.nexts.pop().unwrap();
                let e = self.join_all(e, n);
                let e = match until {
                    Some(u) => self.cond(u, e),
                    None => e,
                };
                self.back(h, e);
                let x = self.exits.pop().unwrap();
                // `repeat ... until false` leaves by `exit` only; its end
                // joined too does no harm.
                self.join_all(e, x)
            }
            StmtKind::For(l) => {
                let st = self.part(st, false, &mut |v| {
                    walk_expr(&l.from, v);
                    walk_expr(&l.to, v);
                });
                let st = match &l.home {
                    Some(h) => self.part(st, false, &mut |v| walk_addr(h, v)),
                    None => st,
                };
                let (st, h) = self.head(st);
                let e = self.stmts(&l.body, st);
                let n = self.nexts.pop().unwrap();
                let e = self.join_all(e, n);
                self.back(h, e);
                let x = self.exits.pop().unwrap();
                self.join_all(st, x)
            }
            StmtKind::Case {
                selector,
                arms,
                otherwise,
            } => {
                let s = self.part(st, false, &mut |v| walk_expr(selector, v));
                let mut out = match otherwise {
                    Some(o) => self.stmts(o, s),
                    None => s,
                };
                for a in arms {
                    let e = self.stmts(&a.body, s);
                    out = self.join(out, e);
                }
                out
            }
            StmtKind::Exit => {
                if let (Some(d), Some(x)) = (st, self.exits.last_mut()) {
                    x.push(d);
                }
                None
            }
            StmtKind::Next => {
                if let (Some(d), Some(x)) = (st, self.nexts.last_mut()) {
                    x.push(d);
                }
                None
            }
            StmtKind::Return | StmtKind::Goto(_) => None,
            // One web for all ([`webs`]).
            StmtKind::Label(_) => Some(st.flatten().or(Some(self.def(false)))),
            _ => self.part(st, false, &mut |v| walk(std::slice::from_ref(s), v)),
        }
    }
}

/// Whether `c` is a plain `and` or `or`.
pub(super) fn plain_pair(c: &Cond) -> bool {
    matches!(c, Cond::And(..) | Cond::Or(..))
}

/// The calls, by address, that a part of a statement may not make: those
/// of the right operand of an `and then` or `or else`, and of either
/// operand of a plain `and` or `or`, which the selector may branch over
/// too (ref "And", pp. 4-18..4-19; bead domain-pascal-i8g0l).  `plain`:
/// the part is itself such an `and` or `or` ([`plain_pair`]).
pub(super) fn may_skip(plain: bool, visit: &mut dyn FnMut(&mut dyn FnMut(Node))) -> HashSet<*const Call> {
    fn all(c: &Cond, out: &mut HashSet<*const Call>) {
        walk_cond(c, &mut |n| {
            if let Node::Call(c) = n {
                out.insert(c);
            }
        });
    }
    fn cond(c: &Cond, out: &mut HashSet<*const Call>) {
        match c {
            Cond::Not(x) => cond(x, out),
            Cond::AndThen(a, b) | Cond::OrElse(a, b) => {
                cond(a, out);
                all(b, out);
            }
            Cond::And(..) | Cond::Or(..) => all(c, out),
            // Those inside its expressions come as nodes of their own.
            _ => {}
        }
    }
    let mut out = HashSet::new();
    visit(&mut |n| {
        match n {
            Node::Expr(Expr::Test(c)) => cond(c, &mut out),
            Node::Call(c) if plain => {
                out.insert(c);
            }
            _ => {}
        }
    });
    out
}

/// Whether some call of `f` stores the pseudo local `l` before it, and
/// whether one reads it back after.
pub(super) fn around_calls(f: &Function, l: i32) -> (bool, bool) {
    let (mut store, mut load) = (false, false);
    walk(&f.body, &mut |n| {
        if let Node::Call(Call { args, .. }) = n {
            for a in args {
                if let Arg::Address { held, .. } = a {
                    store |= held.store == Some(l);
                    load |= held.load == Some(l);
                }
            }
        }
    });
    (store, load)
}
