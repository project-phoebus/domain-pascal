//! Rev 8.89: a run of constant stores copied from one literal block
//! (Reported by domain-c, its gap 80; bead domain-pascal-2gdjs).
//!
//! Consecutive statements of one statement sequence that store word or
//! longword constants through one pointer or into the frame (not the
//! unit's own data, not bytes: [`const_store`]), each just above the one
//! before, more
//! than 8 bytes in all and not all zero, are one copy of their bytes from
//! a literal in the code section's pool: `lea (lit,PC),A0; lea
//! (d,An),A1; move.l (A0)+,(A1)+ ...; move.l (A0),(A1)`, a last word
//! `move.w (A0),(A1)` (DOMAIN C 6.9, cc.m68k: type_exp 0x045C64, 12 bytes;
//! init_graph 0x0C7412, the 20 bytes of `degree` .. `w24` of a
//! `reg_range_t`, the run ended below by `num`'s computed value and above
//! by the gap at `w26`; 0x060E96 14 bytes into the frame; 0x0C3EE8 10
//! bytes).  Up to 8 bytes the stores stay apart; a run of zeros too
//! (init_graph's `prefer` .. `defs` are `clr`s).
//!
//! Best effort (not byte-identical) where the image's grouping is not
//! known: a run of all zeros of 14 bytes or more (`clr.l (A1)+`, reported,
//! not done here), stores that are not in ascending order.

use std::borrow::Cow;

use dpc_ir::{Addr, Expr, Function, PoolConst, Stmt, StmtKind};

use super::split_addr;

/// The pool key of a literal block: blocks of equal bytes share a cell.
const LITERAL_KEY: u32 = u32::MAX - 1;

/// `f` with its runs of constant stores (the module doc) copied from
/// literal blocks (`f` itself when it has none).
pub(super) fn literal_runs(f: &Function) -> Cow<'_, Function> {
    let mut body = f.body.clone();
    if !seq(&mut body) {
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
    // Not the unit's own data or another unit's object: stored apart
    // (cc.m68k initialize_legal_specs 0x060DB8, `move.w #192,(A5);
    // move.w #240,(2,A5); ...` word by word).
    if !matches!(base, Addr::Indirect { .. } | Addr::Frame(_)) {
        return None;
    }
    let n = ty.bytes() as usize;
    // Not a byte: COFF_SYM_DMP (cc.a88k 0x0A96E6..0x0A96FC) stores
    // `.file`'s value, section, type, class and auxiliary count (10
    // bytes, the last two `char`s) apart.
    if !matches!(n, 2 | 4) {
        return None;
    }
    let bytes = (*value as u64).to_be_bytes()[8 - n..].to_vec();
    Some((base, off, bytes))
}

/// Rewrite the runs of `body` and of the sequences nested in it.
fn seq(body: &mut Vec<Stmt>) -> bool {
    let mut changed = false;
    for st in body.iter_mut() {
        changed |= match &mut st.kind {
            StmtKind::If { then_, else_, .. } => seq(then_) | seq(else_),
            StmtKind::Repeat { body, .. } | StmtKind::While { body, .. } => seq(body),
            StmtKind::For(l) => seq(&mut l.body),
            StmtKind::Case {
                arms, otherwise, ..
            } => {
                let mut c = false;
                for a in arms {
                    c |= seq(&mut a.body);
                }
                if let Some(x) = otherwise {
                    c |= seq(x);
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
        if bytes.len() > 8 && bytes.iter().any(|&b| b != 0) && bytes.len() % 2 == 0 && start % 2 == 0 {
            let span = body[i].span;
            let dst = match &body[i].kind {
                StmtKind::Store { addr, .. } => addr.clone(),
                _ => unreachable!("a constant store"),
            };
            let n = bytes.len() as u32;
            out.push(Stmt {
                kind: StmtKind::Copy {
                    dst,
                    src: Addr::Const(PoolConst {
                        bytes,
                        key: LITERAL_KEY,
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
