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
//! variable must have a value in its register before any read (assigned,
//! or written by a call through its address, on every path to the read);
//! a body with labels keeps all of them in memory.

use super::{addrs_mut, walk, Node};
use dpc_ir::{Addr, Arg, BodyStatic, Cond, Expr, Function, Stmt, StmtKind, ValueParam};

/// The candidates of `f` ([`Function::body_statics`]) that every reference
/// of the body allows to hold, and that have a value before every read:
/// indexes into `f.body_statics`.
pub(super) fn candidates(f: &Function) -> Vec<usize> {
    if f.body_statics.is_empty() || f.body_statics.len() > 64 {
        return Vec::new();
    }
    let mut labels = false;
    dpc_ir::visit_stmts(&f.body, &mut |s| {
        labels |= matches!(s.kind, StmtKind::Label(_) | StmtKind::Goto(_));
    });
    if labels {
        return Vec::new();
    }
    let shape: Vec<bool> = f.body_statics.iter().map(|b| plain_refs(f, b)).collect();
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
    g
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

/// Whether each candidate has a value in its register before each read,
/// statement by statement in execution order.  A bit per candidate.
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
                self.stmts(then_, d) & self.stmts(else_, d)
            }
            StmtKind::While { cond, body } => {
                let d = self.use_(self.cond(cond), d);
                self.stmts(body, d);
                d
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
                if jumps {
                    d
                } else {
                    at
                }
            }
            StmtKind::For(l) => {
                let d = self.use_(self.expr(&l.from), d);
                let d = self.use_(self.expr(&l.to), d);
                if let Some(h) = &l.home {
                    let x = self.addr(h);
                    self.use_(x, d);
                }
                self.stmts(&l.body, d);
                d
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
                    out &= self.stmts(&a.body, d);
                }
                out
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
