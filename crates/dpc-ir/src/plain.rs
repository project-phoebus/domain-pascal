//! Plain `and`/`or` in a condition whose operands call functions: which
//! operands are evaluated (codegen-patterns 7.1, "A plain `or`/`and` whose
//! right operand calls a function"; bead domain-pascal-0z7jx).
//!
//! The reference leaves it open (ref "And", p. 4-18; "Or", p. 4-134: both
//! operands may be evaluated), so what Apollo's compiler does decides
//! whether a call is made.  Every backend asks here, so that a routine
//! makes the same calls on all of them.

use crate::constprop::walk_expr;
use crate::{Addr, Cond, Expr, ResultClass};

/// How a plain `and`/`or` that is a condition is evaluated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlainForm {
    /// Both operands, as values joined with `and.b`/`or.b`.
    Value,
    /// As [`PlainForm::Value`], the right operand's call made before the
    /// left one, a variable in memory, is read (/etc/netmain 0xB104
    /// `bsr; not.b D0; and.b (12,A6),D0`, Rev v2050; /etc/chuvol 0xA86E,
    /// 0x12398; /etc/salvol 0xB444, 0x1AD54; /usr/apollo/bin/emt 0xBC18
    /// `or.b (d,A5),D0; bmi`, Rev 8.7(10)).
    CallFirst,
    /// The left operand, and the right one only if that does not settle
    /// it (/sys/vtserver 0x83E0, /com/bind_sr9.7 0x9C10; the TPAD sites of
    /// codegen-patterns 7.1).
    LeftFirst,
    /// Every operand of the chain in written order, up to the one that
    /// settles it (a program's `and`, or its chain with a comparison).
    Chain,
}

/// The form of the plain `and`/`or` `c`.  `early`: a program's jumping
/// code; `has_call`: whether a condition calls, by the backend's reckoning.
pub fn plain_form(c: &Cond, early: bool, has_call: &dyn Fn(&Cond) -> bool) -> PlainForm {
    let (Cond::And(a, b) | Cond::Or(a, b)) = c else {
        unreachable!("plain_form of a plain and/or")
    };
    if early
        && has_call(c)
        && (has_comparison(c) || has_block(c) || matches!(c, Cond::And(..)) || {
            let mut ops = Vec::new();
            same_kind_ops(c, true, &mut ops);
            ops.iter().all(|o| matches!(o, Cond::Not(x) if has_call(x)))
        })
    {
        return PlainForm::Chain;
    }
    if !has_call(b) || has_call(a) {
        return PlainForm::Value;
    }
    if !(variables_only(a) && own_result(b)) {
        return PlainForm::LeftFirst;
    }
    match &**a {
        Cond::Test(Expr::Load { addr: Addr::Frame(_) | Addr::Static(_), .. }) => {
            PlainForm::CallFirst
        }
        _ => PlainForm::Value,
    }
}

/// Whether `b` reads through a pointer that `a` compares with `nil`: a
/// plain `(p <> nil) and (p^.n = 3)` evaluated whole reads through `nil`.
pub fn reads_tested_pointer(a: &Cond, b: &Cond) -> bool {
    fn tested<'a>(c: &'a Cond, out: &mut Vec<&'a Expr>) {
        match c {
            Cond::And(a, b) | Cond::Or(a, b) | Cond::AndThen(a, b) | Cond::OrElse(a, b) => {
                tested(a, out);
                tested(b, out);
            }
            Cond::Not(x) => tested(x, out),
            Cond::Compare { lhs, rhs, .. } => match (lhs, rhs) {
                (p @ Expr::Load { .. }, Expr::Const { value: 0, .. })
                | (Expr::Const { value: 0, .. }, p @ Expr::Load { .. }) => out.push(p),
                _ => {}
            },
            _ => {}
        }
    }
    let mut ps = Vec::new();
    tested(a, &mut ps);
    !ps.is_empty() && cond_reads_through(b, &ps)
}

fn cond_reads_through(c: &Cond, ps: &[&Expr]) -> bool {
    match c {
        Cond::And(a, b) | Cond::Or(a, b) | Cond::AndThen(a, b) | Cond::OrElse(a, b) => {
            cond_reads_through(a, ps) || cond_reads_through(b, ps)
        }
        Cond::Not(x) => cond_reads_through(x, ps),
        Cond::Compare { lhs, rhs, .. } => reads_through(lhs, ps) || reads_through(rhs, ps),
        Cond::Test(e) | Cond::Odd(e) => reads_through(e, ps),
        Cond::Block { lhs, rhs, .. } => addr_through(lhs, ps) || addr_through(rhs, ps),
        Cond::SetEmpty { set, .. } => addr_through(set, ps),
    }
}

fn reads_through(e: &Expr, ps: &[&Expr]) -> bool {
    let mut found = false;
    walk_expr(e, &mut |x| {
        found |= match x {
            Expr::Load { addr, .. } | Expr::Bits { addr, .. } => addr_through(addr, ps),
            Expr::BitElem { array: addr, .. } | Expr::SetMemberAt { set: addr, .. } => {
                addr_through(addr, ps)
            }
            Expr::Test(c) => cond_reads_through(c, ps),
            _ => false,
        }
    });
    found
}

fn addr_through(a: &Addr, ps: &[&Expr]) -> bool {
    match a {
        Addr::Indirect { base, .. } => ps.contains(&&**base) || reads_through(base, ps),
        Addr::Index { base, index, .. } => addr_through(base, ps) || reads_through(index, ps),
        Addr::Volatile { addr, .. } => addr_through(addr, ps),
        _ => false,
    }
}

/// Whether `c` is boolean variables only, possibly under `not` or joined
/// by plain `and`/`or`.
fn variables_only(c: &Cond) -> bool {
    match c {
        Cond::Test(Expr::Load { .. }) => true,
        Cond::Not(x) => variables_only(x),
        Cond::And(a, b) | Cond::Or(a, b) => variables_only(a) && variables_only(b),
        _ => false,
    }
}

/// Whether `c` is a boolean function's own result, or its `not`.
fn own_result(c: &Cond) -> bool {
    match c {
        Cond::Not(x) => own_result(x),
        Cond::Test(Expr::Call { reg, .. }) => *reg == ResultClass::Data,
        _ => false,
    }
}

/// The operands of a chain of plain `or`s (`is_or`) or plain `and`s,
/// flattened, in written order.
pub fn same_kind_ops<'a>(c: &'a Cond, is_or: bool, out: &mut Vec<&'a Cond>) {
    match c {
        Cond::Or(a, b) if is_or => {
            same_kind_ops(a, is_or, out);
            same_kind_ops(b, is_or, out);
        }
        Cond::And(a, b) if !is_or => {
            same_kind_ops(a, is_or, out);
            same_kind_ops(b, is_or, out);
        }
        _ => out.push(c),
    }
}

/// Whether `c` holds a comparison of blocks (wbak resolve_acl `(acl_uid =
/// uid_$nil)`, beside a call: jumping code).
pub fn has_block(c: &Cond) -> bool {
    match c {
        Cond::And(a, b) | Cond::Or(a, b) | Cond::AndThen(a, b) | Cond::OrElse(a, b) => {
            has_block(a) || has_block(b)
        }
        Cond::Not(x) => has_block(x),
        Cond::Block { .. } => true,
        _ => false,
    }
}

/// Whether `c` holds a comparison or a set test (not only booleans).
pub fn has_comparison(c: &Cond) -> bool {
    match c {
        Cond::And(a, b) | Cond::Or(a, b) | Cond::AndThen(a, b) | Cond::OrElse(a, b) => {
            has_comparison(a) || has_comparison(b)
        }
        Cond::Not(x) => has_comparison(x),
        Cond::Compare { .. }
        | Cond::Block { .. }
        | Cond::Test(Expr::SetMember { .. } | Expr::SetMemberAt { .. }) => true,
        _ => false,
    }
}
