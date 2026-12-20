//! Pascal Rev 8.89: a routine that needs no frame has none (bead
//! domain-pascal-m8q6a).
//!
//! No `link`/`unlk` in a routine that calls nothing, saves no register (A5
//! counts) and keeps no local in memory; its parameters are read at
//! `(4,SP)` up, where a frame has them at `(8,A6)`.  Reported by domain-c
//! from DOMAIN C 6.9: the 162 such routines of cc.a88k (of up to 0x400
//! bytes) have no `link` and its 448 other leaf routines have one; cc.m68k
//! the same where read, e.g. end_of_text_chain 0x59C84, push_current_state
//! 0x409C0.  One that reads its parent's variables through A1 has none
//! either (cpbyte cc.m68k 0xD3BAC `movea.l A1,A0; move.b (4,SP),D0`; bead
//! domain-pascal-eefmb); through `(A6)`, the parent its only caller, it
//! keeps the frame.  SR10.2's compiler gives every such routine a frame
//! (codegen-patterns 2).

use crate::insn::{Ea, Insn, Reg, RegNo};

const FP: RegNo = 6;
const SP: RegNo = 7;

/// Take the frame off `out`, a whole routine's final code, when nothing in
/// it needs one.
pub fn drop_frame(out: &mut Vec<Insn>) {
    if !out.iter().all(frameless) {
        return;
    }
    out.retain(|i| !matches!(i, Insn::Link { .. } | Insn::Unlk));
    for i in out.iter_mut() {
        for ea in i.eas_mut() {
            match ea {
                Ea::Disp(d, a) | Ea::Idx(d, a, ..) | Ea::Idx2(d, a, ..) if *a == FP => {
                    *d -= 4;
                    *a = SP;
                }
                _ => {}
            }
        }
    }
}

/// Whether `i` can stand without the frame: no call, push, save or other
/// use of SP, and A6 only as a parameter's base.
fn frameless(i: &Insn) -> bool {
    match i {
        Insn::Link { .. } | Insn::Unlk | Insn::Rts => true,
        Insn::Jsr(_)
        | Insn::Bsr { .. }
        | Insn::Jmp(_)
        | Insn::Pea(_)
        | Insn::MovemSave { .. }
        | Insn::MovemRestore { .. }
        | Insn::MovemRestoreInd { .. }
        | Insn::MovemOne { .. }
        | Insn::Encoded { .. }
        | Insn::NosaveWrites => false,
        Insn::Movea { dst, .. } | Insn::Lea { dst, .. } if *dst >= FP => false,
        _ => i.eas().iter().all(|ea| match ea {
            Ea::Disp(d, FP) | Ea::Idx(d, FP, ..) | Ea::Idx2(d, FP, ..) => *d >= 8,
            Ea::Reg(Reg::A(a))
            | Ea::Ind(a)
            | Ea::Disp(_, a)
            | Ea::Idx(_, a, ..)
            | Ea::Idx2(_, a, ..)
            | Ea::PreDec(a)
            | Ea::PostInc(a) => *a < FP,
            _ => true,
        }),
    }
}
