//! Nested routines passed as routine parameters (ref 5.4): the block in the
//! passing routine's frame that the argument points at
//! ([`dpc_target::NestedPointer`]; bead domain-pascal-sr0t, domain-c's gap
//! 21).
//!
//! m68k: the DOMAIN C compiler's form (cc.m68k 6.9, Pascal Rev 8.89), 18
//! bytes of code written at entry, one block for each routine passed:
//!
//! ```text
//! 0C5506  move.w  #0x41f9,(-36,A6)      lea     A5's value,A0
//! 0C550C  move.l  A5,(-34,A6)
//! 0C5510  move.w  #0x43f9,(-30,A6)      lea     the static link,A1
//! 0C5516  move.l  A6,(-28,A6)
//! 0C551A  move.w  #0x4ef9,(-24,A6)      jmp     the routine
//! 0C5520  move.l  #0xc5496,(-22,A6)
//! 0C5526  nop
//! 0C5528  jsr     cache_$clear
//! ```
//!
//! dpc writes no `nop`, and moves A5 through an address register.
//! Without data of its own the unit has no A5 value to give: 0.
//! The routine takes its link from A1 and loads A5 itself (0x0C549E).

use super::*;
use dpc_sema::NestedPointer;

/// Pseudo frame offsets of the blocks until [`blocks`] places them.
const BLOCK_BASE: i32 = -0x2000_0000;
const SPACING: i32 = 64;

thread_local! {
    /// The nested routines that the routine being lowered passes.
    static BLOCKS: std::cell::RefCell<Vec<RoutineId>> = const { std::cell::RefCell::new(Vec::new()) };
}

pub(super) fn clear() {
    BLOCKS.with(|b| b.borrow_mut().clear());
}

/// The value passed for nested routine `r`.
pub(super) fn pointer(p: &Program, r: RoutineId, span: Span) -> Res<Expr> {
    best_effort(span, "a nested routine passed as an argument (no kernel site) is")?;
    if p.pic {
        return Err(unsupported(
            span,
            "a nested routine passed as an argument in a position-independent unit is",
        ));
    }
    let k = BLOCKS.with(|b| {
        let mut b = b.borrow_mut();
        match b.iter().position(|&x| x == r) {
            Some(k) => k,
            None => {
                b.push(r);
                b.len() - 1
            }
        }
    });
    let tag = i32::from(p.nested_pointer == Some(NestedPointer::Tagged));
    Ok(Expr::AddrOf(Addr::Frame(BLOCK_BASE - SPACING * k as i32 + tag)))
}

/// Give the blocks of routine `id` their places in the frame of `f`, and
/// fill them first of all.
pub(super) fn blocks(p: &Program, id: RoutineId, f: &mut Function) -> Res<()> {
    let passed = BLOCKS.with(|b| b.take());
    let Some(form) = p.nested_pointer.filter(|_| !passed.is_empty()) else {
        return Ok(());
    };
    let (bytes, align) = match form {
        NestedPointer::Trampoline => (18, 2),
        NestedPointer::Tagged => (2 * p.pointer_size, p.pointer_size),
        NestedPointer::Descriptor => (20, 4),
    };
    let mut out = Vec::new();
    for (k, &r) in passed.iter().enumerate() {
        let routine = p.routine(r);
        f.frame_size = (f.frame_size + bytes).next_multiple_of(align);
        let at = -(f.frame_size as i32);
        let from = BLOCK_BASE - SPACING * k as i32;
        crate::frame_offsets_mut(&mut f.body, &mut |o| {
            if (from..from + SPACING).contains(o) {
                *o = at + (*o - from);
            }
        });
        let parent = routine.parent.expect("a nested routine");
        let link = if parent == id {
            Expr::AddrOf(Addr::Frame(0))
        } else {
            match levels_out(p, id, parent) {
                Some(1) => Expr::AddrOf(Addr::Enclosing(0)),
                Some(l) => match outer(Addr::Frame(0), l, 0) {
                    Addr::Indirect { base, offset: 0 } => *base,
                    a => Expr::AddrOf(a),
                },
                None => unreachable!("visible only inside its parent"),
            }
        };
        let code = Expr::AddrOf(Addr::Symbol {
            name: routine.symbol.clone(),
            offset: 0,
        });
        let mut put = |o: i32, value: Expr| {
            out.push(StmtKind::Store {
                addr: Addr::Frame(at + o),
                value,
            })
        };
        match form {
            NestedPointer::Trampoline => {
                let word = |v: i64| Expr::Const {
                    value: v,
                    ty: Scalar { width: Width::Word, sign: Sign::Signed, ..ptr_scalar(p) },
                };
                let base = match UNIT_DATA.with(|d| d.borrow().contains(&f.data_section)) {
                    true => Expr::AddrOf(Addr::Static(0)),
                    false => Expr::Const { value: 0, ty: ptr_scalar(p) },
                };
                put(0, word(0x41f9));
                put(2, base);
                put(6, word(0x43f9));
                put(8, link);
                put(12, word(0x4ef9));
                put(14, code);
                out.push(StmtKind::Call(Call {
                    callee: Callee::External("CACHE_$CLEAR".into()),
                    args: Vec::new(),
                    pad: 0,
                    link: None,
                    abi: None,
                    nosave: false,
                }));
            }
            NestedPointer::Tagged => {
                put(0, code);
                put(p.pointer_size as i32, link);
            }
            NestedPointer::Descriptor => {
                put(16, link);
                out.push(StmtKind::Copy {
                    dst: Addr::Frame(at),
                    src: Addr::Symbol { name: routine.symbol.clone(), offset: 0 },
                    bytes: 16,
                    chars: false,
                });
            }
        }
    }
    let span = f.span;
    f.body.splice(0..0, out.into_iter().map(|kind| Stmt { kind, span }));
    Ok(())
}
