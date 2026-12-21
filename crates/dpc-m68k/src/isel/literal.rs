//! Rev 8.89: a run of constant stores copied from one literal block
//! (Reported by domain-c, its gap 80; bead domain-pascal-2gdjs).
//!
//! Consecutive statements of one statement sequence that store word or
//! longword constants into one object (not bytes, [`const_store`]; not a
//! variable of [`moved_constants`]), each just above the one before, more
//! than 8 bytes in all and not all zero, are one copy of their bytes from
//! a literal in the code section's pool: `lea (lit,PC),A0; lea
//! (d,An),A1; move.l (A0)+,(A1)+ ...; move.l (A0),(A1)`, a last word
//! `move.w (A0),(A1)` (DOMAIN C 6.9, cc.m68k: type_exp 0x045C64, 12 bytes;
//! init_graph 0x0C7412, the 20 bytes of `degree` .. `w24` of a
//! `reg_range_t`, the run ended below by `num`'s computed value and above
//! by the gap at `w26`; 0x060E96 14 bytes into the frame; 0x0C3EE8 10
//! bytes).  Up to 8 bytes the stores stay apart.
//!
//! A run all zero of 12 bytes or more is cleared instead, `lea
//! (d,An),A1; clr.l (A1)+ ...; clr.l (A1)`, a last word `clr.w (A1)` (bead domain-pascal-01i9j): of
//! cc.a88k's runs through a pointer 57 of 8 bytes are apart and 23 of 26
//! of 12 bytes or more cleared so.  Apart: through a `with` record's
//! address (OBJ_$MAP, STACK_OPERAND; a run not all zero is a block there
//! too, INITIALIZE_STMT_NODES), and CLEAR_LITERAL_POOL, which has no
//! `link`: not Pascal's.
//!
//! Not known: stores that are not in ascending order.

use std::borrow::Cow;

use dpc_ir::{Addr, Expr, Function, PoolConst, Stmt, StmtKind};

use super::{moved_constants, split_addr};

/// The pool key of a literal block: blocks of equal bytes share a cell.
const LITERAL_KEY: u32 = u32::MAX - 1;

/// The key of a run of zeros: never laid out, cleared in place
/// (`clr.l (A1)+ ...`; [`super::Selector::copy`]).
pub(super) const ZERO_KEY: u32 = u32::MAX - 2;

/// `f` with its runs of constant stores (the module doc) copied from
/// literal blocks (`f` itself when it has none).
pub(super) fn literal_runs(f: &Function) -> Cow<'_, Function> {
    let mut body = f.body.clone();
    if !seq(&mut body, f, &mut Vec::new()) {
        return Cow::Borrowed(f);
    }
    let mut g = f.clone();
    g.body = body;
    Cow::Owned(g)
}

/// A constant store's base, offset and big-endian bytes.
fn const_store(st: &Stmt) -> Option<(Addr, i32, Vec<u8>)> {
    let StmtKind::Store {
        addr,
        value: Expr::Const { value, ty },
    } = &st.kind
    else {
        return None;
    };
    if matches!(addr, Addr::Volatile { .. }) {
        return None;
    }
    let (base, off) = split_addr(addr)?;
    let n = ty.bytes() as usize;
    // A byte ends the run: PROCESS_STATEMENTS stores `ctx`'s 28 bytes from
    // a literal and its `subst := false` apart; COFF_SYM_DMP (cc.a88k
    // 0x0A96E6..0x0A96FC) has 8 bytes before two `char`s, all apart.
    if !matches!(n, 2 | 4) {
        return None;
    }
    let bytes = (*value as u64).to_be_bytes()[8 - n..].to_vec();
    Some((base, off, bytes))
}

/// Rewrite the runs of `body` and of the sequences nested in it.
/// `temps`: the frame temporaries so far that hold a `with` record's
/// address in a variable of [`moved_constants`].
fn seq(body: &mut Vec<Stmt>, f: &Function, temps: &mut Vec<i32>) -> bool {
    let mut changed = false;
    for st in body.iter_mut() {
        if let StmtKind::Store { addr: Addr::Frame(o), value: Expr::AddrOf(a) } = &st.kind {
            if moved_constants(a, &f.uplevel_refs, &f.open_statics, temps) {
                temps.push(*o);
            }
        }
        changed |= match &mut st.kind {
            StmtKind::If { then_, else_, .. } => seq(then_, f, temps) | seq(else_, f, temps),
            StmtKind::Repeat { body, .. } | StmtKind::While { body, .. } => seq(body, f, temps),
            StmtKind::For(l) => seq(&mut l.body, f, temps),
            StmtKind::Case {
                arms, otherwise, ..
            } => {
                let mut c = false;
                for a in arms {
                    c |= seq(&mut a.body, f, temps);
                }
                if let Some(x) = otherwise {
                    c |= seq(x, f, temps);
                }
                c
            }
            _ => false,
        };
    }
    let mut out: Vec<Stmt> = Vec::with_capacity(body.len());
    let mut i = 0;
    while i < body.len() {
        let Some((base, start, first)) = const_store(&body[i]) else {
            out.push(body[i].clone());
            i += 1;
            continue;
        };
        let mut bytes = first;
        let mut j = i + 1;
        while j < body.len() {
            match const_store(&body[j]) {
                Some((b, o, v)) if b == base && o == start + bytes.len() as i32 => {
                    bytes.extend(v);
                    j += 1;
                }
                _ => break,
            }
        }
        let zero = bytes.iter().all(|&b| b == 0);
        let dst = match &body[i].kind {
            StmtKind::Store { addr, .. } => addr.clone(),
            _ => unreachable!("a constant store"),
        };
        // Not in a variable whose constants go by `move`, a 0 as `move
        // #0` ([`moved_constants`]): stored apart (initialize_legal_specs
        // 0x060DB8 `move.w #192,(A5); move.w #240,(2,A5); ...`;
        // gspace_$open 0x07EEA8, 12 bytes; perfinit 0x0968F0, 36 through a
        // `with` pointer).  The unit's exported data, whose 0 is `clr`,
        // has blocks (initialize_module 0x07D914 `lea (312,A5),A1; clr.l
        // (A1)+; ...`; target_properties$cpu_rev_specific 0x0B9E7A, 12
        // bytes of a literal), as has another unit's object
        // (unix_obj_init 0x0A1332, 12 zero bytes).
        let moved = moved_constants(&dst, &f.uplevel_refs, &f.open_statics, temps);
        // Zeros through a `with` record's address are apart too (all three
        // sites of cc.a88k: obj_$map 0x08BEFE, stack_operand 0x04B75C,
        // perfinit; bead domain-pascal-7x6kp).
        let with = zero && matches!(&base, Addr::Indirect { base, .. }
            if matches!(&**base, Expr::Load { addr: Addr::Frame(o), .. } if f.with_temps.contains(o)));
        // Ten zero bytes are apart (init_graph 0x0C7424 `clr.l (28,A2);
        // clr.w (32,A2); clr.l (34,A2)`), twelve a block.
        let least = if zero { 12 } else { 10 };
        if bytes.len() >= least && !moved && !with && start % 2 == 0 {
            let span = body[i].span;
            let n = bytes.len() as u32;
            out.push(Stmt {
                kind: StmtKind::Copy {
                    dst,
                    src: Addr::Const(PoolConst {
                        bytes,
                        key: if zero { ZERO_KEY } else { LITERAL_KEY },
                        symbol: None,
                        text: None,
                    }),
                    bytes: n,
                    chars: false,
                },
                span,
            });
            changed = true;
        } else {
            out.extend(body[i..j].iter().cloned());
        }
        i = j;
    }
    *body = out;
    changed
}
