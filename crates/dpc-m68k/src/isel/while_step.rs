//! Pointers stepped through arrays in `while` and `repeat` loops
//! (codegen-patterns 7.4, "Pointers stepped in `while` and `repeat`
//! loops"; bead domain-pascal-j8pw).
//!
//! A local that such a loop steps once each pass by a constant is an
//! induction variable, and an array indexed by it is reached through a
//! pointer stepped with it, as in a `for` loop: NETBUF_$RTN_PKT 0xE0F0F4
//! `movea.l (16,A6),A0; lea (4,A0),A2; ...; move.l (-4,A2),-(SP); ...;
//! addq.l #4,A2`, the index itself gone where nothing else reads it;
//! PKT_$COPY_TO_PA 0xE12568 `addq.w #1,(-40,A6); addq.l #4,A2; pea
//! (-4,A2)`, kept since it is read after the loop.
//!
//! This pass rewrites the function before selection: the pointer is a
//! temporary held in an address register like a `with` record's
//! ([`Function::with_temps`]), formed before the loop, stepped right after
//! the index, and the elements become objects at a displacement from it.

use dpc_ir::{Addr, BinOp, Expr, Function, Stmt, StmtKind, WITH_TEMP_BASE};

use super::{
    addr_reads_frame, addrs_mut, assigns_index, is_index, loop_invariant_pointer, step_update,
    walk, Node,
};

/// `f` with its `while` and `repeat` loops' arrays stepped, or `None` when
/// there is nothing to step.
pub(super) fn stepped(f: &Function) -> Option<Function> {
    // The Rev 8.89 compiler indexes them: DOMAIN C 6.9's BV_$AND_TO (cc.a88k
    // 0x225040) `move.w D1,D0; lsl.w #2,D0; move.l (0,A0,D0.w),D4; and.l
    // (0,A1,D0.w),D4; move.l D4,(0,A2,D0.w); addq.w #1,D1`.
    if f.compiler_revision.as_deref() == Some("8.89") {
        return None;
    }
    let mut g = f.clone();
    let mut body = std::mem::take(&mut g.body);
    let mut indices = Vec::new();
    seq(&mut body, &mut g, &f.body, &mut indices);
    g.body = body;
    if indices.is_empty() {
        return None;
    }
    for off in indices {
        drop_unread(&mut g.body, off);
    }
    Some(g)
}

/// Whether the variable at frame offset `off` is only loaded and stored by
/// itself in `body`: not addressed, not part of a larger object reached as
/// a whole, not a `for` loop's index.
fn plain_scalar(body: &[Stmt], off: i32) -> bool {
    let (mut all, mut plain) = (0, 0);
    let mut copy = body.to_vec();
    dpc_ir::frame_offsets_mut(&mut copy, &mut |o| all += (*o == off) as usize);
    walk(body, &mut |n| {
        if let Node::Expr(Expr::Load { addr: Addr::Frame(o), .. }) = n {
            plain += (*o == off) as usize;
        }
    });
    dpc_ir::visit_stmts(body, &mut |st| {
        if let StmtKind::Store { addr: Addr::Frame(o), .. } = &st.kind {
            plain += (*o == off) as usize;
        }
    });
    all == plain && !assigns_index(body, off)
}

fn stores(body: &[Stmt], off: i32) -> usize {
    let mut n = 0;
    dpc_ir::visit_stmts(body, &mut |st| {
        if let StmtKind::Store { addr: Addr::Frame(o), .. } = &st.kind {
            n += (*o == off) as usize;
        }
    });
    n
}

/// The signed step of `x := x + k` or `x := x - k`.
fn step_of(st: &Stmt) -> Option<(i32, i64)> {
    let (k, _) = step_update(st)?;
    match &st.kind {
        StmtKind::Store {
            addr: Addr::Frame(o),
            value: Expr::Binary { op, .. },
        } => Some((*o, if *op == BinOp::Sub { -k } else { k })),
        _ => None,
    }
}

/// The value the variable at `off` has before statement `at` of `body`.
fn value_before(body: &[Stmt], at: usize, off: i32) -> Option<i64> {
    for st in body[..at].iter().rev() {
        if let StmtKind::Store { addr: Addr::Frame(o), value } = &st.kind {
            if *o == off {
                return match value {
                    Expr::Const { value, .. } => Some(*value),
                    _ => None,
                };
            }
        }
        if matches!(st.kind, StmtKind::Label(_)) || stores(std::slice::from_ref(st), off) > 0 {
            return None;
        }
    }
    None
}

fn has_label(body: &[Stmt]) -> bool {
    let mut hit = false;
    dpc_ir::visit_stmts(body, &mut |st| hit |= matches!(st.kind, StmtKind::Label(_)));
    hit
}

/// The array at `base` from the place its pointer is formed from: the
/// address with the array's own offset taken off, and that offset, which
/// the elements' displacements keep (`stepped_pointers`).
fn split(base: &Addr) -> Option<(Addr, i32)> {
    Some(match base {
        Addr::Indirect { base, offset } => (Addr::Indirect { base: base.clone(), offset: 0 }, *offset),
        Addr::Static(o) => (Addr::Static(0), *o),
        Addr::Frame(o) => (Addr::Frame(*o), 0),
        Addr::Symbol { name, offset } => (Addr::Symbol { name: name.clone(), offset: 0 }, *offset),
        _ => return None,
    })
}

fn moved(a: &Addr, by: i32) -> Addr {
    let mut a = a.clone();
    match &mut a {
        Addr::Indirect { offset, .. } | Addr::Symbol { offset, .. } => *offset += by,
        Addr::Static(o) | Addr::Frame(o) => *o += by,
        _ => unreachable!("split() gives no other address"),
    }
    a
}

/// The arrays of `body` at the index at `off`, their element size and the
/// index expression, in the order of first use.
fn arrays(body: &[Stmt], off: i32, f: &Function) -> Vec<(Addr, u32, Expr)> {
    let mut out: Vec<(Addr, u32, Expr)> = Vec::new();
    super::walk_eval(body, &mut |n| {
        let Node::Addr(Addr::Index { base, index, scale, offset }) = n else {
            return;
        };
        if !is_index(index, off) || addr_reads_frame(base, off) {
            return;
        }
        // Bytes cost nothing to index: stepped only where the access itself
        // can step the pointer, `move.b (A2)+,D5` (TTY_$I_PUT_CHARS
        // 0xE1B07A, `buf[n + 1]` before `n := n + 1`); DIR_$FIND_ENTRY
        // 0xE4CAA8 and VFMT_$MAIN 0xE6AB8C, whose index is stepped first,
        // are `move.b (-1,A0,D0.w),D2`.
        if *scale == 1 && (*offset != own_offset(base) || uses(body, base, off) != 1) {
            return;
        }
        let fixed = match &**base {
            Addr::Indirect { base: p, offset } => {
                (-0x7000..0x7000).contains(offset) && loop_invariant_pointer(p, body, &f.uplevel_refs)
            }
            Addr::Static(_) | Addr::Frame(_) | Addr::Symbol { .. } => true,
            _ => false,
        };
        // One pointer an array; an element at the index in another width stays
        // indexed (SMD_$FREE_HDM 0xE6DB0C `move.w (-6,A2,D2.w),D5`).
        if fixed && !out.iter().any(|(b, s, _)| *b == **base && s == scale) {
            out.push(((**base).clone(), *scale, (**index).clone()));
        }
    });
    out
}

/// What brings an element's address to the array's first byte.
fn own_offset(base: &Addr) -> i32 {
    split(base).map_or(i32::MIN, |(_, own)| -own)
}

/// How many elements of the array at `base` are reached at the index.
fn uses(body: &[Stmt], base: &Addr, off: i32) -> usize {
    let mut n = 0;
    walk(body, &mut |x| {
        if let Node::Addr(Addr::Index { base: b, index, .. }) = x {
            n += (**b == *base && is_index(index, off)) as usize;
        }
    });
    n
}

/// The parts of a loop's `body` that leave it, taken out: not part of the
/// loop, their elements are reached by the index (SMD_$FREE_HDM 0xE6DB3A
/// `lsl.w #2,D6; lea (0,A2,D6.w),A0` where the loop steps A0).  `inner`:
/// inside a nested loop, which an `exit` leaves alone.
fn take_leaving(body: &mut [Stmt], inner: bool, out: &mut Vec<Vec<Stmt>>, marks: &mut Vec<bool>) {
    let mut each = |b: &mut Vec<Stmt>, inner: bool| {
        let leaves = b.last().is_some_and(|s| match &s.kind {
            StmtKind::Exit => !inner,
            StmtKind::Return | StmtKind::Goto(_) => true,
            _ => false,
        });
        marks.push(leaves);
        if leaves {
            out.push(std::mem::take(b));
        } else {
            take_leaving(b, inner, out, marks);
        }
    };
    for st in body {
        match &mut st.kind {
            StmtKind::If { then_, else_, .. } => {
                each(then_, inner);
                each(else_, inner);
            }
            StmtKind::For(l) => each(&mut l.body, true),
            StmtKind::While { body, .. } | StmtKind::Repeat { body, .. } => each(body, true),
            StmtKind::Case { arms, otherwise, .. } => {
                for a in arms {
                    each(&mut a.body, inner);
                }
                if let Some(o) = otherwise {
                    each(o, inner);
                }
            }
            _ => {}
        }
    }
}

/// [`take_leaving`] undone: the same walk, an emptied part given its
/// statements back.
fn put_leaving(body: &mut [Stmt], parts: &mut std::vec::IntoIter<Vec<Stmt>>, marks: &mut std::vec::IntoIter<bool>) {
    let mut each = |b: &mut Vec<Stmt>| {
        if marks.next().expect("one mark for each part") {
            *b = parts.next().expect("a part for each mark");
        } else {
            put_leaving(b, parts, marks);
        }
    };
    for st in body {
        match &mut st.kind {
            StmtKind::If { then_, else_, .. } => {
                each(then_);
                each(else_);
            }
            StmtKind::For(l) => each(&mut l.body),
            StmtKind::While { body, .. } | StmtKind::Repeat { body, .. } => each(body),
            StmtKind::Case { arms, otherwise, .. } => {
                for a in arms {
                    each(&mut a.body);
                }
                if let Some(o) = otherwise {
                    each(o);
                }
            }
            _ => {}
        }
    }
}

fn seq(body: &mut Vec<Stmt>, f: &mut Function, whole: &[Stmt], done: &mut Vec<i32>) {
    let mut k = 0;
    while k < body.len() {
        match &mut body[k].kind {
            StmtKind::If { then_, else_, .. } => {
                seq(then_, f, whole, done);
                seq(else_, f, whole, done);
            }
            StmtKind::For(l) => seq(&mut l.body, f, whole, done),
            StmtKind::Case { arms, otherwise, .. } => {
                for a in arms {
                    seq(&mut a.body, f, whole, done);
                }
                if let Some(o) = otherwise {
                    seq(o, f, whole, done);
                }
            }
            StmtKind::While { body: b, .. } | StmtKind::Repeat { body: b, .. } => {
                seq(b, f, whole, done);
                let mut inner = std::mem::take(b);
                let before = loop_(&mut inner, f, whole, done, |off| value_before(body, k, off));
                if let StmtKind::While { body: b, .. } | StmtKind::Repeat { body: b, .. } =
                    &mut body[k].kind
                {
                    *b = inner;
                }
                let n = before.len();
                body.splice(k..k, before);
                k += n;
            }
            _ => {}
        }
        k += 1;
    }
}

/// Whether the variable pointer `p` is loaded from is read in `body` alone.
fn only_here(whole: &[Stmt], body: &[Stmt], p: &Expr) -> bool {
    let reads = |b: &[Stmt]| {
        let mut n = 0;
        walk(b, &mut |x| n += matches!(x, Node::Expr(e) if e == p) as usize);
        n
    };
    matches!(p, Expr::Load { addr: Addr::Frame(_), .. }) && reads(whole) == reads(body)
}

/// Step the arrays of one loop's `body`.  -> the statements that form the
/// pointers, for before the loop.
fn loop_(
    body: &mut Vec<Stmt>,
    f: &mut Function,
    whole: &[Stmt],
    done: &mut Vec<i32>,
    start: impl Fn(i32) -> Option<i64>,
) -> Vec<Stmt> {
    let mut before = Vec::new();
    if has_label(body) {
        return before;
    }
    let steps: Vec<(i32, i64)> = body
        .iter()
        .filter_map(step_of)
        .filter(|&(off, _)| stores(body, off) == 1)
        .collect();
    if steps.is_empty() {
        return before;
    }
    let (mut parts, mut marks) = (Vec::new(), Vec::new());
    take_leaving(body, false, &mut parts, &mut marks);
    for (off, by) in steps {
        if !plain_scalar(whole, off)
            || f.uplevel_refs.iter().any(|&(u, n)| u <= off && off < u + n as i32)
        {
            continue;
        }
        let first = start(off);
        for (base, scale, index) in arrays(body, off, f) {
            let Some((from, own)) = split(&base) else {
                continue;
            };
            let tmp = WITH_TEMP_BASE - 8 * f.with_temps.len() as i32;
            let ty = dpc_ir::pointer_type();
            let span = body[0].span;
            let formed = match first {
                Some(v) => {
                    let Ok(d) = i32::try_from(v * scale as i64) else { continue };
                    if !(-0x7000..0x7000).contains(&d) {
                        continue;
                    }
                    match &from {
                        // The pointer variable itself, where nothing else
                        // reads it: `movea.l (12,A6),A2` (TTY_$I_PUT_CHARS
                        // 0xE1B072); else `lea (A0),A2` (PKT_$COPY_TO_PA).
                        Addr::Indirect { base: p, .. } if d == 0 && only_here(whole, body, p) => (**p).clone(),
                        _ => Expr::AddrOf(moved(&from, d)),
                    }
                }
                None => Expr::AddrOf(Addr::Index {
                    base: Box::new(from),
                    index: Box::new(index.clone()),
                    scale,
                    offset: 0,
                }),
            };
            f.with_temps.push(tmp);
            before.push(Stmt {
                kind: StmtKind::Store { addr: Addr::Frame(tmp), value: formed },
                span,
            });
            let ptr = || Expr::Load { addr: Addr::Frame(tmp), ty };
            addrs_mut(body, &mut |a| {
                let at = match a {
                    Addr::Index { base: b, index: i, scale: s, offset }
                        if *s == scale && **b == base && **i == index =>
                    {
                        *offset
                    }
                    _ => return,
                };
                *a = Addr::Indirect { base: Box::new(ptr()), offset: own + at };
            });
            let at = body.iter().position(|s| step_of(s).is_some_and(|s| s.0 == off));
            let at = at.expect("the index's step is in the body");
            let k = by * scale as i64;
            body.insert(
                at + 1,
                Stmt {
                    kind: StmtKind::Store {
                        addr: Addr::Frame(tmp),
                        value: Expr::Binary {
                            op: if k < 0 { BinOp::Sub } else { BinOp::Add },
                            lhs: Box::new(ptr()),
                            rhs: Box::new(Expr::Const { value: k.abs(), ty: dpc_ir::Scalar::signed(dpc_ir::Width::Long) }),
                            ty,
                        },
                    },
                    span: body[at].span,
                },
            );
            if !done.contains(&off) {
                done.push(off);
            }
        }
    }
    put_leaving(body, &mut parts.into_iter(), &mut marks.into_iter());
    before
}

/// Drop the variable at `off` where only its own steps read it
/// (NETBUF_$RTN_PKT).
fn drop_unread(body: &mut Vec<Stmt>, off: i32) {
    let (mut reads, mut steps, mut pure) = (0, 0, true);
    walk(body, &mut |n| {
        if let Node::Expr(Expr::Load { addr: Addr::Frame(o), .. }) = n {
            reads += (*o == off) as usize;
        }
    });
    dpc_ir::visit_stmts(body, &mut |st| {
        if step_of(st).is_some_and(|s| s.0 == off) {
            steps += 1;
        } else if let StmtKind::Store { addr: Addr::Frame(o), value } = &st.kind {
            pure &= *o != off || matches!(value, Expr::Const { .. });
        }
    });
    if reads != steps || !pure {
        return;
    }
    fn go(body: &mut Vec<Stmt>, off: i32) {
        body.retain(|st| !matches!(&st.kind, StmtKind::Store { addr: Addr::Frame(o), .. } if *o == off));
        for st in body {
            match &mut st.kind {
                StmtKind::If { then_, else_, .. } => {
                    go(then_, off);
                    go(else_, off);
                }
                StmtKind::For(l) => go(&mut l.body, off),
                StmtKind::While { body, .. } | StmtKind::Repeat { body, .. } => go(body, off),
                StmtKind::Case { arms, otherwise, .. } => {
                    for a in arms {
                        go(&mut a.body, off);
                    }
                    if let Some(o) = otherwise {
                        go(o, off);
                    }
                }
                _ => {}
            }
        }
    }
    go(body, off);
}
