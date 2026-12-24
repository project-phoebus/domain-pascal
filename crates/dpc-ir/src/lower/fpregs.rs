//! Real arithmetic as MC68881 instructions (`-cpu mathchip`; bead
//! domain-pascal-ruojw).  The one Pascal unit of SR10.2 that shows them is
//! lib_$cvfp_io of /lib/syslib.881 (../source
//! evidence/lib/syslib.881/dpc-gaps.md).
//!
//! The sequences keep the interpreter's words ([`super::real`]); the
//! selector makes instructions of those it knows ([`native_words`]).  Here
//! the double locals are found that the routine keeps in FP2..FP7, in
//! extended precision, over statements and round loops: `lib_$cv_dfp_out`'s
//! `y` in FP2 from 0x895C to 0x8A58, `lib_$cv_fp_in`'s `value` from 0x8566
//! to 0x868E.  Its slot in the frame stays, and holds it where a call takes
//! its address (0x8960 `fmoved fp2,(-104,A6); pea (-104,A6)`; read back
//! after a call that may write it, 0x86BC..0x86DC).

use super::real::{frames_in, op};
use super::*;

/// The pseudo frame offset of FP0; FPk is `k` below it.
const FP_BASE: i32 = -0x6000_0000;

/// The floating point register a pseudo frame offset stands for.
pub fn fp_register(o: i32) -> Option<u8> {
    (FP_BASE - 7..=FP_BASE).contains(&o).then(|| (FP_BASE - o) as u8)
}

/// The bytes after an operation word that belong to it.
pub fn inline_bytes(w: u16) -> usize {
    match w {
        0xFFAA | 0x0008 | 0x0014 | 0x0020 | 0x002C | 0x0038 | 0x0044 | 0x0050 | 0x0134 => 4,
        0x0078 | 0x0088 | 0x0090 | 0x0098 | 0x00A0 | 0x00A8 | 0x00B0 | 0x00B8 | 0x014C => 8,
        _ => 0,
    }
}

/// The words of a sequence that take an operand of the call, in order.
pub fn operand_words(words: &[u8]) -> Vec<u16> {
    let (mut i, mut out) = (0, Vec::new());
    while i + 2 <= words.len() {
        let w = u16::from_be_bytes([words[i], words[i + 1]]);
        if takes(w).is_some() {
            out.push(w);
        }
        i += 2 + inline_bytes(w);
    }
    out
}

/// The format of the operand a word takes, for those that take one that
/// is not inline.
pub fn takes(w: u16) -> Option<char> {
    Some(match w {
        0xFF8A | 0xFF6A | 0xFFD0 | 0xFF3E | 0x0048 | 0x004C => 's',
        0x0054 | 0x00BC => 'w',
        0x005C | 0x01D4 | 0x00C4 | 0x01D8 => 'l',
        0x0074 | 0x007C | 0x0080 | 0x00B4 => 'd',
        0x0084 | 0x008C | 0x0094 | 0x009C | 0x00A4 | 0x00AC => 'd',
        _ if w <= 0x0044 && w % 12 != 8 => 's',
        _ => return None,
    })
}

/// Whether the selector has an instruction for each word: not for
/// `round`, `**` and the transcendental functions, whose forms the unit
/// does not show (they stay calls of the interpreter).
pub fn native_words(words: &[u8]) -> bool {
    let mut i = 0;
    while i + 2 <= words.len() {
        let w = u16::from_be_bytes([words[i], words[i + 1]]);
        let known = matches!(
            w,
            op::S_LOAD_A | op::S_LOAD_V | op::S_LOAD_I | op::S_STORE_A | op::S_STORE_RET | op::S_TEST
                | op::S_FLT16_V | op::D_FLT16_V | op::S_FLT32_V | op::S_FLTU32_V | op::S_FIX32
                | op::S_NEG | op::S_ABS | op::D_LOAD_A | op::D_LOAD_I | op::D_STORE_A
                | op::D_STORE_RET | op::D_FLT32_V | op::D_FLTU32_V | op::D_FIX32 | op::DTOS
                | op::STOD | 0x00DC | 0x00E0
        ) || w % 4 == 0 && (w <= 0x0050 || (0x0084..=0x00B8).contains(&w));
        if !known {
            return false;
        }
        i += 2 + inline_bytes(w);
    }
    true
}

fn is_native(c: &Call) -> bool {
    matches!(&c.callee, Callee::Fpp { words, .. } if native_words(words))
}

fn move_double(src: Addr, dst: Addr, span: Span) -> Stmt {
    let mut words = op::D_LOAD_A.to_be_bytes().to_vec();
    words.extend(op::D_STORE_RET.to_be_bytes());
    sequence(vec![(src, false), (dst, true)], words, span)
}

fn sequence(args: Vec<(Addr, bool)>, words: Vec<u8>, span: Span) -> Stmt {
    let args = args
        .into_iter()
        .map(|(addr, writable)| Arg::Address {
            addr,
            slot: 4,
            writable,
            held: crate::HeldArg::default(),
        })
        .collect();
    Stmt {
        kind: StmtKind::Call(Call {
            callee: Callee::Fpp {
                entry: "FPP_$".to_string(),
                words,
                cell: None,
            },
            args,
            pad: 0,
            link: None,
            abi: None,
            nosave: false,
        }),
        span,
    }
}

/// Keep the double locals of `body` that can be in floating point
/// registers there, and return how many there are (FP2 up).  `locals`:
/// the frame offsets of the candidates, none reached by a nested routine
/// or volatile.
pub(super) fn hold(body: &mut Vec<Stmt>, locals: &[i32]) -> u8 {
    // The one used most in FP2 (`y` in FP2 and `t` in FP1 0x8A4C, `value`
    // and `digit` 0x85BE; FP1 for one no call is reached with is not
    // modelled: it takes the next register up).
    let mut locals: Vec<(usize, i32)> = locals.iter().map(|&o| (0, o)).collect();
    for s in body.clone().iter_mut() {
        frames_in(
            s,
            true,
            &mut |x| locals.iter_mut().filter(|l| l.1 == *x).for_each(|l| l.0 += 1),
            &mut |_| {},
        );
    }
    locals.sort_by_key(|l| std::cmp::Reverse(l.0));
    let mut n = 0;
    for (_, o) in locals {
        if n == 6 {
            break;
        }
        let mut v = Var { o, reg: FP_BASE - 2 - n as i32, computed: false };
        let mut b = body.clone();
        if v.list(&mut b).is_some() && v.computed {
            *body = b;
            n += 1;
        }
    }
    n
}

struct Var {
    /// The variable's frame offset.
    o: i32,
    /// Its register, as a pseudo offset.
    reg: i32,
    /// Whether a sequence or another variable gives it a value: one only
    /// set to constants, or to a function's result, stays in memory
    /// (`almost_one`, `scale`: 0x84AE, 0x867E).
    computed: bool,
}

impl Var {
    fn is(&self, a: &Addr) -> bool {
        matches!(a, Addr::Frame(o) if *o == self.o)
    }

    fn list(&mut self, l: &mut Vec<Stmt>) -> Option<()> {
        let mut out: Vec<Stmt> = Vec::with_capacity(l.len());
        let mut it = std::mem::take(l).into_iter().peekable();
        while let Some(mut s) = it.next() {
            // A constant: its two longwords.
            if let StmtKind::Store { addr, value: Expr::Const { value: hi, .. } } = &s.kind {
                if self.is(addr) {
                    let second = it.next()?;
                    let StmtKind::Store { addr: Addr::Frame(o), value: Expr::Const { value: lo, .. } } =
                        &second.kind
                    else {
                        return None;
                    };
                    if *o != self.o + 4 {
                        return None;
                    }
                    let mut words = op::D_LOAD_I.to_be_bytes().to_vec();
                    words.extend((*hi as u32).to_be_bytes());
                    words.extend((*lo as u32).to_be_bytes());
                    words.extend(op::D_STORE_RET.to_be_bytes());
                    out.push(sequence(vec![(Addr::Frame(self.reg), true)], words, s.span));
                    continue;
                }
            }
            if let StmtKind::Copy { dst, src, bytes: 8, .. } = &mut s.kind {
                if self.is(dst) || self.is(src) {
                    let (mut d, mut c) = (dst.clone(), src.clone());
                    if self.is(&d) {
                        self.computed |= !matches!(c, Addr::Frame(_));
                        d = Addr::Frame(self.reg);
                    }
                    if self.is(&c) {
                        c = Addr::Frame(self.reg);
                    }
                    let mut m = move_double(c, d, s.span);
                    self.own(&mut m)?;
                    out.push(m);
                    continue;
                }
            }
            let (read, written) = self.own(&mut s)?;
            let again = matches!(s.kind, StmtKind::While { .. } | StmtKind::Repeat { .. });
            let straight = matches!(
                s.kind,
                StmtKind::Store { .. }
                    | StmtKind::Call(_)
                    | StmtKind::Copy { .. }
                    | StmtKind::VaryingCopy { .. }
                    | StmtKind::StoreBits { .. }
            );
            if again && (read || written) || written && !straight {
                return None;
            }
            match &mut s.kind {
                StmtKind::If { then_, else_, .. } => {
                    self.list(then_)?;
                    self.list(else_)?;
                }
                StmtKind::Repeat { body, .. } | StmtKind::While { body, .. } => self.list(body)?,
                StmtKind::For(f) => self.list(&mut f.body)?,
                StmtKind::Case { arms, otherwise, .. } => {
                    for a in arms.iter_mut() {
                        self.list(&mut a.body)?;
                    }
                    if let Some(o) = otherwise {
                        self.list(o)?;
                    }
                }
                _ => {}
            }
            let (home, reg, span) = (Addr::Frame(self.o), Addr::Frame(self.reg), s.span);
            if read || written {
                out.push(move_double(reg.clone(), home.clone(), span));
            }
            out.push(s);
            if written {
                out.push(move_double(home, reg, span));
            }
        }
        *l = out;
        Some(())
    }

    /// The variable's uses in `s` itself, not the statements in it: the
    /// operands of the native sequences become the register; whether
    /// another call takes its address, and may write it.  `None` for any
    /// other use.
    fn own(&mut self, s: &mut Stmt) -> Option<(bool, bool)> {
        const TAKEN: i32 = FP_BASE - 100;
        let (o, reg) = (self.o, self.reg);
        let (mut read, mut written, mut computed) = (false, false, false);
        frames_in(s, false, &mut |_| {}, &mut |c: &mut Call| {
            let native = is_native(c);
            for a in &mut c.args {
                let Arg::Address { addr: Addr::Frame(x), writable, .. } = a else {
                    continue;
                };
                if *x != o {
                    continue;
                }
                if native {
                    *x = reg;
                    computed |= *writable;
                } else {
                    *x = TAKEN;
                    read = true;
                    written |= *writable;
                }
            }
        });
        let mut other = false;
        frames_in(
            s,
            false,
            &mut |x| {
                if *x == TAKEN {
                    *x = o;
                } else {
                    other |= (o..o + 8).contains(x);
                }
            },
            &mut |_| {},
        );
        self.computed |= computed;
        (!other).then_some((read, written))
    }
}
