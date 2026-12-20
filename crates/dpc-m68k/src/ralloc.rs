//! Which registers the original's back end gives a routine's variables
//! (Rev 8.89; bead domain-pascal-e5akw).
//!
//! The allocator is the one in DOMAIN C 6.9's cc.m68k, as domain-c rebuilt
//! it (addresses in cc.m68k): live ranges from the definitions that meet at
//! a use (reg_life), costs (reg_cost_68k 0x0C5D4A), the scratch registers
//! each statement needs (reg_save 0x0ECEFE) and priority colouring
//! (reg_color_68k 0x0C5772).  Apollo Pascal of the same release shares the
//! back end; what differs was measured against cc.a88k and cc.m68k, which
//! it compiled (docs/register-model.md, part C).
//!
//! A pointer, and a variable dereferenced anywhere, wants an address
//! register.  One gets a data register when, at some statement of its
//! range, no address register is left once the statement's scratch
//! registers are counted: `x^.f := y^.g` needs three of the five.
//!
//! Variables only: the original's common subexpressions, constants and
//! strength reduction temporaries compete for the same registers and are
//! not modelled, so that a range here may get a register the original had
//! given to one of those.

use dpc_ir::{
    Addr, Arg, BinOp, Call, Callee, Cond, Expr, Function, LinkArg, Scalar, Sign, Stmt, StmtKind,
    UnOp, Width,
};
use std::collections::HashMap;

/// A set of registers: D0..D7 are 0..7, A0..A7 8..15, FP0..FP7 16..23; the
/// markers 24..26 stand for a data scratch register more, 27..29 for an
/// address one.
type Regs = u32;
const fn r(bits: &[u32]) -> Regs {
    let mut m = 0;
    let mut i = 0;
    while i < bits.len() {
        m |= 1 << bits[i];
        i += 1;
    }
    m
}
/// One data scratch register, one address one.
const D1: Regs = r(&[24]);
const A1: Regs = r(&[27]);
/// What a call destroys.
const CALL: Regs = r(&[0, 1, 8, 9, 16, 17]);
/// The four scratch registers of an operator without a rule of its own.
const MISC: Regs = r(&[24, 25, 27, 28]);
/// Every register the allocator may give and every marker.
const ALL: Regs = 0xFFFF_1FFF;
const DATA: Regs = 0x0700_00FF;
const ADDR: Regs = 0x3800_1F00;
const MARKERS: Regs = 0xFF00_0000;

/// A statement: jumps count too, as in the original's numbering.
#[derive(Debug, Default, Clone)]
struct S {
    uses: Vec<usize>,
    defs: Vec<usize>,
    /// `use_def_ob`: a call's effect on the variables passed by address.
    by_call: bool,
    /// Those of `uses` that push the variable as an argument.
    pushes: Vec<usize>,
    /// The scratch registers it takes (`registers_consumed_by_*`).
    cons: Regs,
    /// Loops around it.
    depth: i64,
    falls: bool,
    to: Vec<usize>,
    /// A jump: nothing is evaluated.
    empty: bool,
    /// The held copies it names ([`B::homes`]).
    copies: Vec<i32>,
}

#[derive(Debug, Clone)]
struct Var {
    offset: i32,
    pointer: bool,
    /// Dereferenced somewhere in the routine.
    deref: bool,
    param: bool,
    /// Passed by address: the slot holds the address.
    by_ref: bool,
    /// Address taken other than by a call.
    exposed: bool,
}

/// A live range and the register it gets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    /// The variable, by its frame offset.
    pub offset: i32,
    /// D0..D7 as 0..7, A0..A4 as 8..12; None: the variable's memory.
    pub reg: Option<u32>,
    /// The range begins at the routine's entry (a parameter's).
    pub at_entry: bool,
}

/// The routine as statements, built from its IR.
struct B {
    vars: Vec<Var>,
    at: HashMap<i32, usize>,
    s: Vec<S>,
    cur: S,
    labels: Vec<usize>,
    users: HashMap<u32, usize>,
    depth: i64,
    loops: Vec<(usize, usize)>,
    end: usize,
    result: Option<usize>,
    /// The copies of a variable the body holds in registers of their own
    /// ([`dpc_ir::BodyStatic`]), with the variable: one to the original.
    homes: Vec<(i32, usize)>,
    /// The variables the current statement's calls take by address: used
    /// before it, assigned after it where the routine may write them
    /// (`add_use_defs_for_call_site`).
    pre: Vec<usize>,
    post: Vec<usize>,
    /// The statement that defines each parameter on entry.
    entry: HashMap<usize, usize>,
}

/// `s` added to `regs`, and as many markers of each class again: an
/// operand's scratch registers are held while the operator's other ones are
/// used (`resolve_temp_reg_consumption_overlap`, 0x0EC024).
fn overlap(regs: &mut Regs, s: Regs) {
    if s == 0 {
        return;
    }
    *regs |= s;
    for (class, all) in [(r(&[27, 28, 29]), 27..30), (r(&[24, 25, 26]), 24..27)] {
        let mut n = (s & class).count_ones();
        for b in all {
            if n > 0 && *regs & (1 << b) == 0 {
                *regs |= 1 << b;
                n -= 1;
            }
        }
    }
}

/// The scratch register of an assignment of `e`: a data one for a constant
/// (registers_consumed_by_assign_operator).
fn constant(e: &Expr) -> Regs {
    if matches!(e, Expr::Const { .. }) {
        D1
    } else {
        0
    }
}

/// The scratch registers of a conversion of `e`: one of each class where
/// it is a variable (`value_top`, registers_consumed_by_tree_operator).
fn conversion(e: &Expr) -> Regs {
    match e {
        Expr::Load { .. } => D1 | A1,
        _ => D1,
    }
}

impl B {
    fn declare(&mut self, offset: i32, pointer: bool, param: bool) {
        if self.at.contains_key(&offset) {
            return;
        }
        self.at.insert(offset, self.vars.len());
        self.vars.push(Var {
            offset,
            pointer,
            deref: false,
            param,
            by_ref: false,
            exposed: false,
        });
    }
    fn label(&mut self) -> usize {
        self.labels.push(usize::MAX);
        self.labels.len() - 1
    }
    fn place(&mut self, l: usize) {
        self.labels[l] = self.s.len();
        // A label is a statement of its own.
        let cur = std::mem::take(&mut self.cur);
        let i = self.emit1(0, true, vec![]);
        self.s[i].empty = true;
        self.cur = cur;
    }
    /// A `use_def_ob` of `v`, outside the current statement.
    fn aside(&mut self, v: usize, def: bool) {
        let cur = std::mem::take(&mut self.cur);
        self.cur.by_call = true;
        if def {
            self.cur.defs.push(v);
        } else {
            self.cur.uses.push(v);
        }
        self.emit1(0, true, vec![]);
        self.cur = cur;
    }
    fn emit(&mut self, cons: Regs, falls: bool, to: Vec<usize>) -> usize {
        for v in std::mem::take(&mut self.pre) {
            self.aside(v, false);
        }
        let post = std::mem::take(&mut self.post);
        let branch = !to.is_empty() || !falls;
        if branch {
            post.iter().for_each(|v| self.aside(*v, true));
        }
        let i = self.emit1(cons, falls, to);
        if !branch {
            post.iter().for_each(|v| self.aside(*v, true));
        }
        i
    }
    fn emit1(&mut self, cons: Regs, falls: bool, to: Vec<usize>) -> usize {
        let mut s = std::mem::take(&mut self.cur);
        s.cons = cons;
        s.depth = self.depth;
        s.falls = falls;
        s.to = to;
        self.s.push(s);
        self.s.len() - 1
    }
    fn jump(&mut self, l: usize) {
        let i = self.emit(0, false, vec![l]);
        self.s[i].empty = true;
    }
    fn var(&mut self, o: i32) -> Option<usize> {
        if self.homes.iter().any(|h| h.0 == o) {
            self.cur.copies.push(o);
        }
        self.at.get(&o).copied()
    }

    /// The scratch registers an address takes (`registers_consumed_by_
    /// object` of the designator), its variables' uses noted.
    fn addr(&mut self, a: &Addr) -> Regs {
        match a {
            Addr::Frame(o) => {
                if let Some(v) = self.var(*o) {
                    self.cur.uses.push(v);
                }
                0
            }
            Addr::Enclosing(_) => {
                let v = self.var(LINK);
                self.cur.uses.extend(v);
                0
            }
            // An address register for a variable beyond the reach of a
            // displacement or in a section of its own (`xdynm_vat` ..
            // `xextrndef_vat`, `sect_vat`).
            Addr::OtherStatic { .. } | Addr::Symbol { .. } => A1,
            Addr::Const(_) | Addr::Static(_) => 0,
            Addr::Indirect { base, .. } => A1 | self.base(base),
            Addr::Index {
                base, index, scale, ..
            } => {
                let b = match &**base {
                    Addr::Frame(_) => 0,
                    b => self.addr(b),
                };
                let mut i = self.expr(index);
                if !matches!(**index, Expr::Const { .. }) {
                    if index.ty().width != Width::Long {
                        i = self.tree(D1, &[i]);
                    }
                    if scale.is_power_of_two() {
                        if *scale > 1 {
                            i = self.tree(D1, &[i]);
                        }
                    } else {
                        i = self.tree(MISC, &[i]);
                    }
                }
                b | i | D1 | A1
            }
            Addr::Volatile { addr, .. } => self.addr(addr),
        }
    }
    fn base(&mut self, e: &Expr) -> Regs {
        if let Expr::Load {
            addr: Addr::Frame(o),
            ..
        } = e
        {
            if let Some(v) = self.var(*o) {
                self.vars[v].deref = true;
            }
        }
        self.expr(e)
    }
    /// `e` as a `ty`.  Sign-extended (`extend_top`), an operator of one data
    /// scratch register; otherwise (`value_top`) the conversion's registers
    /// and `e`'s are not held together
    /// (`assert_tree_result_depends_on_operands`, 0x0ECEB6).
    fn convert(&mut self, e: &Expr, ty: Scalar) -> Regs {
        let a = self.expr(e);
        if (ty.width as u8) > (e.ty().width as u8) && e.ty().sign == Sign::Signed {
            self.tree(D1, &[a])
        } else {
            a | conversion(e)
        }
    }
    fn tree(&mut self, op: Regs, kids: &[Regs]) -> Regs {
        let mut a = 0;
        for k in kids {
            overlap(&mut a, *k);
        }
        op | a
    }
    fn expr(&mut self, e: &Expr) -> Regs {
        match e {
            Expr::Const { .. } => 0,
            Expr::Load { addr, .. } => self.addr(addr),
            Expr::Bits { addr, .. } => {
                let a = self.addr(addr);
                self.tree(MISC, &[a])
            }
            Expr::BitElem { array, index, .. } => {
                let a = self.addr(array) | A1;
                let i = self.expr(index);
                self.tree(r(&[24, 25, 26, 27, 28]), &[i, a])
            }
            Expr::SetMember { elem, set, .. } => {
                let k = matches!(**elem, Expr::Const { .. });
                let i = self.expr(elem);
                let a = self.expr(set);
                self.tree(if k { 0 } else { r(&[24, 25, 26, 27, 28]) }, &[i, a])
            }
            Expr::SetMemberAt { elem, set, .. } => {
                let k = matches!(**elem, Expr::Const { .. });
                let i = self.expr(elem);
                let a = self.addr(set);
                self.tree(if k { 0 } else { r(&[24, 25, 26, 27, 28]) }, &[i, a])
            }
            Expr::SetOp { lhs, rhs, .. } => {
                let a = self.expr(lhs);
                let b = self.expr(rhs);
                self.tree(D1, &[a, b])
            }
            Expr::SetOf { elem, .. } => {
                let a = self.expr(elem);
                self.tree(MISC, &[a])
            }
            Expr::AddrOf(a) => {
                // `addr` of a by-address parameter or a part of it: its slot
                // keeps it (`opt_livevar`'s `varcheck` gives the operand
                // flag 3, and `compute_costs` gives such a range no
                // register): cc.a88k MEM_$OPEN_POOL 0x6B134 `name` in
                // (12,A6), c_syntax's DECLARATION, (16,A6) 24 times.
                if let Addr::Indirect { base, .. } = a {
                    if let Expr::Load { addr: Addr::Frame(o), .. } = &**base {
                        if let Some(v) = self.var(*o).filter(|&v| self.vars[v].by_ref) {
                            self.vars[v].exposed = true;
                        }
                    }
                }
                if let Addr::Frame(o) = a {
                    if let Some(v) = self.var(*o) {
                        self.vars[v].exposed = true;
                    }
                }
                let a = self.addr(a);
                self.tree(A1, &[a])
            }
            Expr::Binary { op, lhs, rhs, ty } => {
                let a = self.expr(lhs);
                let b = self.expr(rhs);
                let long = ty.width == Width::Long;
                let k = matches!(**rhs, Expr::Const { .. });
                // By a power of two: a shift or a mask by now (cc.a88k
                // 0x210B5A `addq.l #1,D1; lsr.l #1,D1`).
                let pow = matches!(**rhs, Expr::Const { value, .. }
                    if value > 0 && value & (value - 1) == 0);
                let o = match op {
                    BinOp::Mul | BinOp::Div | BinOp::Mod if pow => D1,
                    BinOp::Add | BinOp::Sub | BinOp::And | BinOp::Or => {
                        if ty.pointer {
                            A1
                        } else {
                            D1
                        }
                    }
                    BinOp::Mul if long => MISC | r(&[0, 8]),
                    BinOp::Mul => MISC,
                    BinOp::Div => MISC | r(&[0, 8]),
                    BinOp::Mod if long => r(&[24, 25]) | CALL,
                    BinOp::Mod => r(&[24, 25]),
                    BinOp::Xor | BinOp::Shl | BinOp::Shr | BinOp::Ashr => {
                        if k {
                            D1
                        } else {
                            r(&[24, 25])
                        }
                    }
                    BinOp::Min | BinOp::Max => MISC,
                };
                self.tree(o, &[a, b])
            }
            Expr::Unary { op, operand, .. } => {
                let a = self.expr(operand);
                let o = match op {
                    UnOp::Neg | UnOp::Not => D1,
                    _ => MISC,
                };
                self.tree(o, &[a])
            }
            Expr::Convert { value, ty, .. } => self.convert(value, *ty),
            Expr::SetSr(x) => self.expr(x) | D1,
            Expr::Call { call, .. } => self.call(call),
            Expr::Test(c) => self.value_cond(c),
        }
    }
    fn call(&mut self, c: &Call) -> Regs {
        let mut regs = CALL;
        if matches!(c.link, Some(LinkArg::OwnLink | LinkArg::Outer(_))) {
            let v = self.var(LINK);
            self.cur.uses.extend(v);
        }
        for a in &c.args {
            regs |= match a {
                Arg::Value { value, .. } | Arg::Temp { value, .. } => {
                    if let Expr::Load {
                        addr: Addr::Frame(o),
                        ..
                    } = value
                    {
                        let v = self.var(*o);
                        self.cur.pushes.extend(v);
                    }
                    self.expr(value)
                }
                Arg::Address { addr, writable, .. } => {
                    if let Addr::Frame(o) = addr {
                        if let Some(v) = self.var(*o) {
                            self.pre.push(v);
                            if *writable {
                                self.post.push(v);
                            }
                        }
                        0
                    } else {
                        self.addr(addr)
                    }
                }
                Arg::Call { call, .. } => self.call(call),
            };
        }
        if let Callee::Pointer(e) = &c.callee {
            regs |= self.base(e) | A1;
        }
        regs
    }
    /// A condition evaluated whole.
    fn value_cond(&mut self, c: &Cond) -> Regs {
        match c {
            Cond::Compare { lhs, rhs, .. } => {
                let a = self.expr(lhs);
                let b = self.expr(rhs);
                let p = |e: &Expr| {
                    matches!(e, Expr::Load{ty,..} | Expr::Binary{ty,..} | Expr::Call{ty,..} if ty.pointer)
                };
                let o = if p(lhs) || p(rhs) { D1 | A1 } else { D1 };
                self.tree(o, &[a, b])
            }
            Cond::Test(e) | Cond::Odd(e) => self.expr(e),
            Cond::Not(c) => self.value_cond(c),
            Cond::AndThen(a, b) | Cond::OrElse(a, b) | Cond::And(a, b) | Cond::Or(a, b) => {
                let a = self.value_cond(a);
                let b = self.value_cond(b);
                self.tree(D1, &[a, b])
            }
            Cond::Block { lhs, rhs, .. } => {
                let a = self.addr(lhs);
                let b = self.addr(rhs);
                self.tree(r(&[24, 25, 26, 27, 28]), &[a, b])
            }
            Cond::SetEmpty { set, .. } => {
                let a = self.addr(set);
                self.tree(r(&[24, 25, 26, 27, 28]), &[a])
            }
        }
    }
    /// Branches on `c`: to `t` when true, `f` when false; the one that is
    /// None falls through.
    fn branch(&mut self, c: &Cond, t: Option<usize>, f: Option<usize>) {
        match c {
            Cond::Not(c) => self.branch(c, f, t),
            Cond::AndThen(a, b) => {
                let past = f.unwrap_or_else(|| self.label());
                self.branch(a, None, Some(past));
                self.branch(b, t, f);
                if f.is_none() {
                    self.place(past);
                }
            }
            Cond::OrElse(a, b) => {
                let past = t.unwrap_or_else(|| self.label());
                self.branch(a, Some(past), None);
                self.branch(b, t, f);
                if t.is_none() {
                    self.place(past);
                }
            }
            c => {
                let k = self.value_cond(c);
                let to: Vec<usize> = t.into_iter().chain(f).collect();
                let falls = to.len() < 2;
                self.emit(k, falls, to);
            }
        }
    }
    fn store(&mut self, a: &Addr, kids: &[Regs], op: Regs) {
        let mut c = op;
        for k in kids {
            overlap(&mut c, *k);
        }
        let mut l = 0;
        match a {
            Addr::Frame(o) => {
                if let Some(v) = self.var(*o) {
                    self.cur.defs.push(v);
                }
            }
            a => l = self.addr(a),
        }
        overlap(&mut c, l);
        self.emit(c, true, vec![]);
    }
    fn copy(&mut self, dst: &Addr, src: &Addr, bytes: i64, unit: i64) {
        let (rem, n) = (bytes % unit, bytes / unit - 1);
        let op = if n < 0 || n == 1 && rem == 0 || n == 0 && rem <= 2 {
            D1 | A1
                | if matches!(dst, Addr::Frame(_)) {
                    0
                } else {
                    r(&[25, 28])
                }
        } else if n + 1 > 4 {
            r(&[24, 27, 28])
        } else {
            r(&[27, 28])
        };
        let s = self.addr(src);
        self.store(dst, &[s], op);
    }
    fn body(&mut self, b: &[Stmt]) {
        for s in b {
            self.stmt(s);
        }
    }
    fn stmt(&mut self, s: &Stmt) {
        match &s.kind {
            StmtKind::SetResult(Expr::Load {
                addr: Addr::Frame(o),
                ..
            }) if self.result.is_some() && self.at.get(o) == self.result.as_ref() => {}
            StmtKind::SetResult(e) => {
                let k = self.expr(e);
                let mut c = constant(e);
                overlap(&mut c, k);
                if let Some(v) = self.result {
                    self.cur.defs.push(v);
                }
                self.emit(c, true, vec![]);
            }
            // The variable's copy loaded from its home: no statement of the
            // original's.
            StmtKind::Store {
                addr: Addr::Frame(d),
                value:
                    Expr::Load {
                        addr: Addr::Frame(h),
                        ..
                    },
            } if self.homes.iter().any(|c| c.0 == *d && self.at.get(h) == Some(&c.1)) => {}
            StmtKind::Store { addr, value } => {
                let k = self.expr(value);
                let op = constant(value);
                self.store(addr, &[k], op);
            }
            StmtKind::StoreBits { addr, value, .. } => {
                let k = self.expr(value);
                self.store(addr, &[k], r(&[24, 25]));
            }
            StmtKind::StoreBitElem { array, index, .. } => {
                let k = self.expr(index);
                self.store(array, &[k], r(&[24, 25, 27]));
            }
            StmtKind::StoreSetMember { set, elem, .. } => {
                let k = self.expr(elem);
                self.store(set, &[k], r(&[24, 25, 26, 27, 28]));
            }
            StmtKind::StoreSetRange { set, lo, hi, .. } => {
                let k = self.expr(lo);
                let h = self.expr(hi);
                self.store(set, &[k, h], r(&[24, 25, 26, 27, 28]));
            }
            StmtKind::StoreSetConst { set, .. } => self.store(set, &[], MISC),
            StmtKind::Copy {
                dst,
                src,
                bytes,
                chars,
            } => self.copy(dst, src, *bytes as i64, if *chars { 1 } else { 4 }),
            StmtKind::VaryingCopy { dst, src, .. } => {
                let s = self.addr(src);
                self.store(dst, &[s], MISC);
            }
            StmtKind::Call(c) => {
                let k = self.call(c);
                self.emit(k, true, vec![]);
            }
            StmtKind::Fill { start, .. } => {
                self.depth += 1;
                self.store(start, &[], D1 | A1);
                self.depth -= 1;
            }
            StmtKind::If { cond, then_, else_ } => {
                let f = self.label();
                self.branch(cond, None, Some(f));
                self.body(then_);
                if else_.is_empty() {
                    self.place(f);
                } else {
                    let e = self.label();
                    self.jump(e);
                    self.place(f);
                    self.body(else_);
                    self.place(e);
                }
            }
            StmtKind::Repeat { body, until } => {
                let (h, n, e) = (self.label(), self.label(), self.label());
                self.depth += 1;
                self.place(h);
                self.loops.push((n, e));
                self.body(body);
                self.loops.pop();
                self.place(n);
                match until {
                    Some(c) => self.branch(c, None, Some(h)),
                    None => self.jump(h),
                }
                self.depth -= 1;
                self.place(e);
            }
            StmtKind::While { cond, body } => {
                let (h, e) = (self.label(), self.label());
                let t = self.label();
                self.jump(h);
                self.depth += 1;
                self.place(t);
                self.loops.push((h, e));
                self.body(body);
                self.loops.pop();
                self.place(h);
                self.branch(cond, Some(t), None);
                self.depth -= 1;
                self.place(e);
            }
            // A count of its own, worked out once, and the index only when
            // the body reads it (cc.a88k 0x53274..0x532BA `move.w D2,D1;
            // subq.w #1,D1; bmi; moveq #1,D2; ..; addq.w #1,D2; dbf D1`).
            StmtKind::For(l) => {
                let iv = self.var(l.index.offset);
                let count = COUNTS + self.vars.len() as i32;
                self.declare(count, false, false);
                let cv = self.var(count);
                let (h, n, e) = (self.label(), self.label(), self.label());
                let konst = |x: &Expr| matches!(x, Expr::Const { .. });
                let (from, known) = (konst(&l.from), konst(&l.from) && konst(&l.to));
                let k = self.expr(&l.to);
                let j = self.expr(&l.from);
                let k = match (known, from) {
                    (true, _) => 0,
                    (_, true) => self.tree(D1, &[k]),
                    _ => self.tree(D1, &[j, k]),
                };
                self.cur.defs.extend(cv);
                self.emit(k, true, vec![]);
                if !known {
                    self.cur.uses.extend(cv);
                    self.emit(0, true, vec![e]);
                }
                let k = self.expr(&l.from);
                let first = self.s.len();
                let c = if from { 0 } else { D1 };
                self.store(&Addr::Frame(l.index.offset), &[k], c);
                self.depth += 1;
                self.place(h);
                self.loops.push((n, e));
                self.body(&l.body);
                self.loops.pop();
                self.place(n);
                let read = |s: &S| s.uses.iter().any(|v| Some(*v) == iv);
                if self.s[first + 1..].iter().any(read) {
                    self.cur.uses.extend(iv);
                    self.cur.defs.extend(iv);
                    self.emit(0, true, vec![]);
                } else {
                    self.s[first].defs.clear();
                    self.s[first].uses.clear();
                }
                self.cur.uses.extend(cv);
                self.cur.defs.extend(cv);
                self.emit(0, true, vec![h]);
                self.depth -= 1;
                self.place(e);
            }
            StmtKind::Exit => {
                let l = self.loops.last().map_or(self.end, |l| l.1);
                self.jump(l);
            }
            StmtKind::Next => {
                let l = self.loops.last().map_or(self.end, |l| l.0);
                self.jump(l);
            }
            StmtKind::Case {
                selector,
                arms,
                otherwise,
            } => {
                let k = self.expr(selector);
                let ls: Vec<usize> = arms.iter().map(|_| self.label()).collect();
                let (o, e) = (self.label(), self.label());
                let mut to = ls.clone();
                to.push(o);
                self.emit(k | D1, false, to);
                for (a, l) in arms.iter().zip(&ls) {
                    self.place(*l);
                    self.body(&a.body);
                    self.jump(e);
                }
                self.place(o);
                if let Some(b) = otherwise {
                    self.body(b);
                }
                self.place(e);
            }
            StmtKind::Return => {
                let e = self.end;
                self.jump(e);
            }
            StmtKind::Disable | StmtKind::Enable => {
                self.emit(0, true, vec![]);
            }
            StmtKind::Discard(e) => {
                let k = self.expr(e);
                self.emit(k, true, vec![]);
            }
            StmtKind::Label(n) => {
                let l = self.user(*n);
                self.place(l);
            }
            StmtKind::Goto(n) => {
                let l = self.user(*n);
                self.jump(l);
            }
        }
    }
    fn user(&mut self, n: u32) -> usize {
        if let Some(l) = self.users.get(&n) {
            return *l;
        }
        let l = self.label();
        self.users.insert(n, l);
        l
    }
}

/// The function result's place among the variables.
const RESULT: i32 = i32::MIN;
/// The counts of the `for` loops, from here.
const COUNTS: i32 = i32::MIN + 1;
/// The enclosing routine's frame.
pub const LINK: i32 = i32::MIN + 99_999;

/// A live range under colouring.
struct W {
    v: usize,
    /// Bits 2s (before statement s) and 2s+1 (after it).
    live: Vec<u64>,
    class: Class,
    /// Fewer conflicts than registers: coloured last.
    easy: bool,
    prefer: Regs,
    avail: Regs,
    priority: i64,
    reg: Option<u32>,
    conf: Vec<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    Data,
    Addr,
    /// An address range that found no address register: data next time.
    AddrAsData,
    /// No register.
    None,
}

impl W {
    fn at(&self, p: usize) -> bool {
        self.live[p / 64] >> (p % 64) & 1 != 0
    }
    /// Its class's registers and markers.
    fn all(&self) -> Regs {
        match self.class {
            Class::Data | Class::AddrAsData => DATA,
            Class::Addr => ADDR,
            Class::None => 0,
        }
    }
}

/// The emptied ranges out, each place taken by the last range left
/// (`compress_graph`, 0x0C44C4).
fn compress(ws: &mut Vec<W>) {
    let mut i = 0;
    while i < ws.len() {
        if ws[i].class == Class::None {
            ws.swap_remove(i);
        } else {
            i += 1;
        }
    }
}

fn set(v: &mut [u64], p: usize) {
    v[p / 64] |= 1 << (p % 64);
}
fn get(v: &[u64], p: usize) -> bool {
    v[p / 64] >> (p % 64) & 1 != 0
}
fn meet(a: &[u64], b: &[u64]) -> bool {
    a.iter().zip(b).any(|(a, b)| a & b != 0)
}

/// The registers the original gives `f`'s parameters and scalar locals.
pub fn allocate(f: &Function) -> Vec<Range> {
    let mut b = B {
        vars: vec![],
        at: HashMap::new(),
        s: vec![],
        cur: S::default(),
        labels: vec![],
        users: HashMap::new(),
        depth: 0,
        loops: vec![],
        end: 0,
        result: None,
        homes: vec![],
        pre: vec![],
        post: vec![],
        entry: HashMap::new(),
    };
    for p in &f.value_params {
        b.declare(p.offset, p.ty.pointer, true);
    }
    for o in &f.address_params {
        b.declare(*o, true, true);
        let v = b.at[o];
        b.vars[v].by_ref = true;
    }
    for c in &f.body_statics {
        if let (Some(l), dpc_ir::Home::Frame(h)) = (c.local, c.home) {
            b.declare(h, c.ty.pointer, false);
            let v = b.at[&h];
            b.at.insert(l, v);
            b.homes.push((l, v));
        }
    }
    for (l, h) in copies(f) {
        if let Some(v) = b.at.get(&h).copied() {
            b.at.insert(l, v);
            b.homes.push((l, v));
        }
    }
    // A `univ_ptr` local is no candidate (`defined_var` of reg_alloc.pas:
    // `univ_ptr_type` is neither ranged nor `ptr_type`).
    for p in f.scalar_locals.iter().filter(|p| !f.univ_locals.contains(&p.offset)) {
        b.declare(p.offset, p.ty.pointer, false);
    }
    for o in &f.with_temps {
        b.declare(*o, true, false);
    }
    dpc_ir::visit_stmts(&f.body, &mut |s| {
        if let StmtKind::For(l) = &s.kind {
            b.declare(l.index.offset, false, false);
        }
    });
    if f.nesting.is_some() {
        b.declare(LINK, true, true);
        let v = b.at[&LINK];
        b.vars[v].by_ref = true;
    }
    if let Some(r) = f.result.as_ref().filter(|_| f.plain_result) {
        b.declare(RESULT, r.ty.pointer, false);
        b.result = Some(b.at[&RESULT]);
    } else if let Some(l) = returned_local(f) {
        // No candidate itself: the value returned is the local's.
        if let Some(v) = b.at.get(&l).copied() {
            b.at.insert(RESULT, v);
            b.result = Some(v);
        }
    }
    // After the entry a statement defines each parameter, from the last
    // (`add_use_defs_for_statics_and_params`); the end reads the result.
    b.emit(r(&[8, 27]), true, vec![]);
    let mut params: Vec<usize> = (0..b.vars.len()).filter(|v| b.vars[*v].param).collect();
    params.sort_by_key(|v| -i64::from(b.vars[*v].offset));
    for v in params {
        b.entry.insert(v, b.s.len());
        b.aside(v, true);
    }
    b.end = b.label();
    b.body(&f.body);
    let e = b.end;
    b.place(e);
    let result = b.result;
    b.cur.uses.extend(result);
    b.emit(0, false, vec![]);

    let g = Graph::new(b);
    let mut ws = g.ranges(f);
    g.costs(&mut ws);
    g.colour(&mut ws);
    let mut out: Vec<Range> = ws
        .iter()
        .filter(|w| g.b.vars[w.v].offset >= LINK)
        .map(|w| Range {
            offset: g.b.vars[w.v].offset,
            reg: w.reg,
            at_entry: g.b.entry.get(&w.v).is_some_and(|d| w.at(2 * d + 1)),
        })
        .collect();
    // Each held copy by the range that has the most of its references.
    for &(l, v) in &g.b.homes {
        let refs = |w: &W| {
            (g.b.s.iter().enumerate())
                .filter(|(i, s)| s.copies.contains(&l) && (w.at(2 * i) || w.at(2 * i + 1)))
                .count()
        };
        if let Some(w) = ws.iter().filter(|w| w.v == v).max_by_key(|w| refs(w)) {
            out.push(Range {
                offset: l,
                reg: w.reg,
                at_entry: false,
            });
        }
    }
    out
}

/// The statements with their successors.
struct Graph {
    b: B,
    succ: Vec<Vec<usize>>,
    /// First statement of a basic block.
    leader: Vec<bool>,
}

impl Graph {
    fn new(b: B) -> Graph {
        let n = b.s.len();
        let succ: Vec<Vec<usize>> = (0..n)
            .map(|i| {
                let jumps = b.s[i].to.iter().map(|l| b.labels[*l]);
                let next = (b.s[i].falls).then_some(i + 1);
                jumps.chain(next).filter(|x| *x < n).collect()
            })
            .collect();
        let mut leader = vec![false; n];
        leader[0] = true;
        for i in (0..n).filter(|i| !b.s[*i].to.is_empty()) {
            for t in succ[i].iter().copied().chain([i + 1]).filter(|t| *t < n) {
                leader[t] = true;
            }
        }
        Graph { b, succ, leader }
    }

    /// Where `v` is live, at each statement's two points.
    fn live(&self, v: usize) -> Vec<u64> {
        let n = self.b.s.len();
        let mut live = vec![0u64; (2 * n).div_ceil(64)];
        loop {
            let mut changed = false;
            for i in (0..n).rev() {
                let s = &self.b.s[i];
                let out = self.succ[i].iter().any(|s| get(&live, 2 * s));
                let before = s.uses.contains(&v) || out && !s.defs.contains(&v);
                for (p, on) in [(2 * i + 1, out), (2 * i, before)] {
                    if on && !get(&live, p) {
                        set(&mut live, p);
                        changed = true;
                    }
                }
            }
            if !changed {
                return live;
            }
        }
    }

    /// Each variable's ranges: one for the definitions that meet at a use
    /// (reg_life `add_range`, `combine_ranges`), numbered by the
    /// definitions' statements, the parameters from the last (cc.a88k
    /// 0x67A12, offsets 52, 48, .., 8 loaded in that order) and before the
    /// enclosing frame.
    fn ranges(&self, f: &Function) -> Vec<W> {
        let n = self.b.s.len();
        let uplevel = |o: i32| {
            f.uplevel_refs
                .iter()
                .any(|(u, w)| *u <= o && o < *u + *w as i32)
        };
        let mut ws: Vec<(usize, i64, W)> = vec![];
        for (v, var) in self.b.vars.iter().enumerate() {
            if var.exposed || uplevel(var.offset) {
                continue;
            }
            let live = self.live(v);
            let mut sets: Vec<(usize, Vec<u64>)> = vec![];
            for d in (0..n).filter(|i| self.b.s[*i].defs.contains(&v)) {
                if !get(&live, 2 * d + 1) {
                    continue;
                }
                let mut l = vec![0u64; live.len()];
                set(&mut l, 2 * d + 1);
                let mut todo = self.succ[d].clone();
                while let Some(s) = todo.pop() {
                    if get(&l, 2 * s) || !get(&live, 2 * s) {
                        continue;
                    }
                    set(&mut l, 2 * s);
                    if !self.b.s[s].defs.contains(&v) && get(&live, 2 * s + 1) {
                        set(&mut l, 2 * s + 1);
                        todo.extend(&self.succ[s]);
                    }
                }
                sets.push((d, l));
            }
            for (d, live) in sets {
                let w = W {
                    v,
                    live,
                    class: if var.pointer || var.deref {
                        Class::Addr
                    } else {
                        Class::Data
                    },
                    easy: false,
                    prefer: 0,
                    avail: 0,
                    priority: 0,
                    reg: None,
                    conf: vec![],
                };
                ws.push((d, -i64::from(var.offset), w));
            }
        }
        ws.sort_by_key(|w| (w.0, w.1));
        let mut ws: Vec<W> = ws.into_iter().map(|w| w.2).collect();
        loop {
            let mut changed = false;
            for i in 0..ws.len() {
                for j in (0..ws.len()).filter(|j| *j != i) {
                    let (a, b) = (&ws[i], &ws[j]);
                    let none = a.class == Class::None || b.class == Class::None;
                    if none || a.v != b.v || !meet(&a.live, &b.live) {
                        continue;
                    }
                    let live = std::mem::take(&mut ws[j].live);
                    ws[i].live.iter_mut().zip(&live).for_each(|(a, b)| *a |= b);
                    ws[j].class = Class::None;
                    changed = true;
                }
            }
            if !changed {
                return ws;
            }
            compress(&mut ws);
        }
    }

    /// The priorities (`compute_costs`): over the blocks of a range, (6 *
    /// uses + 4 * definitions - 4 * loads) * (loop depth + 1) ^ 2, times
    /// the routine's statements over the range's.  A range of no cost, or
    /// only passed to calls by address, gets no register.
    ///
    /// Not as in DOMAIN C: there a parameter used once outside loops gets
    /// none either (`reg_cost_$wasteful_param_load`); here it does
    /// (cc.a88k 0x4CEE2 `move.b (16,A6),D2`, 0x475AA `movea.l (8,A6),A2`).
    fn costs(&self, ws: &mut Vec<W>) {
        let n = self.b.s.len();
        for w in ws.iter_mut() {
            let st = |s: usize| &self.b.s[s];
            // Never a parameter (`param_vat`).
            let assigned = !self.b.vars[w.v].param && (0..n)
                .any(|s| st(s).defs.contains(&w.v) && w.at(2 * s + 1) && !st(s).by_call);
            let (mut cost, mut len, mut only_calls) = (0, 0, true);
            let (mut uses_all, mut pushes, mut stored) = (0, 0, false);
            let mut i = 0;
            while i < n {
                let e = (i + 1..n).find(|e| self.leader[*e]).unwrap_or(n);
                let (mut uses, mut defs, mut loads, mut any) = (0, 0, 0, false);
                for s in (i..e).filter(|s| w.at(2 * s) || w.at(2 * s + 1)) {
                    any = true;
                    len += 1;
                    let u = st(s).uses.iter().filter(|x| **x == w.v).count() as i64;
                    if u > 0 && w.at(2 * s) {
                        let u = if st(s).by_call { 0 } else { u };
                        uses += u;
                        uses_all += u;
                        pushes += st(s).pushes.iter().filter(|x| **x == w.v).count() as i64;
                        // Not at a block's end (`ends_basic_block`, set on
                        // every block's last statement): counted below.
                        if s + 1 < e && !w.at(2 * s + 1) && assigned {
                            loads += 1;
                        }
                        only_calls &= st(s).by_call;
                    }
                    if st(s).defs.contains(&w.v) && w.at(2 * s + 1) {
                        defs += 1;
                        stored |= !st(s).by_call;
                        if st(s).by_call || !w.at(2 * s) && u > 0 {
                            loads += 1;
                        }
                    }
                }
                if any {
                    if (assigned || stored) && w.at(2 * (e - 1)) {
                        loads += self.succ[e - 1].iter().filter(|s| !w.at(2 * **s)).count() as i64;
                    }
                    let d = st(i).depth + 1;
                    cost += (6 * uses + 4 * defs - 4 * loads) * d * d;
                }
                i = e;
            }
            w.priority = n as i64 * cost / (len + 1);
            // A value that is only passed on stays in its slot, a local's
            // too (codegen-patterns 12.5): in cc.a88k 279 parameters with
            // one use do (`move.l (12,A6),-(SP)`) and 13 are held.  One passed by address is
            // held, its address passed on (161 to 6; ass_$os_error cc.a88k
            // 0x67A12 on), and so is one with any other use.
            let var = &self.b.vars[w.v];
            let pushed = !var.by_ref && pushes == uses_all;
            if only_calls || cost == 0 || pushed {
                w.class = Class::None;
            }
        }
        compress(ws);
        // The function's result changes places with the first, the last
        // parameter (reg_alloc.pas, "moved to the first slot"): with two
        // parameters of a class the last has the first register in a
        // procedure (cc.a88k 0x9330E, 0x6B022), the second in a function
        // (0x23BBAE, 0x6B4E8).
        if let Some(i) = ws.iter().position(|w| Some(w.v) == self.b.result) {
            ws.swap(0, i);
        }
    }

    /// The registers free at each statement, its scratch ones taken first
    /// from those that are not (`reduce_temp_regs`, 0x0C52F6).
    fn free(&self) -> Vec<Regs> {
        self.b
            .s
            .iter()
            .map(|s| {
                let mut g = ALL & !s.cons;
                for (regs, markers) in [(0..8, 24..27), (8..13, 27..30)] {
                    let taken = regs.filter(|k| g & 1 << k == 0).count();
                    let needed: Vec<u32> = markers.filter(|k| g & 1 << k == 0).collect();
                    for m in needed.iter().rev().take(taken) {
                        g |= 1 << m;
                    }
                }
                g
            })
            .collect()
    }

    /// The registers `w` may have, and the fewest left at a statement once
    /// its scratch ones are counted; 0 for none (`availcolors`, 0x0C53AA).
    fn avail(&self, w: &mut W, free: &[Regs]) -> i64 {
        let all = w.all();
        let (mut avail, mut fewest) = (all, i64::MAX);
        for (s, regs) in free.iter().enumerate() {
            if self.b.s[s].empty || !w.at(2 * s) {
                continue;
            }
            let left = all & regs;
            let scratch = (all & !left & MARKERS).count_ones();
            fewest = fewest.min(i64::from((left & !MARKERS).count_ones()) - i64::from(scratch));
            if fewest <= 0 {
                return 0;
            }
            avail &= left;
        }
        w.avail = avail & !MARKERS;
        if w.avail == 0 {
            0
        } else {
            fewest
        }
    }

    /// `ws[i]` painted with the lowest register it may have, of those it
    /// prefers first (`pickcolor`, `paint`); the variable's other ranges
    /// prefer the same.
    fn paint(&self, ws: &mut [W], i: usize, free: &mut [Regs]) {
        let w = &ws[i];
        let pick = match w.prefer & w.avail & w.all() {
            0 => w.avail,
            p => p,
        };
        let c = pick.trailing_zeros();
        for (s, regs) in free.iter_mut().enumerate() {
            if w.at(2 * s) {
                *regs &= !(1 << c);
            }
        }
        let v = w.v;
        ws[i].reg = Some(c);
        for w in ws.iter_mut().filter(|w| w.v == v) {
            w.prefer |= 1 << c;
        }
    }

    /// Priority colouring (`color_graph`, 0x0C5772).
    fn colour(&self, ws: &mut [W]) {
        let mut free = self.free();
        for i in 0..ws.len() {
            ws[i].conf = (0..ws.len())
                .filter(|k| *k != i && ws[*k].all() == ws[i].all())
                .filter(|k| meet(&ws[i].live, &ws[*k].live))
                .collect();
            // In the order `run_interference` adds them.
            let at = ws[i].conf.partition_point(|k| *k < i);
            ws[i].conf[at..].reverse();
            ws[i].prefer = ws[i].all() & !MARKERS;
            let m = self.avail(&mut ws[i], &free);
            if m <= 0 {
                ws[i].class = Class::None;
            } else {
                ws[i].easy = m > ws[i].conf.len() as i64;
            }
        }
        // The function's result wants D0 or A0.
        let result = |w: &W| self.b.vars[w.v].offset == RESULT && w.avail & 0x101 != 0;
        if let Some(i) = ws.iter().position(result) {
            ws[i].prefer = ws[i].avail & 0x101;
            for k in ws[i].conf.clone() {
                ws[k].prefer &= !0x101;
            }
        }
        for i in 0..ws.len() {
            let mut again = true;
            while ws[i].reg.is_none()
                && matches!(ws[i].class, Class::Data | Class::Addr)
                && !ws[i].easy
                && ws[i].priority != 0
                && ws[i].avail != 0
                && !ws[i].conf.is_empty()
            {
                // It and its conflicts prefer the registers one of them
                // cannot have: at the start and after one is given up.
                if std::mem::take(&mut again) {
                    let common = (ws[i].conf.iter())
                        .filter(|k| ws[**k].class != Class::None)
                        .fold(ws[i].avail, |c, k| c & ws[*k].avail);
                    let own = ws[i].all() & !common & !MARKERS;
                    ws[i].prefer |= own;
                    for k in ws[i].conf.clone() {
                        ws[k].prefer |= own;
                    }
                }
                // The one of highest priority first, the first met of
                // equals.
                let mut best = i;
                for &k in &ws[i].conf {
                    let w = &ws[k];
                    if w.priority != 0
                        && w.priority > ws[best].priority
                        && w.reg.is_none()
                        && !w.easy
                    {
                        best = k;
                    }
                }
                if self.avail(&mut ws[best], &free) > 0 {
                    self.paint(ws, best, &mut free);
                } else {
                    again = true;
                    let w = &mut ws[best];
                    w.priority = 0;
                    w.class = match w.class {
                        Class::Addr => Class::AddrAsData,
                        _ => Class::None,
                    };
                }
                for k in std::mem::take(&mut ws[best].conf) {
                    ws[k].conf.retain(|x| *x != best);
                    ws[k].easy |= ws[k].conf.is_empty();
                }
                ws[best].easy = true;
            }
        }
        for i in 0..ws.len() {
            let w = &ws[i];
            if w.reg.is_none()
                && w.easy
                && matches!(w.class, Class::Data | Class::Addr)
                && self.avail(&mut ws[i], &free) > 0
            {
                self.paint(ws, i, &mut free);
            }
        }
        // The address ranges left: a data register.
        for i in 0..ws.len() {
            if ws[i].reg.is_none() && matches!(ws[i].class, Class::Addr | Class::AddrAsData) {
                ws[i].class = Class::AddrAsData;
                if self.avail(&mut ws[i], &free) > 0 {
                    self.paint(ws, i, &mut free);
                }
            }
        }
    }
}

/// The pointer locals assigned once, at the head of the body, from a
/// parameter nothing assigns: the parameter itself to the original's
/// allocator, its copy propagated (cc.a88k 0x6BC64 `movea.l (8,A6),A3`
/// for `r := var_p`, no copy).
fn copies(f: &Function) -> Vec<(i32, i32)> {
    let mut defs: HashMap<i32, u32> = HashMap::new();
    dpc_ir::visit_stmts(&f.body, &mut |s| {
        if let StmtKind::Store { addr: Addr::Frame(o), .. } = &s.kind {
            *defs.entry(*o).or_default() += 1;
        }
    });
    let local = |o: i32| f.scalar_locals.iter().any(|l| l.offset == o && l.ty.pointer);
    let param = |o: i32| f.value_params.iter().any(|l| l.offset == o && l.ty.pointer);
    let mut out = vec![];
    for s in &f.body {
        match &s.kind {
            StmtKind::Store {
                addr: Addr::Frame(d),
                value: Expr::Load { addr: Addr::Frame(h), .. },
            } if local(*d) && param(*h) && defs[d] == 1 && !defs.contains_key(h) => out.push((*d, *h)),
            _ => {}
        }
    }
    out
}

/// The local a function's one assignment of its result copies, as its last
/// statement: returned itself (cc.a88k number_of_inputs 0xB9F56, `n` in D0
/// and the parameter before the other pointer in A0).
fn returned_local(f: &Function) -> Option<i32> {
    let mut n = 0;
    dpc_ir::visit_stmts(&f.body, &mut |s| n += u32::from(matches!(s.kind, StmtKind::SetResult(_))));
    match f.body.last().map(|s| &s.kind) {
        Some(StmtKind::SetResult(Expr::Load {
            addr: Addr::Frame(o),
            ..
        })) if n == 1 && *o < 0 => Some(*o),
        _ => None,
    }
}
