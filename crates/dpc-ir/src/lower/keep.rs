//! Real subexpressions used again (/lib/gprlib gap 154, bead
//! domain-pascal-oatr; codegen-patterns 8.9, "Values kept"): a single
//! computed by the interpreter (an integer converted, a sum, product, ...)
//! and needed again, as a whole, by code its computation always reaches is
//! stored into a temporary, `sstore_a`, which leaves it in SA, and taken
//! from there with the `_a` words.  /lib/gprlib gsr_text
//! gsr_concat_text_2d_matrix 0x3E77E: `a.m11 * scale_b * scale_a` at
//! (-40,A6) for three statements, the converted `b.m11` at (-44,A6).
//!
//! A pass over the routine's IR: every sequence of single operations is
//! read back as a [`Tree`], the trees are numbered in the order of the
//! code, and the sequences are formed again from them.  A routine in which
//! no value is used again is left as it is.

use super::real::{entry_of, op, s_reversed_word, REAL_TEMP_BASE};
use super::*;
use crate::{stmt_exprs, visit_stmts};
use std::collections::HashMap;

/// Pseudo frame offsets of the pass's temporaries, one for each value.
const WEB_BASE: i32 = -0x6000_0000;

fn is_temp(o: i32) -> bool {
    o <= REAL_TEMP_BASE && o > REAL_TEMP_BASE - 0x1000_0000
}

fn web_of(o: i32) -> Option<usize> {
    (o <= WEB_BASE && o > WEB_BASE - 0x1000_0000).then(|| (WEB_BASE - o) as usize)
}

/// A single computed by a sequence.
#[derive(Clone, Debug, PartialEq)]
enum Tree {
    /// A load or a conversion (`sload_v`, `sflt32_v`, ...) of an argument.
    Load(u16, Arg),
    /// `sload_i`.
    Const([u8; 4]),
    /// `sneg`, `sabs`, `ssqrt`, ...
    Un(u16, Box<Tree>),
    /// `SA op operand`, the `_a` word of the operation.
    Bin(u16, Box<Tree>, Box<Tree>),
}

impl Tree {
    /// Taken by the `_v` or `_i` word, or loaded, as cheaply as from a
    /// temporary: never kept.
    fn simple(&self) -> bool {
        matches!(
            self,
            Tree::Load(op::S_LOAD_V | op::S_LOAD_A, _) | Tree::Const(_)
        )
    }

    fn args<'a>(&'a self, f: &mut dyn FnMut(&'a Arg)) {
        match self {
            Tree::Load(_, a) => f(a),
            Tree::Const(_) => {}
            Tree::Un(_, x) => x.args(f),
            Tree::Bin(_, x, y) => {
                x.args(f);
                y.args(f);
            }
        }
    }

    /// The objects the value is computed from, `None` when it cannot be
    /// used again: a call's result, a volatile object, a temporary.
    fn reads(&self) -> Option<Vec<(Addr, u32)>> {
        let mut out = Vec::new();
        let mut ok = true;
        self.args(&mut |a| match a {
            Arg::Value { value, .. } => ok &= reads(value, &mut out),
            _ => ok = false,
        });
        ok.then_some(out)
    }
}

/// Collect the objects `e` reads; false when its value may differ the next
/// time though none of them changed.
fn reads(e: &Expr, out: &mut Vec<(Addr, u32)>) -> bool {
    fn addr(a: &Addr, out: &mut Vec<(Addr, u32)>) -> bool {
        match a {
            Addr::Frame(o) => !is_temp(*o) && web_of(*o).is_none(),
            Addr::Indirect { base, .. } => reads(base, out),
            Addr::Index { base, index, .. } => addr(base, out) && reads(index, out),
            Addr::Volatile { .. } => false,
            _ => true,
        }
    }
    match e {
        Expr::Const { .. } => true,
        Expr::Load { addr: a, ty } | Expr::Bits { addr: a, ty, .. } => {
            let bytes = if matches!(e, Expr::Bits { .. }) {
                4
            } else {
                ty.bytes()
            };
            out.push((a.clone(), bytes));
            addr(a, out)
        }
        Expr::AddrOf(a) => addr(a, out),
        Expr::Binary { lhs, rhs, .. } => reads(lhs, out) && reads(rhs, out),
        Expr::Unary { operand: x, .. } | Expr::Convert { value: x, .. } => reads(x, out),
        _ => false,
    }
}

/// The operations of single precision on SA and one operand: (`_v`, `_a`,
/// `_i`).
const BINARY: [[u16; 3]; 7] = [
    [0x0000, 0x0004, 0x0008],
    [0x000C, 0x0010, 0x0014],
    [0x0018, 0x001C, 0x0020],
    [0x0024, 0x0028, 0x002C],
    [0x0030, 0x0034, 0x0038],
    [0x003C, 0x0040, 0x0044],
    [0x0130, 0x012C, 0x0134],
];

/// `sneg`, `sabs`, `ssqrt`, `sexp`, `slog`, `ssin`, `scos`, `satan`.
const UNARY: [u16; 8] = [
    op::S_NEG,
    op::S_ABS,
    0x00DC,
    0x00E4,
    0x00EC,
    0x00F4,
    0x00FC,
    0x010C,
];

/// Read a sequence back: the value it leaves in SA, and the words and
/// arguments after it (a store, a compare, a fix).  `None` for a sequence
/// with other operations (double precision) or one that does not have the
/// shape `s_arith` gives it.
fn read(words: &[u8], args: &[Arg]) -> Option<(Tree, usize, usize)> {
    let word = |i: usize| Some(u16::from_be_bytes([*words.get(i)?, *words.get(i + 1)?]));
    let mut temps: Vec<(Addr, Tree)> = Vec::new();
    let mut sa: Option<Tree> = None;
    let (mut w, mut a) = (0, 0);
    while w < words.len() {
        let o = word(w)?;
        let four = || -> Option<[u8; 4]> { words.get(w + 2..w + 6)?.try_into().ok() };
        // The value a temporary of this sequence holds, taken once.
        let mut operand = |arg: &Arg| -> Option<Tree> {
            let Arg::Address { addr, .. } = arg else {
                return None;
            };
            match temps.iter().position(|(t, _)| t == addr) {
                Some(i) => Some(temps.remove(i).1),
                None => Some(Tree::Load(op::S_LOAD_A, arg.clone())),
            }
        };
        match o {
            op::S_LOAD_V | op::S_FLT16_V | op::S_FLT32_V | op::S_FLTU32_V => {
                if sa.is_some() {
                    return None;
                }
                sa = Some(Tree::Load(o, args.get(a)?.clone()));
                (w, a) = (w + 2, a + 1);
            }
            op::S_LOAD_A => {
                if sa.is_some() {
                    return None;
                }
                sa = Some(operand(args.get(a)?)?);
                (w, a) = (w + 2, a + 1);
            }
            op::S_LOAD_I => {
                if sa.is_some() {
                    return None;
                }
                sa = Some(Tree::Const(four()?));
                w += 6;
            }
            op::S_STORE_A => {
                let Arg::Address { addr, .. } = args.get(a)? else {
                    return None;
                };
                temps.push((addr.clone(), sa.take()?));
                (w, a) = (w + 2, a + 1);
            }
            _ if UNARY.contains(&o) => {
                sa = Some(Tree::Un(o, Box::new(sa.take()?)));
                w += 2;
            }
            _ => {
                let Some((k, b)) = BINARY
                    .iter()
                    .find_map(|b| Some((b.iter().position(|&x| x == o)?, b)))
                else {
                    break;
                };
                let y = match k {
                    0 => Tree::Load(op::S_LOAD_V, args.get(a)?.clone()),
                    1 => operand(args.get(a)?)?,
                    _ => Tree::Const(four()?),
                };
                sa = Some(Tree::Bin(b[1], Box::new(sa.take()?), Box::new(y)));
                w += if k == 2 { 6 } else { 2 };
                a += usize::from(k != 2);
            }
        }
    }
    // A temporary the rest reads (`scmp_a`).
    if !temps.is_empty() {
        return None;
    }
    Some((sa?, w, a))
}

/// What the body may do to an object other than by a store the pass sees.
struct Exposed {
    /// Frame offsets whose address is taken or that a nested routine
    /// reaches.
    frame: Vec<i32>,
}

impl Exposed {
    /// Whether a routine called, or a store through a pointer, can reach
    /// the frame object at `o`.  An object's size is not known here, so
    /// every one above an exposed one counts, parameters apart.
    fn frame(&self, o: i32) -> bool {
        self.frame
            .iter()
            .any(|&x| x <= o && (x < 0) == (o < 0) && (x < 0 || o < x + 8))
    }

    fn memory(&self, a: &Addr) -> bool {
        match a {
            Addr::Frame(o) => self.frame(*o),
            Addr::Index { base, .. } => self.memory(base),
            Addr::Const(_) => false,
            _ => true,
        }
    }

    /// Whether a store of `wn` bytes (`None`: any number) at `w` may change
    /// the `rn` bytes at `r`.
    fn may_change(&self, w: &Addr, wn: Option<u32>, r: &Addr, rn: u32) -> bool {
        let overlap = |wo: i32, ro: i32| {
            wo < ro + rn as i32 && wn.is_none_or(|n| ro < wo + n as i32)
        };
        match (w, r) {
            (Addr::Volatile { addr, .. }, _) => self.may_change(addr, wn, r, rn),
            // An element: somewhere from the array's start on.
            (Addr::Index { base, .. }, _) => self.may_change(base, None, r, rn),
            (_, Addr::Index { base, .. }) => self.may_change(w, wn, base, u32::MAX >> 2),
            (Addr::Frame(a), Addr::Frame(b)) => overlap(*a, *b),
            (Addr::Enclosing(a), Addr::Enclosing(b)) => overlap(*a, *b),
            (Addr::Static(a), Addr::Static(b)) => overlap(*a, *b),
            (Addr::Symbol { name: n, offset: a }, Addr::Symbol { name: m, offset: b }) => {
                n == m && overlap(*a, *b)
            }
            (
                Addr::OtherStatic {
                    section: n,
                    offset: a,
                },
                Addr::OtherStatic {
                    section: m,
                    offset: b,
                },
            ) => n == m && overlap(*a, *b),
            (
                Addr::Indirect { base: n, offset: a },
                Addr::Indirect { base: m, offset: b },
            ) if n == m => overlap(*a, *b),
            (Addr::Indirect { .. } | Addr::Enclosing(_), _) => self.memory(r),
            (_, Addr::Indirect { .. } | Addr::Enclosing(_)) => self.memory(w),
            _ => false,
        }
    }
}

/// A value computed earlier whose temporary still holds it.
#[derive(Clone)]
struct Known {
    tree: Tree,
    reads: Vec<(Addr, u32)>,
    web: usize,
}

/// A temporary: the value it holds and how it ends.
#[derive(Clone, Default)]
struct Web {
    bytes: u32,
    /// The times the value is needed after it is computed, besides as the
    /// operand it was stored for.
    again: u32,
    /// The run of statements it is computed in, and the last it is needed
    /// again in.
    block: usize,
    last: usize,
}

struct Pass<'a> {
    exposed: &'a Exposed,
    /// The webs' `again` found by the first pass; `None` in it.
    counts: Option<Vec<u32>>,
    webs: Vec<Web>,
    known: Vec<Known>,
    block: usize,
    /// The web each temporary of the lowering holds now.
    old: HashMap<i32, usize>,
    sizes: &'a dyn Fn(i32) -> u32,
}

/// A sequence being formed again.
#[derive(Default)]
struct Out {
    words: Vec<u8>,
    args: Vec<Arg>,
}

impl Out {
    fn op(&mut self, o: u16) {
        self.words.extend(o.to_be_bytes());
    }

    fn temp(&mut self, o: u16, web: usize, writable: bool) {
        self.args.push(Arg::Address {
            addr: Addr::Frame(WEB_BASE - web as i32),
            slot: 4,
            writable,
            held: crate::HeldArg::default(),
        });
        self.op(o);
    }
}

impl Pass<'_> {
    fn web(&mut self, bytes: u32) -> usize {
        self.webs.push(Web {
            bytes,
            again: 0,
            block: self.block,
            last: self.block,
        });
        self.webs.len() - 1
    }

    fn again(&mut self, w: usize) {
        self.webs[w].again += 1;
        self.webs[w].last = self.block;
    }

    fn find(&self, known: &[Known], t: &Tree) -> Option<usize> {
        (!t.simple())
            .then(|| known.iter().find(|k| k.tree == *t).map(|k| k.web))
            .flatten()
    }

    /// Compute `t` into SA.  `stored`: as an operand, so into a temporary
    /// too, whose web is returned.
    fn value(&mut self, t: &Tree, known: &mut Vec<Known>, out: &mut Out, stored: bool) -> usize {
        if let Some(w) = self.find(known, t) {
            self.again(w);
            out.temp(op::S_LOAD_A, w, false);
            return w;
        }
        match t {
            Tree::Load(o, a) => {
                out.args.push(a.clone());
                out.op(*o);
            }
            Tree::Const(c) => {
                out.op(op::S_LOAD_I);
                out.words.extend(c);
            }
            Tree::Un(o, x) => {
                self.value(x, known, out, false);
                out.op(*o);
            }
            Tree::Bin(o, x, y) => self.binary(*o, x, y, known, out),
        }
        let w = self.web(4);
        let reads = if t.simple() { None } else { t.reads() };
        let kept = reads.is_some() && self.counts.as_ref().is_some_and(|c| c[w] > 0);
        if let Some(reads) = reads {
            known.push(Known {
                tree: t.clone(),
                reads,
                web: w,
            });
        }
        if kept || stored {
            out.temp(op::S_STORE_A, w, true);
        }
        w
    }

    /// `x op y`, with a value known taken from its temporary: the other
    /// one is computed, then the known one used by the `_a` word, the
    /// reversed operation's for `x`.
    fn binary(&mut self, o: u16, x: &Tree, y: &Tree, known: &mut Vec<Known>, out: &mut Out) {
        let words = BINARY.iter().find(|b| b[1] == o).expect("a binary operation");
        match y {
            Tree::Load(op::S_LOAD_V, a) => {
                self.value(x, known, out, false);
                out.args.push(a.clone());
                out.op(words[0]);
                return;
            }
            Tree::Load(op::S_LOAD_A, a) => {
                self.value(x, known, out, false);
                out.args.push(a.clone());
                out.op(words[1]);
                return;
            }
            Tree::Const(c) => {
                self.value(x, known, out, false);
                out.op(words[2]);
                out.words.extend(c);
                return;
            }
            _ => {}
        }
        let commutes = s_reversed_word(o) == Some(o);
        match (self.find(known, x), self.find(known, y)) {
            // Both known: the left one loaded (0x3E862 `sload_a (-68,A6);
            // smul_a (-60,A6)`), which is `y` when `s_arith` stored it.
            (Some(w), Some(_)) if commutes => {
                self.value(y, known, out, false);
                self.again(w);
                out.temp(o, w, false);
            }
            (_, Some(w)) => {
                self.value(x, known, out, false);
                self.again(w);
                out.temp(o, w, false);
            }
            (Some(w), None) if s_reversed_word(o).is_some() => {
                self.value(y, known, out, false);
                self.again(w);
                out.temp(s_reversed_word(o).expect("reversible"), w, false);
            }
            _ => {
                let w = self.value(y, known, out, true);
                self.value(x, known, out, false);
                out.temp(o, w, false);
            }
        }
    }

    /// The lowering's temporaries in `a` as webs: a new one where one is
    /// stored.
    fn rename(&mut self, o: &mut i32, stored: bool) {
        if !is_temp(*o) {
            return;
        }
        let w = match self.old.get(o) {
            Some(&w) if !stored => w,
            _ => {
                let w = self.web((self.sizes)(*o));
                self.old.insert(*o, w);
                w
            }
        };
        *o = WEB_BASE - w as i32;
    }

    /// The sequences in an expression, a condition or a call's arguments.
    /// `sure`: the code runs whenever the statement does, so that what it
    /// computes is known after it.  What one sequence of a statement
    /// computes is not known to the others, whose order is the target's.
    fn exprs(&mut self, e: &mut Expr, sure: bool, new: &mut Vec<Known>) {
        match e {
            Expr::Const { .. } => {}
            Expr::Load { addr: a, .. } | Expr::Bits { addr: a, .. } | Expr::AddrOf(a) => {
                self.addr(a, sure, new)
            }
            Expr::BitElem { array, index, .. } => {
                self.addr(array, sure, new);
                self.exprs(index, sure, new);
            }
            Expr::SetMember { elem, set, .. } => {
                self.exprs(elem, sure, new);
                self.exprs(set, sure, new);
            }
            Expr::SetMemberAt { elem, set, .. } => {
                self.exprs(elem, sure, new);
                self.addr(set, sure, new);
            }
            Expr::SetOp { lhs, rhs, .. } | Expr::Binary { lhs, rhs, .. } => {
                self.exprs(lhs, sure, new);
                self.exprs(rhs, sure, new);
            }
            Expr::SetOf { elem: x, .. }
            | Expr::Unary { operand: x, .. }
            | Expr::Convert { value: x, .. }
            | Expr::SetSr(x) => self.exprs(x, sure, new),
            Expr::Call { call, .. } => {
                self.call(call, sure, new, false);
            }
            Expr::Test(c) => self.cond(c, sure, new),
        }
    }

    fn addr(&mut self, a: &mut Addr, sure: bool, new: &mut Vec<Known>) {
        match a {
            Addr::Frame(o) => self.rename(o, false),
            Addr::Indirect { base, .. } => self.exprs(base, sure, new),
            Addr::Index { base, index, .. } => {
                self.addr(base, sure, new);
                self.exprs(index, sure, new);
            }
            Addr::Volatile { addr: a, .. } => self.addr(a, sure, new),
            _ => {}
        }
    }

    fn cond(&mut self, c: &mut Cond, sure: bool, new: &mut Vec<Known>) {
        match c {
            Cond::Compare { lhs, rhs, .. } => {
                self.exprs(lhs, sure, new);
                self.exprs(rhs, sure, new);
            }
            Cond::Test(e) | Cond::Odd(e) => self.exprs(e, sure, new),
            Cond::Not(x) => self.cond(x, sure, new),
            Cond::AndThen(a, b) | Cond::OrElse(a, b) | Cond::And(a, b) | Cond::Or(a, b) => {
                self.cond(a, sure, new);
                self.cond(b, false, new);
            }
            Cond::Block { lhs, rhs, .. } => {
                self.addr(lhs, sure, new);
                self.addr(rhs, sure, new);
            }
            Cond::SetEmpty { set, .. } => self.addr(set, sure, new),
        }
    }

    /// A call.  `alone`: a statement; true when it is a sequence that only
    /// stores a known value into a temporary (`sstore_a_ret`), to be left
    /// out, the value's own temporary read for the other (0x3DF1C `height
    /// := n.font_height`, `move.l (-104,A6),(-76,A6)`).
    fn call(&mut self, c: &mut Call, sure: bool, new: &mut Vec<Known>, alone: bool) -> bool {
        let Callee::Fpp { entry, words, cell } = &mut c.callee else {
            // From the right: an argument's sequence runs where it is
            // pushed ([`Arg::Call`]), so the ones to its left know what it
            // computed (0x3F8AC, the converted words of 0x3F874).
            for a in c.args.iter_mut().rev() {
                match a {
                    Arg::Value { value, .. } | Arg::Temp { value, .. } => {
                        self.exprs(value, sure, new)
                    }
                    Arg::Address { addr, .. } => self.addr(addr, sure, new),
                    Arg::Call { call, .. } => {
                        self.call(call, sure, new, false);
                        if matches!(call.callee, Callee::Fpp { .. }) {
                            self.known.append(new);
                        }
                    }
                }
            }
            if let Some(x) = c.pointer_mut() {
                self.exprs(x, sure, new);
            }
            return false;
        };
        let Some((tree, w, a)) = read(words, &c.args) else {
            for a in &mut c.args {
                self.arg(a, sure, new);
            }
            return false;
        };
        // The arguments' own calls and temporaries; the tree's are renamed
        // once, here.
        let tail_words = words.split_off(w);
        let mut tail = c.args.split_off(a);
        let mut tree = tree;
        self.tree_args(&mut tree, sure, new);
        for a in &mut tail {
            if let Arg::Address {
                addr: Addr::Frame(o),
                ..
            } = a
            {
                if alone && tail_words == op::S_STORE_RET.to_be_bytes() {
                    if let Some(k) = self.find(&self.known, &tree) {
                        let t = *o;
                        self.again(k);
                        self.old.insert(t, k);
                        return true;
                    }
                }
            }
            self.arg(a, sure, new);
        }
        let mut known = self.known.clone();
        let before = known.len();
        let mut out = Out::default();
        self.value(&tree, &mut known, &mut out, false);
        if sure {
            new.extend(known.drain(before..));
        }
        out.words.extend(tail_words);
        out.args.extend(tail);
        *words = out.words;
        c.args = out.args;
        let first = u16::from_be_bytes([words[0], words[1]]);
        let sym = entry_of(entry, first);
        *cell = super::pic_cell_offset(&sym);
        false
    }

    fn arg(&mut self, a: &mut Arg, sure: bool, new: &mut Vec<Known>) {
        match a {
            Arg::Address {
                addr: Addr::Frame(o),
                writable,
                ..
            } => self.rename(o, *writable),
            Arg::Address { addr, .. } => self.addr(addr, sure, new),
            Arg::Value { value, .. } | Arg::Temp { value, .. } => self.exprs(value, sure, new),
            Arg::Call { call, .. } => {
                self.call(call, sure, new, false);
            }
        }
    }

    fn tree_args(&mut self, t: &mut Tree, sure: bool, new: &mut Vec<Known>) {
        match t {
            Tree::Load(_, a) => self.arg(a, sure, new),
            Tree::Const(_) => {}
            Tree::Un(_, x) => self.tree_args(x, sure, new),
            Tree::Bin(_, x, y) => {
                self.tree_args(x, sure, new);
                self.tree_args(y, sure, new);
            }
        }
    }

    fn stored(&mut self, a: &Addr, bytes: Option<u32>) {
        let x = self.exposed;
        self.known
            .retain(|k| !k.reads.iter().any(|(r, n)| x.may_change(a, bytes, r, *n)));
    }

    /// A routine called: everything it can reach may have changed.
    fn called(&mut self) {
        let x = self.exposed;
        self.known
            .retain(|k| !k.reads.iter().any(|(r, _)| x.memory(r)));
    }

    /// What the statement stores and the routines it calls, nested
    /// statements included.
    fn effects(&mut self, s: &Stmt) {
        if calls_routine(s) {
            self.called();
        }
        match &s.kind {
            StmtKind::Store { addr, value } => self.stored(addr, Some(value.ty().bytes())),
            StmtKind::StoreBits { addr, .. } => self.stored(addr, Some(4)),
            StmtKind::StoreBitElem { array: a, bytes, .. }
            | StmtKind::StoreSetMember { set: a, bytes, .. }
            | StmtKind::StoreSetRange { set: a, bytes, .. }
            | StmtKind::Copy { dst: a, bytes, .. }
            | StmtKind::VaryingCopy {
                dst: a,
                dst_bytes: bytes,
                ..
            } => self.stored(a, Some(*bytes)),
            StmtKind::StoreSetConst { set, bits } => self.stored(set, Some(bits.len() as u32)),
            StmtKind::Fill { start, .. } => self.stored(start, None),
            StmtKind::For(l) => {
                if let Some(h) = &l.home {
                    self.stored(h, Some(4));
                }
                self.stored(&Addr::Frame(l.index.offset), Some(4));
            }
            _ => {}
        }
        for b in s.kind.bodies() {
            for t in b {
                self.effects(t);
            }
        }
    }

    /// A nested sequence of statements entered with `known` known.
    fn nested(&mut self, b: &mut Vec<Stmt>, known: Vec<Known>) {
        self.block += 1;
        self.known = known;
        self.body(b);
        self.block += 1;
    }

    fn body(&mut self, b: &mut Vec<Stmt>) {
        let mut i = 0;
        while i < b.len() {
            if self.stmt(&mut b[i]) {
                b.remove(i);
            } else {
                i += 1;
            }
        }
    }

    /// One statement; true when it is to be left out.
    fn stmt(&mut self, s: &mut Stmt) -> bool {
        if calls_routine(s) {
            self.called();
        }
        let mut new = Vec::new();
        let n = &mut new;
        match &mut s.kind {
            StmtKind::Call(c) => {
                if self.call(c, true, n, true) {
                    return true;
                }
            }
            StmtKind::Store { addr, value } => {
                self.exprs(value, true, n);
                match addr {
                    Addr::Frame(o) => self.rename(o, true),
                    a => self.addr(a, true, n),
                }
            }
            StmtKind::SetResult(e) | StmtKind::Discard(e) => self.exprs(e, true, n),
            StmtKind::StoreBits { addr, value, .. } => {
                self.exprs(value, true, n);
                self.addr(addr, true, n);
            }
            StmtKind::StoreBitElem { array, index, .. } => {
                self.exprs(index, true, n);
                self.addr(array, true, n);
            }
            StmtKind::StoreSetMember { set, elem, .. } => {
                self.exprs(elem, true, n);
                self.addr(set, true, n);
            }
            StmtKind::StoreSetRange { set, lo, hi, .. } => {
                self.exprs(hi, true, n);
                self.exprs(lo, true, n);
                self.addr(set, true, n);
            }
            StmtKind::StoreSetConst { set, .. } => self.addr(set, true, n),
            StmtKind::Copy { dst, src, .. } | StmtKind::VaryingCopy { dst, src, .. } => {
                self.addr(src, true, n);
                self.addr(dst, true, n);
            }
            StmtKind::Fill { start, value, .. } => {
                self.exprs(value, true, n);
                self.addr(start, true, n);
            }
            StmtKind::If { cond, then_, else_ } => {
                self.cond(cond, true, n);
                self.known.append(&mut new);
                let at = self.known.clone();
                self.nested(then_, at.clone());
                self.nested(else_, at.clone());
                self.known = at;
                for b in [&*then_, &*else_] {
                    self.arm_effects(b);
                }
                return false;
            }
            StmtKind::Case {
                selector,
                arms,
                otherwise,
            } => {
                self.exprs(selector, true, n);
                self.known.append(&mut new);
                let at = self.known.clone();
                for a in arms.iter_mut() {
                    self.nested(&mut a.body, at.clone());
                }
                if let Some(o) = otherwise {
                    self.nested(o, at.clone());
                }
                self.known = at;
                for a in arms.iter() {
                    self.arm_effects(&a.body);
                }
                if let Some(o) = otherwise {
                    self.arm_effects(o);
                }
                return false;
            }
            // A loop's body and test start with nothing known (no site).
            StmtKind::Repeat { body, until } => {
                let at = std::mem::take(&mut self.known);
                self.nested(body, Vec::new());
                self.known.clear();
                if let Some(c) = until {
                    self.cond(c, false, n);
                }
                self.known = at;
                self.block += 1;
            }
            StmtKind::While { cond, body } => {
                let at = std::mem::take(&mut self.known);
                self.block += 1;
                self.cond(cond, false, n);
                self.nested(body, Vec::new());
                self.known = at;
            }
            StmtKind::For(l) => {
                self.exprs(&mut l.from, true, n);
                self.exprs(&mut l.to, true, n);
                let at = std::mem::take(&mut self.known);
                self.nested(&mut l.body, Vec::new());
                self.known = at;
            }
            // Reached from elsewhere.
            StmtKind::Label(_) => {
                self.known.clear();
                self.block += 1;
            }
            StmtKind::Exit
            | StmtKind::Next
            | StmtKind::Return
            | StmtKind::Disable
            | StmtKind::Enable
            | StmtKind::Goto(_) => {}
        }
        self.known.append(&mut new);
        self.effects(s);
        if s.kind.bodies().iter().any(|b| has_label(b)) {
            self.known.clear();
        }
        false
    }

    /// The effects of an `if`'s or a `case`'s arm on what is known after
    /// the statement: none when the arm ends in a `return` (gsr_text
    /// 0x3E0F0..0x3E0F8 stores the status and returns).
    fn arm_effects(&mut self, b: &[Stmt]) {
        if has_label(b) {
            self.known.clear();
        }
        if matches!(b.last(), Some(s) if s.kind == StmtKind::Return) {
            return;
        }
        for s in b {
            self.effects(s);
        }
    }
}

fn has_label(b: &[Stmt]) -> bool {
    let mut found = false;
    visit_stmts(b, &mut |s| found |= matches!(s.kind, StmtKind::Label(_)));
    found
}

fn is_fpp(c: &Call) -> bool {
    matches!(c.callee, Callee::Fpp { .. })
}

/// Whether `s`, the statements in it left out, calls a routine (the
/// interpreter is none).
fn calls_routine(s: &Stmt) -> bool {
    let mut found = match &s.kind {
        StmtKind::Call(c) => !is_fpp(c) || c.args.iter().any(inner),
        _ => false,
    };
    fn inner(a: &Arg) -> bool {
        matches!(a, Arg::Call { call, .. } if !is_fpp(call) || call.args.iter().any(inner))
    }
    stmt_exprs(s, &mut |e| {
        found |= matches!(e, Expr::Call { call, .. }
            if !is_fpp(call) || call.args.iter().any(inner))
    });
    found
}

/// The frame objects of `body` whose address goes elsewhere.
fn exposed(body: &[Stmt], uplevel: &[(i32, u32)]) -> Exposed {
    fn base(a: &Addr, out: &mut Vec<i32>) {
        match a {
            Addr::Frame(o) if !is_temp(*o) => out.push(*o),
            Addr::Index { base: b, .. } => base(b, out),
            Addr::Volatile { addr, .. } => base(addr, out),
            _ => {}
        }
    }
    fn call(c: &Call, out: &mut Vec<i32>) {
        for a in &c.args {
            match a {
                Arg::Address { addr, .. } => base(addr, out),
                Arg::Call { call: c, .. } => call(c, out),
                _ => {}
            }
        }
    }
    let mut frame: Vec<i32> = uplevel.iter().map(|u| u.0).collect();
    visit_stmts(body, &mut |s| {
        if let StmtKind::Call(c) = &s.kind {
            call(c, &mut frame);
        }
        stmt_exprs(s, &mut |e| match e {
            Expr::AddrOf(a) => base(a, &mut frame),
            Expr::Call { call: c, .. } => call(c, &mut frame),
            _ => {}
        });
    });
    Exposed { frame }
}

/// The webs in the order the code uses them, one list for each sequence
/// and for what is left of each statement.
fn uses(body: &mut [Stmt], out: &mut Vec<Vec<usize>>) {
    fn frames(a: &Arg, out: &mut Vec<usize>) {
        if let Arg::Address {
            addr: Addr::Frame(o),
            ..
        } = a
        {
            out.extend(web_of(*o));
        }
    }
    fn call(c: &Call, out: &mut Vec<Vec<usize>>) {
        let mut own = Vec::new();
        if is_fpp(c) {
            c.args.iter().for_each(|a| frames(a, &mut own));
        } else {
            for a in c.args.iter().rev() {
                if let Arg::Call { call: c, .. } = a {
                    call(c, out);
                    // Its result's address is pushed after it and read by
                    // the routine.
                    c.args.iter().last().into_iter().for_each(|a| frames(a, &mut own));
                }
                frames(a, &mut own);
            }
        }
        out.push(own);
    }
    for s in body {
        // A loop's test is after its body.
        let after = matches!(s.kind, StmtKind::Repeat { .. });
        if after {
            for b in bodies_mut(s) {
                uses(b, out);
            }
        }
        let from = out.len();
        if let StmtKind::Call(c) = &s.kind {
            call(c, out);
        }
        stmt_exprs(s, &mut |e| {
            if let Expr::Call { call: c, .. } = e {
                call(c, out);
            }
        });
        let seen: Vec<usize> = out[from..].concat();
        let mut rest = Vec::new();
        let taken: Vec<Vec<Stmt>> = bodies_mut(s).into_iter().map(std::mem::take).collect();
        super::real::frames_mut(s, &mut |o| {
            rest.extend(web_of(*o).filter(|w| !seen.contains(w)));
        });
        for (b, t) in bodies_mut(s).into_iter().zip(taken) {
            *b = t;
        }
        out.push(rest);
        if !after {
            for b in bodies_mut(s) {
                uses(b, out);
            }
        }
    }
}

fn bodies_mut(s: &mut Stmt) -> Vec<&mut Vec<Stmt>> {
    match &mut s.kind {
        StmtKind::If { then_, else_, .. } => vec![then_, else_],
        StmtKind::Repeat { body, .. } | StmtKind::While { body, .. } => vec![body],
        StmtKind::For(l) => vec![&mut l.body],
        StmtKind::Case {
            arms, otherwise, ..
        } => arms
            .iter_mut()
            .map(|a| &mut a.body)
            .chain(otherwise.as_mut())
            .collect(),
        _ => Vec::new(),
    }
}

/// The slots of the temporaries, in the order of the code: the free one
/// of the size freed last, or a new one below.  A sequence's temporaries
/// are free after it, in the order its arguments are pushed, its result's
/// after the copy (0x3E900 takes -88, -40 and -52 in turn, which 0x3E8AE
/// pushes as -88, ..., -52, ..., -40).  A value needed again gives its
/// slot back only when it is needed twice or more, the last time in the
/// same run of statements (Uncertain: 0x3E900 takes the slots of the two
/// products three statements use, while the four converted words two use
/// keep theirs, -44, -56, -60 and -64, as do those of
/// gsr_text_setup_axis_params, -104..-128).
fn slots(body: &mut [Stmt], webs: &[Web]) -> (Vec<(u32, u32)>, HashMap<usize, usize>) {
    let mut order = Vec::new();
    uses(body, &mut order);
    let mut last = HashMap::new();
    for (i, u) in order.iter().enumerate() {
        for &w in u {
            last.insert(w, i);
        }
    }
    let mut slots: Vec<(u32, u32)> = Vec::new();
    let mut of = HashMap::new();
    let mut free: Vec<usize> = Vec::new();
    let mut bytes = 0;
    for (i, u) in order.iter().enumerate() {
        for &w in u {
            if of.contains_key(&w) {
                continue;
            }
            let size = webs[w].bytes;
            let k = match free.iter().rposition(|&k| slots[k].0 == size) {
                Some(f) => free.remove(f),
                None => {
                    bytes += size;
                    slots.push((size, bytes));
                    slots.len() - 1
                }
            };
            of.insert(w, k);
        }
        let mut done: Vec<usize> = Vec::new();
        for &w in u.iter().rev() {
            let x = &webs[w];
            let back = x.again == 0 || x.again > 1 && x.last == x.block;
            if last[&w] == i && back && !done.contains(&w) {
                done.push(w);
            }
        }
        free.extend(done.iter().map(|w| of[w]));
    }
    (slots, of)
}

/// Keep the singles of `body` that are used again, and give the floating
/// point temporaries their slots anew; nothing when none is.
pub(super) fn keep_values(body: &mut Vec<Stmt>, uplevel: &[(i32, u32)]) {
    let sizes = super::real::temp_sizes();
    if sizes.is_empty() {
        return;
    }
    let size = |o: i32| sizes[(REAL_TEMP_BASE - o) as usize];
    let exposed = exposed(body, uplevel);
    let run = |body: &mut Vec<Stmt>, counts: Option<Vec<u32>>| {
        let mut pass = Pass {
            exposed: &exposed,
            counts,
            webs: Vec::new(),
            known: Vec::new(),
            block: 0,
            old: HashMap::new(),
            sizes: &size,
        };
        pass.body(body);
        pass.webs
    };
    let counts: Vec<u32> = run(&mut body.clone(), None).iter().map(|w| w.again).collect();
    if counts.iter().all(|&n| n == 0) {
        return;
    }
    let webs = run(body, Some(counts));
    let (slots, of) = slots(body, &webs);
    for s in body.iter_mut() {
        super::real::frames_mut(s, &mut |o| {
            if let Some(w) = web_of(*o) {
                *o = REAL_TEMP_BASE - of[&w] as i32;
            }
        });
    }
    super::real::set_slots(slots);
}
