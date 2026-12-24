//! Real arithmetic as MC68881 instructions (`-cpu mathchip`; bead
//! domain-pascal-ruojw): an interpreter call's words
//! ([`dpc_ir::Callee::Fpp`]) selected as instructions.  The model is
//! SR10.2 /lib/syslib.881's lib_$cvfp_io, the one Pascal unit that shows
//! them; the addresses below are its.  Everything is computed in extended
//! precision and rounded when stored in memory.
//!
//! - Loads, and operands in memory, constants and registers: 0x89A4 `fmuld
//!   (-172,A6),fp2`, 0x89AA `fmuld #1.0E20,fp2`, 0x89E6 `fmulw #10,fp2`,
//!   0x85C2 `fmulx fp0,fp2`; a constant of the chip's ROM loaded by
//!   `fmovecr` (0x8566 0.0, 0x8594 10.0).
//! - `abs` with its load: 0x895C `fabsd (A3),fp2`.
//! - `trunc`: 0x8A40 `fintrzx fp2,fp1; fmovel fp1,D1`.
//! - Compares: 0x894E `ftstd (A3); fbne`, 0x89DA `fcmpw #1,fp2; fbge`.
//!
//! Best effort: which register holds a statement's value (the assigned
//! variable's own where nothing after reads the old one, else FP0), and
//! two computed operands (the first in FP1 up).

use crate::insn::{FpArg, FpOp, Fpu, Insn};

/// An operand of a sequence as the selector gives it.
#[derive(Clone, Debug, PartialEq)]
pub enum Operand {
    Fp(u8),
    Mem(crate::insn::Ea),
}

/// What a sequence leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leaves {
    Nothing,
    /// The condition codes of a compare or test.
    Flags,
    /// An integer in FP0, for D0.
    Integer,
}

/// The number of a constant in the chip's ROM.
fn rom(v: f64) -> Option<u8> {
    if v == 0.0 {
        return v.is_sign_positive().then_some(0x0F);
    }
    [1.0, 10.0, 1e2, 1e4, 1e8, 1e16]
        .iter()
        .position(|&x| x == v)
        .map(|k| 0x32 + k as u8)
}

/// The shortest immediate form of a constant.
fn constant(v: f64) -> (FpArg, char) {
    let word = v.fract() == 0.0 && v.abs() <= 32767.0 && (v != 0.0 || v.is_sign_positive());
    (FpArg::Const(v.to_bits()), if word { 'w' } else { 'd' })
}

/// One word of a sequence with its operand and the operand's format.
#[derive(Clone, Debug, PartialEq)]
struct Step {
    w: u16,
    arg: Option<(FpArg, char)>,
}

/// The value of the sequence so far: in a register of its own, or not
/// loaded yet.
#[derive(Clone, Debug, PartialEq)]
enum Value {
    None,
    Own(u8),
    At(FpArg, char),
}

/// The instructions of `words` with the operands `args` in their order.
/// `free`: the registers for values kept while another is computed.
/// `None` for a sequence it cannot make.
pub fn select(words: &[u8], args: &[Operand], free: &[u8]) -> Option<(Vec<Insn>, Leaves)> {
    let mut steps: Vec<Step> = Vec::new();
    let mut next = args.iter();
    let mut i = 0;
    while i + 2 <= words.len() {
        let w = u16::from_be_bytes([words[i], words[i + 1]]);
        let n = dpc_ir::fpregs::inline_bytes(w);
        let data = &words[i + 2..i + 2 + n];
        i += 2 + n;
        let arg = match (n, dpc_ir::fpregs::takes(w)) {
            (4, _) => Some(constant(f32::from_be_bytes(data.try_into().ok()?).into())),
            (8, _) => Some(constant(f64::from_be_bytes(data.try_into().ok()?))),
            (_, Some(fmt)) => Some(match next.next()? {
                Operand::Fp(k) => (FpArg::Reg(*k), 'x'),
                Operand::Mem(ea) => (FpArg::Ea(ea.clone()), fmt),
            }),
            _ => None,
        };
        steps.push(Step { w, arg });
    }
    // The assigned variable's register, if the value is formed there.
    let target = match steps.last() {
        Some(Step { w: 0x0080, arg: Some((FpArg::Reg(k), _)) }) => Some(*k),
        _ => None,
    };
    let target = target.filter(|k| {
        let reads = |s: &Step| s.w != 0x0080 && matches!(&s.arg, Some((FpArg::Reg(r), _)) if r == k);
        // `x op y` with the variable second, as `y op x` (0x89A4 `fmuld
        // (-172,A6),fp2` for `f(..) * y * 1.0E20`).
        if steps.len() > 2 && !reads(&steps[0]) && reads(&steps[1]) && matches!(steps[0].w, 0x0074 | 0x0078) {
            if matches!(steps[1].w, 0x0084 | 0x009C) {
                let (a, b) = steps.split_at_mut(1);
                std::mem::swap(&mut a[0].arg, &mut b[0].arg);
            }
        }
        !steps.iter().skip(1).any(reads)
            && steps.iter().filter(|s| is_load(s.w)).count() == 1
    });
    let own = target.unwrap_or(0);
    let mut out = Vec::new();
    let mut at = Value::None;
    let mut temps: Vec<(FpArg, u8)> = Vec::new();
    let mut leaves = Leaves::Nothing;
    let mut put = |op: FpOp, (src, fmt): (FpArg, char), dst: FpArg| {
        out.push(Insn::Fpu(Fpu { op, fmt, src, dst }))
    };
    let resolve = |temps: &[(FpArg, u8)], a: (FpArg, char)| match temps.iter().find(|t| t.0 == a.0) {
        Some(t) => (FpArg::Reg(t.1), 'x'),
        None => a,
    };
    let reg = |k: u8| (FpArg::Reg(k), 'x');
    for s in steps {
        let arg = s.arg.map(|a| if is_store(s.w) { a } else { resolve(&temps, a) });
        // The value in a register it may change.
        macro_rules! own {
            () => {{
                let k = match &at {
                    Value::Own(k) => *k,
                    _ => own,
                };
                match std::mem::replace(&mut at, Value::Own(k)) {
                    Value::Own(_) => {}
                    Value::At(FpArg::Const(v), _) if rom(f64::from_bits(v)).is_some() => {
                        put(FpOp::Rom(rom(f64::from_bits(v))?), (FpArg::No, 'x'), FpArg::Reg(own))
                    }
                    Value::At(FpArg::Reg(k), _) if k == own => {}
                    Value::At(a, f) => put(FpOp::Move, (a, f), FpArg::Reg(own)),
                    Value::None => return None,
                }
                k
            }};
        }
        let value = |at: &Value| match at {
            Value::Own(k) => Some(reg(*k)),
            Value::At(a, f) => Some((a.clone(), *f)),
            Value::None => None,
        };
        match s.w {
            w if is_load(w) => {
                let a = arg?;
                at = Value::At(a.0, a.1);
                // An unsigned longword, its top bit turned: 2 ** 31 less.
                if matches!(w, 0x01D4 | 0x01D8) {
                    let k = own!();
                    put(FpOp::Add, (FpArg::Const(2147483648f64.to_bits()), 'd'), FpArg::Reg(k));
                }
            }
            // sstore_a, dstore_a: kept in a register.
            0xFFD0 | 0x007C => {
                // The last free one is for a reversed operation; with no
                // other left the temporary is in memory, rounded.
                if temps.len() + 1 < free.len() {
                    let k = free[temps.len()];
                    put(FpOp::Move, value(&at)?, FpArg::Reg(k));
                    temps.push((arg?.0, k));
                    // The value stays the current one.
                    if !matches!(at, Value::Own(_)) {
                        at = Value::At(FpArg::Reg(k), 'x');
                    }
                } else {
                    let (dst, fmt) = arg?;
                    let k = own!();
                    put(FpOp::Move, (FpArg::Reg(k), fmt), dst);
                }
            }
            // sstore_a_ret, dstore_a_ret
            0xFF3E | 0x0080 => {
                let (dst, fmt) = arg?;
                match dst {
                    FpArg::Reg(k) => {
                        if value(&at) != Some(reg(k)) {
                            match value(&at)? {
                                (FpArg::Const(v), _) if rom(f64::from_bits(v)).is_some() => {
                                    put(FpOp::Rom(rom(f64::from_bits(v))?), (FpArg::No, 'x'), FpArg::Reg(k))
                                }
                                a => put(FpOp::Move, a, FpArg::Reg(k)),
                            }
                        }
                    }
                    dst => {
                        let src = match value(&at)? {
                            (FpArg::Reg(k), _) => k,
                            _ => own!(),
                        };
                        put(FpOp::Move, (FpArg::Reg(src), fmt), dst);
                    }
                }
            }
            0xFF34 => {
                put(FpOp::Tst, value(&at)?, FpArg::No);
                leaves = Leaves::Flags;
            }
            // scmp, dcmp
            0x0048 | 0x004C | 0x0050 | 0x00B4 | 0x00B8 => {
                let k = match value(&at)? {
                    (FpArg::Reg(k), _) => k,
                    _ => own!(),
                };
                put(FpOp::Cmp, arg?, FpArg::Reg(k));
                leaves = Leaves::Flags;
            }
            0x0068 | 0x00D0 => {
                put(FpOp::IntRz, value(&at)?, FpArg::Reg(0));
                leaves = Leaves::Integer;
            }
            0x006C | 0x0070 | 0x00DC | 0x00E0 => {
                let op = match s.w {
                    0x006C => FpOp::Neg,
                    0x0070 => FpOp::Abs,
                    _ => FpOp::Sqrt,
                };
                put(op, value(&at)?, FpArg::Reg(own));
                at = Value::Own(own);
                // The interpreter's `sneg` keeps a zero positive (0x85D8
                // `fnegx fp2,fp2; faddw #0,fp2`).
                if s.w == 0x006C {
                    put(FpOp::Add, (FpArg::Const(0), 'w'), FpArg::Reg(own));
                }
            }
            // dtos, stod: nothing to do.
            0x00D4 | 0x00D8 => {}
            w => {
                let (op, reversed) = arithmetic(w)?;
                let a = arg?;
                if reversed && !matches!(op, FpOp::Add | FpOp::Mul) {
                    // `x - v`, `x / v`: the value kept, `x` loaded.
                    let v = match value(&at)? {
                        (FpArg::Reg(k), _) if k != own => (FpArg::Reg(k), 'x'),
                        v => {
                            let k = *free.get(temps.len())?;
                            put(FpOp::Move, v, FpArg::Reg(k));
                            reg(k)
                        }
                    };
                    at = Value::At(a.0, a.1);
                    let k = own!();
                    put(op, v, FpArg::Reg(k));
                } else {
                    let k = own!();
                    put(op, a, FpArg::Reg(k));
                }
            }
        }
    }
    Some((out, leaves))
}

fn is_load(w: u16) -> bool {
    matches!(
        w,
        0xFF8A | 0xFF6A | 0xFFAA | 0x0054 | 0x00BC | 0x005C | 0x01D4 | 0x00C4 | 0x01D8 | 0x0074 | 0x0078
    )
}

fn is_store(w: u16) -> bool {
    matches!(w, 0xFFD0 | 0x007C | 0xFF3E | 0x0080)
}

/// The operation of an arithmetic word, and whether its operands are
/// exchanged (sadd 0, ssub 0xC, srsub 0x18, smul 0x24, sdiv 0x30, srdiv
/// 0x3C, each `_v`, `_a`, `_i`; dadd 0x84, dsub 0x8C, drsub 0x94, dmul
/// 0x9C, ddiv 0xA4, drdiv 0xAC, each `_a`, `_i`).
fn arithmetic(w: u16) -> Option<(FpOp, bool)> {
    let k = if w <= 0x0044 {
        w / 12
    } else if (0x0084..=0x00B0).contains(&w) {
        (w - 0x84) / 8
    } else {
        return None;
    };
    Some(match k {
        0 => (FpOp::Add, false),
        1 => (FpOp::Sub, false),
        2 => (FpOp::Sub, true),
        3 => (FpOp::Mul, false),
        4 => (FpOp::Div, false),
        _ => (FpOp::Div, true),
    })
}
