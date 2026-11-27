//! The region below a position-independent unit's data base (`--pic`):
//! the entry stubs (ECBs) of its routines and its cells, one sequence
//! allocated downward from A5, the first item ending at A5 (Reported by
//! ../source, evidence/com/pic-survey/notes.md, 87 Pascal units of SR10.2's
//! /com PIC binaries):
//!
//! - pass A, in source-text order: the program's own ECB first (a module
//!   reserves nothing for itself); each routine's ECB (16 bytes) at its
//!   defining heading, a nested routine's after its parent's; a cell (4
//!   bytes) at the first non-call reference of another unit's variable or
//!   routine, in text order within a statement (the target of an
//!   assignment before its value: db 0x2C210);
//! - pass B, after the whole unit, in the order of the statements' first
//!   calls: one cell per called routine not of this unit.
//!
//! Not modelled yet: the unit's own variables beyond A5+32767 (their
//! cells, send_alarm A5-84), the initialisers' references.

use std::collections::HashMap;

use crate::RegionItem;
use dpc_sema::{Callee as SCallee, Expr as SExpr, ExprKind, Program, RoutineId, Stmt as SStmt, StmtKind, Storage};

/// The region of a unit: its items and each cell's offset from A5.
#[derive(Clone, Debug, Default)]
pub struct Region {
    pub items: Vec<RegionItem>,
    pub cells: HashMap<String, i32>,
    /// Bytes taken so far below A5.
    pub bytes: i32,
    /// The code section of the routine being walked.
    section: String,
    /// The unit's routines reached through a cell (called from another
    /// code section, or their address taken): their stubs take the `lea`
    /// form, the caller needing A5 in A0 (Reported by ../source,
    /// evidence/reloc-audit/batch2-lib-small.md: pmlib loader, pm, ev).
    through_cell: std::collections::HashSet<String>,
}

impl Region {
    fn push(&mut self, item: RegionItem) {
        self.bytes += item.size();
        if let RegionItem::Cell(s) = &item {
            self.cells.insert(s.clone(), -self.bytes);
        }
        self.items.push(item);
    }

    /// The key of the cell of the unit's own variable at `offset`.
    pub fn data_key(offset: i32) -> String {
        format!("\0data{offset}")
    }

    /// The offset of the cell of the unit's own variable at `offset`,
    /// allocated after every other item if it has none yet.
    pub fn data_cell(&mut self, offset: i32) -> i32 {
        let key = Self::data_key(offset);
        if let Some(&o) = self.cells.get(&key) {
            return o;
        }
        self.bytes += 4;
        self.cells.insert(key, -self.bytes);
        self.items.push(RegionItem::DataCell(offset));
        -self.bytes
    }

    /// The offset of `symbol`'s cell, allocated after every other item if
    /// it has none yet (a run-time routine the lowering calls).
    pub fn cell(&mut self, symbol: &str) -> i32 {
        if let Some(&o) = self.cells.get(symbol) {
            return o;
        }
        self.push(RegionItem::Cell(symbol.to_string()));
        -self.bytes
    }
}

/// The region of `p`, a position-independent unit.
pub fn region(p: &Program) -> Region {
    let mut r = Region::default();
    let mut calls: Vec<String> = Vec::new();
    let defined = |id: RoutineId| p.routine(id).body.is_some() && !p.routine(id).external;
    if let Some(m) = p.main {
        r.push(RegionItem::Ecb {
            symbol: p.routine(m).symbol.clone(),
            exported: true,
        });
    }
    // The unit's variables' initial values, in declaration order: a cell
    // per routine (of the unit or not) and per other unit's variable named
    // (Reported by ../source, evidence/reloc-audit/batch1-com-invol.md:
    // prf A5-20..-224 and prf_dia A5-4..-208, 52 routines each, from their
    // prfd_routines tables; login A5-56 my_open_log, A5-52 my_help).
    for v in p.vars.iter().filter(|v| v.owner.is_none()) {
        for st in v.init.iter().flatten() {
            if let dpc_sema::InitDatum::Addr(a) = &st.value {
                let sym = match a.base {
                    dpc_sema::StaticBase::Routine(id) => {
                        if defined(id) {
                            r.through_cell.insert(p.routine(id).symbol.clone());
                        }
                        Some(p.routine(id).symbol.clone())
                    }
                    dpc_sema::StaticBase::Var(id) => match &p.var(id).storage {
                        Storage::Extern { symbol } => Some(symbol.clone()),
                        _ => None,
                    },
                };
                if let Some(sym) = sym {
                    if !r.cells.contains_key(&sym) {
                        r.push(RegionItem::Cell(sym));
                    }
                }
            }
        }
    }
    fn visit(p: &Program, id: RoutineId, r: &mut Region, calls: &mut Vec<String>, defined: &dyn Fn(RoutineId) -> bool) {
        let rt = p.routine(id);
        let outer = std::mem::replace(&mut r.section, rt.code_section.clone());
        if defined(id) {
            r.push(RegionItem::Ecb {
                symbol: rt.symbol.clone(),
                exported: rt.global,
            });
        }
        for (k, c) in p.routines.iter().enumerate() {
            if c.parent == Some(id) {
                visit(p, RoutineId(k as u32), r, calls, defined);
            }
        }
        r.section = rt.code_section.clone();
        if let Some(b) = &rt.body {
            for s in &b.stmts {
                stmt(p, s, r, calls, defined);
            }
        }
        r.section = outer;
    }
    for (k, rt) in p.routines.iter().enumerate() {
        let id = RoutineId(k as u32);
        if rt.parent.is_none() && Some(id) != p.main {
            visit(p, id, &mut r, &mut calls, &defined);
        }
    }
    if let Some(m) = p.main {
        for (k, c) in p.routines.iter().enumerate() {
            if c.parent == Some(m) {
                visit(p, RoutineId(k as u32), &mut r, &mut calls, &defined);
            }
        }
        r.section = p.routine(m).code_section.clone();
        if let Some(b) = &p.routine(m).body {
            for s in &b.stmts {
                stmt(p, s, &mut r, &mut calls, &defined);
            }
        }
    }
    for c in calls {
        if !r.cells.contains_key(&c) {
            r.push(RegionItem::Cell(c));
        }
    }
    let through = std::mem::take(&mut r.through_cell);
    for item in &mut r.items {
        if let RegionItem::Ecb { symbol, exported } = item {
            if through.contains(symbol) {
                *exported = true;
            }
        }
    }
    r
}

fn stmt(p: &Program, s: &SStmt, r: &mut Region, calls: &mut Vec<String>, defined: &dyn Fn(RoutineId) -> bool) {
    let e = |x: &SExpr, r: &mut Region, calls: &mut Vec<String>| expr(p, x, r, calls, defined);
    match &s.kind {
        StmtKind::Empty | StmtKind::Goto(_) | StmtKind::Exit | StmtKind::Next | StmtKind::Return => {}
        StmtKind::Labeled { stmt: x, .. } => stmt(p, x, r, calls, defined),
        StmtKind::Assign { target, value } => {
            e(target, r, calls);
            e(value, r, calls);
        }
        StmtKind::Call(c) => call(p, c, r, calls, defined),
        StmtKind::Builtin { args, .. } => {
            for a in args {
                e(a, r, calls);
            }
        }
        StmtKind::Compound(b) => {
            for x in &b.stmts {
                stmt(p, x, r, calls, defined);
            }
        }
        StmtKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            e(cond, r, calls);
            stmt(p, then_branch, r, calls, defined);
            if let Some(x) = else_branch {
                stmt(p, x, r, calls, defined);
            }
        }
        StmtKind::Case { expr: x, arms, otherwise } => {
            e(x, r, calls);
            for a in arms {
                stmt(p, &a.stmt, r, calls, defined);
            }
            for x in otherwise.iter().flatten() {
                stmt(p, x, r, calls, defined);
            }
        }
        // In code order: the body before the test at the bottom (the
        // first calls' order, pass B; Reported by ../source:
        // send_alarm's build_list, cl_$get_arg in the body at A5-212
        // before cl_$get_flag in the test at A5-216).
        StmtKind::While { cond, body } => {
            stmt(p, body, r, calls, defined);
            e(cond, r, calls);
        }
        StmtKind::Repeat { body, cond } => {
            for x in body {
                stmt(p, x, r, calls, defined);
            }
            e(cond, r, calls);
        }
        StmtKind::For { var, from, to, body, .. } => {
            e(var, r, calls);
            e(from, r, calls);
            e(to, r, calls);
            stmt(p, body, r, calls, defined);
        }
        StmtKind::With { items, body } => {
            for (_, x) in items {
                e(x, r, calls);
            }
            stmt(p, body, r, calls, defined);
        }
    }
}

fn call(p: &Program, c: &dpc_sema::Call, r: &mut Region, calls: &mut Vec<String>, defined: &dyn Fn(RoutineId) -> bool) {
    match &c.callee {
        SCallee::Routine(id) => {
            // Another unit's routine, or one of the unit in another code
            // section (through a cell, its stub the `lea` form).
            let other_section = defined(*id) && p.routine(*id).code_section != r.section;
            if !defined(*id) || other_section {
                let s = p.routine(*id).symbol.clone();
                if other_section {
                    r.through_cell.insert(s.clone());
                }
                if !calls.contains(&s) {
                    calls.push(s);
                }
            }
        }
        SCallee::Pointer(x) => expr(p, x, r, calls, defined),
    }
    for a in &c.args {
        expr(p, &a.expr, r, calls, defined);
    }
}

fn expr(p: &Program, x: &SExpr, r: &mut Region, calls: &mut Vec<String>, defined: &dyn Fn(RoutineId) -> bool) {
    if x.value.is_some() && !matches!(x.kind, ExprKind::RoutineAddr(_)) {
        return;
    }
    match &x.kind {
        ExprKind::Var { var, .. } => match &p.var(*var).storage {
            Storage::Extern { symbol } => {
                if !r.cells.contains_key(symbol) {
                    r.push(RegionItem::Cell(symbol.clone()));
                }
            }
            // The unit's own variable beyond A5+32767.
            Storage::Static { section, offset, .. }
                if *section == p.data_section
                    && p.large_statics.iter().any(|(s, from)| s == section && offset >= from) =>
            {
                r.data_cell(*offset as i32);
            }
            _ => {}
        },
        // A routine's address, of another unit or of this one (its stub
        // then the `lea` form: new_dispose, pasio, pbu).
        ExprKind::RoutineAddr(id) => {
            let s = p.routine(*id).symbol.clone();
            if defined(*id) {
                r.through_cell.insert(s.clone());
            }
            if !r.cells.contains_key(&s) {
                r.push(RegionItem::Cell(s));
            }
        }
        ExprKind::Field { base, .. } | ExprKind::Deref(base) => expr(p, base, r, calls, defined),
        ExprKind::Index { base, index, .. } => {
            expr(p, base, r, calls, defined);
            expr(p, index, r, calls, defined);
        }
        ExprKind::Unary { operand, .. } => expr(p, operand, r, calls, defined),
        ExprKind::Binary { lhs, rhs, .. } => {
            expr(p, lhs, r, calls, defined);
            expr(p, rhs, r, calls, defined);
        }
        ExprKind::SetCons(items) => {
            for (a, b) in items {
                expr(p, a, r, calls, defined);
                if let Some(b) = b {
                    expr(p, b, r, calls, defined);
                }
            }
        }
        ExprKind::Call(c) => call(p, c, r, calls, defined),
        ExprKind::Builtin { args, .. } => {
            for a in args {
                expr(p, a, r, calls, defined);
            }
        }
        ExprKind::Transfer(y) => expr(p, y, r, calls, defined),
        _ => {}
    }
}
