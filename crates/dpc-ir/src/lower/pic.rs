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
//! A unit with several data sections has a region per section, below
//! that section's base, the routines' stubs and cells in the region of
//! their own data section; a call into another section goes through a
//! cell of the caller's region, the callee's `lea`-form stub switching A5
//! (Reported by ../source: pmlib ev, its release section's region
//! 0x32934..0x32964 with cells for main-section routines and its own
//! externs).

use std::collections::HashMap;

use crate::RegionItem;
use dpc_sema::{Callee as SCallee, Expr as SExpr, ExprKind, Program, RoutineId, Stmt as SStmt, StmtKind, Storage};

/// The region of one data section: its items and each cell's offset from
/// the section's base.
#[derive(Clone, Debug, Default)]
pub struct Region {
    pub items: Vec<RegionItem>,
    pub cells: HashMap<String, i32>,
    /// Bytes taken so far below the base.
    pub bytes: i32,
}

impl Region {
    fn push(&mut self, item: RegionItem) {
        self.bytes += item.size();
        if let RegionItem::Cell(s) = &item {
            self.cells.insert(s.clone(), -self.bytes);
        }
        self.items.push(item);
    }

    fn cell_once(&mut self, symbol: &str) {
        if !self.cells.contains_key(symbol) {
            self.push(RegionItem::Cell(symbol.to_string()));
        }
    }

    /// The key of the cell of the unit's own variable at `offset`.
    pub fn data_key(offset: i32) -> String {
        format!("\0data{offset}")
    }

    /// The key of the cell of the unit's own variable at `offset` of data
    /// section `section`, another than the region's.
    pub fn other_data_key(section: &str, offset: i32) -> String {
        format!("\0data:{section}:{offset}")
    }

    /// The cell of the unit's own variable at `offset` of another data
    /// section, allocated where first named (like an extern's).
    fn other_data_cell_once(&mut self, section: &str, offset: i32) {
        let key = Self::other_data_key(section, offset);
        if !self.cells.contains_key(&key) {
            self.bytes += 4;
            self.cells.insert(key, -self.bytes);
            self.items.push(RegionItem::OtherDataCell {
                section: section.to_string(),
                offset,
            });
        }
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

/// The regions of a unit, one per data section that has one.
#[derive(Clone, Debug, Default)]
pub struct Regions {
    pub sections: Vec<(String, Region)>,
}

impl Regions {
    pub fn get_mut(&mut self, section: &str) -> &mut Region {
        if let Some(k) = self.sections.iter().position(|(s, _)| s == section) {
            return &mut self.sections[k].1;
        }
        self.sections.push((section.to_string(), Region::default()));
        &mut self.sections.last_mut().unwrap().1
    }

    pub fn get(&self, section: &str) -> Option<&Region> {
        self.sections.iter().find(|(s, _)| s == section).map(|(_, r)| r)
    }
}

/// The walk over the unit in text order.
struct Walk<'p> {
    p: &'p Program,
    regions: Regions,
    /// Per data section, the routines called through cells in first-call
    /// order (pass B).
    calls: Vec<(String, Vec<String>)>,
    /// The labels of the routine being walked (a `goto` to another is
    /// non-local).
    labels: Vec<String>,
    /// The selector's run-time calls of the statement being walked not
    /// placed yet (`Program::pic_runtime_calls`), in emission order.
    pending: Vec<String>,
    /// The data and code sections of the routine being walked.
    data: String,
    code: String,
    /// The unit's routines reached through a cell (called from another
    /// code section, or their address taken): their stubs take the `lea`
    /// form, the caller needing A5 in A0 (Reported by ../source,
    /// evidence/reloc-audit/batch2-lib-small.md: pmlib loader, pm, ev).
    through: std::collections::HashSet<String>,
}

impl Walk<'_> {
    fn cur(&mut self) -> &mut Region {
        let d = self.data.clone();
        self.regions.get_mut(&d)
    }

    fn defined(&self, id: RoutineId) -> bool {
        self.p.routine(id).body.is_some() && !self.p.routine(id).external
    }

    fn call_of(&mut self, symbol: String) {
        let d = self.data.clone();
        let list = match self.calls.iter().position(|(s, _)| *s == d) {
            Some(k) => &mut self.calls[k].1,
            None => {
                self.calls.push((d, Vec::new()));
                &mut self.calls.last_mut().unwrap().1
            }
        };
        if !list.contains(&symbol) {
            list.push(symbol);
        }
    }
}

/// The regions of `p`, a position-independent unit.
pub fn region(p: &Program) -> Regions {
    let mut w = Walk {
        p,
        regions: Regions::default(),
        calls: Vec::new(),
        labels: Vec::new(),
        pending: Vec::new(),
        data: p.data_section.clone(),
        code: String::new(),
        through: std::collections::HashSet::new(),
    };
    if let Some(m) = p.main {
        w.data = p.routine(m).data_section.clone();
        let sym = p.routine(m).symbol.clone();
        w.cur().push(RegionItem::Ecb {
            symbol: sym,
            exported: true,
        });
    }
    // The unit's variables' initial values, in declaration order: a cell
    // per routine (of the unit or not) and per other unit's variable named
    // (Reported by ../source, evidence/reloc-audit/batch1-com-invol.md:
    // prf A5-20..-224 and prf_dia A5-4..-208, 52 routines each, from their
    // prfd_routines tables; login A5-56 my_open_log, A5-52 my_help).
    w.data = p.data_section.clone();
    for v in p.vars.iter().filter(|v| v.owner.is_none()) {
        for st in v.init.iter().flatten() {
            if let dpc_sema::InitDatum::Addr(a) = &st.value {
                let sym = match a.base {
                    dpc_sema::StaticBase::Routine(id) => {
                        if w.defined(id) {
                            w.through.insert(p.routine(id).symbol.clone());
                        }
                        Some(p.routine(id).symbol.clone())
                    }
                    dpc_sema::StaticBase::Var(id) => match &p.var(id).storage {
                        Storage::Extern { symbol } => Some(symbol.clone()),
                        _ => None,
                    },
                };
                if let Some(sym) = sym {
                    w.cur().cell_once(&sym);
                }
            }
        }
    }
    fn visit(w: &mut Walk, id: RoutineId) {
        let p = w.p;
        let rt = p.routine(id);
        let (od, oc) = (w.data.clone(), w.code.clone());
        w.data = rt.data_section.clone();
        w.code = rt.code_section.clone();
        if w.defined(id) {
            let sym = rt.symbol.clone();
            w.cur().push(RegionItem::Ecb {
                symbol: sym,
                exported: rt.global,
            });
        }
        // Nested routines in the order of their bodies (a `forward` one at
        // its defining heading: Reported by ../source, db's get, db_utils,
        // eval, dump).
        for &c in &rt.nested {
            visit(w, c);
        }
        w.data = rt.data_section.clone();
        w.code = rt.code_section.clone();
        if let Some(b) = &rt.body {
            let ol = std::mem::replace(&mut w.labels, super::routine_labels(&b.stmts).unwrap_or_default());
            for s in &b.stmts {
                stmt(w, s);
            }
            w.labels = ol;
        }
        w.data = od;
        w.code = oc;
    }
    // A routine's ECB and pass-A cells at its DEFINING heading, not a
    // `forward` or `extern` one before it (Reported by ../source, db run 1,
    // evidence/com/db/core.codegen.md: `procedure b; forward;`, then `a`
    // calling `b`, then `b`'s body naming extern `x` gives ECB a, ECB b,
    // cell x): the routines in the order of their bodies.
    for &id in &p.top_routines {
        if Some(id) != p.main {
            visit(&mut w, id);
        }
    }
    if let Some(m) = p.main {
        for &c in &p.routine(m).nested {
            visit(&mut w, c);
        }
        w.data = p.routine(m).data_section.clone();
        w.code = p.routine(m).code_section.clone();
        if let Some(b) = &p.routine(m).body {
            w.labels = super::routine_labels(&b.stmts).unwrap_or_default();
            for s in &b.stmts {
                stmt(&mut w, s);
            }
        }
    }
    for (section, list) in std::mem::take(&mut w.calls) {
        let r = w.regions.get_mut(&section);
        for c in list {
            r.cell_once(&c);
        }
    }
    let through = std::mem::take(&mut w.through);
    for (_, r) in &mut w.regions.sections {
        for item in &mut r.items {
            if let RegionItem::Ecb { symbol, exported } = item {
                if through.contains(symbol) {
                    *exported = true;
                }
            }
        }
    }
    w.regions
}

fn stmt(w: &mut Walk, s: &SStmt) {
    // The selector's run-time calls at this statement, from a first compile
    // (`Program::pic_runtime_calls`): pass-B cells at their first call,
    // each at its 32-bit `*`, `div` or `mod` after the operands (`expr`;
    // db's unwind_rfc 0x48DC6: mmu_$vtop's cell, then M$MIU$LLW's), the
    // rest at the statement's end.
    let mine: Vec<String> = w
        .p
        .pic_runtime_calls
        .iter()
        .filter(|(span, _)| *span == s.span)
        .map(|(_, n)| n.clone())
        .collect();
    let outer = std::mem::replace(&mut w.pending, mine);
    stmt_inner(w, s);
    place_pending(w);
    w.pending = outer;
}

/// The run-time calls of the statement not placed yet: after its own
/// expressions, before the statements inside it (first use in code order:
/// `if x < y then third`, fpp_$'s cell before third's).
fn place_pending(w: &mut Walk) {
    for n in std::mem::take(&mut w.pending) {
        w.call_of(n);
    }
}

/// A field, an element or a pointer's target, also under a type transfer.
fn selection(e: &SExpr) -> bool {
    match &e.kind {
        ExprKind::Field { .. } | ExprKind::Index { .. } | ExprKind::Deref(_) => true,
        ExprKind::Transfer(x) => selection(x),
        _ => false,
    }
}

fn stmt_inner(w: &mut Walk, s: &SStmt) {
    match &s.kind {
        // A non-local `goto` calls the run time's pas_$nlg2 through its
        // pass-B cell (Reported by ../source: db run 6, pbu 0x42758, disk
        // 0x25ECC; a missing cell shifted every later one).
        StmtKind::Goto(name) if !w.labels.iter().any(|l| l == name) => {
            w.call_of("PAS_$NLG2".to_string());
        }
        StmtKind::Empty | StmtKind::Goto(_) | StmtKind::Exit | StmtKind::Next | StmtKind::Return => {}
        StmtKind::Labeled { stmt: x, .. } => stmt(w, x),
        // The target's cells before the value's (Reported by ../source:
        // /lib/streams create_transcript row 78 'pad_mgr_$old_type :=
        // unstruct_$uid', case_hm_$rock2_manager row 313, /lib/gprlib
        // real_initialize 0x6E206 'is_wm := proc2_$my_pid =
        // gpr_$wm_proc_id', gap 134, bead domain-pascal-zmxo; com/db
        // mst_which_page_4 0x2B6A8 'a4_which_page := mstex div
        // mstes_per_page', A5-116 and A5-120, and `junk := f(..)`),
        // though the code loads the value's first.  A field, an element
        // or a pointer's target as the value: its cells first (pmlib
        // PM_$LIB_INIT row 344, db mst_assign_6 'uid :=
        // mste_t(my_mste).uid'; bead domain-pascal-u5vy).
        StmtKind::Assign { target, value } if !selection(value) => {
            expr(w, target);
            expr(w, value);
        }
        StmtKind::Assign { target, value } => {
            expr(w, value);
            expr(w, target);
        }
        StmtKind::Call(c) => call(w, c),
        // The run time's text I/O and heap calls (`lower/write.rs`, `new`):
        // the standard file a pass-A cell like an extern variable, at the
        // statement, the routines pass-B cells in call order (Reported by
        // ../source: db's rw.pas, pas_$output A5-20, then pas_$write -24
        // and pas_$writeln -28; eval.pas likewise).
        StmtKind::Builtin { builtin, args } => {
            use dpc_sema::Builtin as B;
            // A `text` variable named as the file: no standard file's cell.
            let output = match builtin {
                B::Write | B::Writeln if dpc_sema::write_args(args).0.is_some() => None,
                _ => Some("PAS_$OUTPUT"),
            };
            let read = dpc_sema::read_args(&w.p.types, args);
            let input = read.0.is_none().then_some("PAS_$INPUT");
            let (file, item, line) = match builtin {
                B::Write => (output, Some("PAS_$WRITE"), None),
                B::Writeln => (output, Some("PAS_$WRITE"), Some("PAS_$WRITELN")),
                B::Open => (None, Some("PAS_$OPEN"), None),
                B::Rewrite => (None, Some("PAS_$REWRITE"), None),
                B::Close => (None, Some("PAS_$CLOSE"), None),
                B::Reset => (None, Some("PAS_$RESET"), None),
                B::Put => (None, Some("PAS_$PUT"), None),
                B::Get => (None, Some("PAS_$GET"), None),
                B::Read => (input, Some("PAS_$READ"), None),
                B::Readln => (input, Some("PAS_$READ"), Some("PAS_$READLN")),
                B::New => (None, Some("PAS_$NEW"), None),
                B::Dispose => (None, Some("PAS_$DISPOSE"), None),
                _ => (None, None, None),
            };
            if let Some(f) = file {
                w.cur().cell_once(f);
            }
            for a in args {
                expr(w, a);
            }
            // `write` items come as (value, width, digits) triples, `read`
            // items one by one.
            let items = match builtin {
                B::Write | B::Writeln => dpc_sema::write_args(args).1.len() / 3,
                B::Read | B::Readln => read.1.len(),
                _ => 1,
            };
            if let Some(r) = item {
                if items > 0 {
                    w.call_of(r.to_string());
                }
            }
            if let Some(r) = line {
                w.call_of(r.to_string());
            }
        }
        StmtKind::Compound(b) => {
            for x in &b.stmts {
                stmt(w, x);
            }
        }
        StmtKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            expr(w, cond);
            place_pending(w);
            stmt(w, then_branch);
            if let Some(x) = else_branch {
                stmt(w, x);
            }
        }
        StmtKind::Case { expr: x, arms, otherwise } => {
            expr(w, x);
            place_pending(w);
            for a in arms {
                stmt(w, &a.stmt);
            }
            for x in otherwise.iter().flatten() {
                stmt(w, x);
            }
        }
        // In code order: the body before the test at the bottom (the
        // first calls' order, pass B; Reported by ../source:
        // send_alarm's build_list, cl_$get_arg in the body at A5-212
        // before cl_$get_flag in the test at A5-216).
        StmtKind::While { cond, body } => {
            stmt(w, body);
            expr(w, cond);
        }
        StmtKind::Repeat { body, cond } => {
            for x in body {
                stmt(w, x);
            }
            expr(w, cond);
        }
        StmtKind::For { var, from, to, body, .. } => {
            expr(w, var);
            expr(w, from);
            expr(w, to);
            place_pending(w);
            stmt(w, body);
        }
        StmtKind::With { items, body } => {
            for (_, x) in items {
                expr(w, x);
            }
            place_pending(w);
            stmt(w, body);
        }
    }
}

fn call(w: &mut Walk, c: &dpc_sema::Call) {
    let p = w.p;
    // A call among the arguments first, one of the run time's for a product
    // or real arithmetic too ([`helper_calls`]): it runs first (Reported by
    // ../source: /lib/streams sio tty_control row 272,
    // term_$set_discipline's cell at +0xC below sio_$k_inq_line's at
    // +0x10; awslib idm$$destroy_object 0x9360/0x9370, uet_$create_id's
    // cell at A5-292 above idm_$deactivate_focus's at -296; bead
    // domain-pascal-lall; /lib/gprlib gdm_dn570_blt 0x2EE9E,
    // `lib_$data_move(.., .., stride * size.y_size)`, m$mis$llw's at
    // A5-252 above lib_$data_move's at -256, gprlib gap 103, bead
    // domain-pascal-wcj3).
    let first: Vec<bool> = c
        .args
        .iter()
        .map(|a| expr_calls(&a.expr) || helper_calls(w, &a.expr))
        .collect();
    for (a, _) in c.args.iter().zip(&first).filter(|(_, f)| **f) {
        expr(w, &a.expr);
    }
    match &c.callee {
        SCallee::Routine(id) => {
            // Another unit's routine, or one of the unit in another code
            // section (through a cell, its stub the `lea` form).
            let other_section = w.defined(*id) && p.routine(*id).code_section != w.code;
            if !w.defined(*id) || other_section {
                let s = p.routine(*id).symbol.clone();
                if other_section {
                    w.through.insert(s.clone());
                }
                w.call_of(s);
            }
        }
        SCallee::Pointer(x) => expr(w, x),
    }
    for (a, _) in c.args.iter().zip(&first).filter(|(_, f)| !**f) {
        expr(w, &a.expr);
    }
}

fn is_real(p: &Program, x: &SExpr) -> bool {
    matches!(p.types.kind(p.types.canon(x.ty)), super::TypeKind::Real { .. })
}

/// The place in `w.pending` of the run-time call the operation `op` of
/// type `ty` makes itself, if one is left: an M$ARITH routine for a
/// 4-byte product, quotient or remainder, the floating point interpreter
/// for an operation on reals.
fn pending_helper(
    w: &Walk,
    op: &dpc_syntax::ast::BinOp,
    x: &SExpr,
    lhs: &SExpr,
    rhs: &SExpr,
) -> Option<usize> {
    use dpc_syntax::ast::BinOp;
    let real = is_real(w.p, lhs) || is_real(w.p, rhs);
    if !real && !(matches!(op, BinOp::Mul | BinOp::Div | BinOp::Mod) && w.p.types.size(x.ty) == 4) {
        return None;
    }
    w.pending.iter().position(|n| n.starts_with("FPP_$") == real)
}

/// Whether evaluating `x` makes a run-time call still to be placed
/// ([`pending_helper`]).
fn helper_calls(w: &Walk, x: &SExpr) -> bool {
    if x.value.is_some() {
        return false;
    }
    match &x.kind {
        ExprKind::Field { base, .. } | ExprKind::Deref(base) | ExprKind::Transfer(base) => {
            helper_calls(w, base)
        }
        ExprKind::Index { base, index, .. } => helper_calls(w, base) || helper_calls(w, index),
        ExprKind::Unary { operand, .. } => helper_calls(w, operand),
        ExprKind::Binary { op, lhs, rhs } => {
            pending_helper(w, op, x, lhs, rhs).is_some() || helper_calls(w, lhs) || helper_calls(w, rhs)
        }
        ExprKind::Builtin { args, .. } => args.iter().any(|a| helper_calls(w, a)),
        _ => false,
    }
}

/// Whether `x` calls a routine of the unit's cells (a function).
fn expr_calls(x: &SExpr) -> bool {
    match &x.kind {
        ExprKind::Call(_) => true,
        ExprKind::Field { base, .. } | ExprKind::Deref(base) | ExprKind::Transfer(base) => {
            expr_calls(base)
        }
        ExprKind::Index { base, index, .. } => expr_calls(base) || expr_calls(index),
        ExprKind::Unary { operand, .. } => expr_calls(operand),
        ExprKind::Binary { op, lhs, rhs } => {
            *op == dpc_syntax::ast::BinOp::Pow || expr_calls(lhs) || expr_calls(rhs)
        }
        ExprKind::Builtin { args, .. } => args.iter().any(expr_calls),
        _ => false,
    }
}

fn expr(w: &mut Walk, x: &SExpr) {
    let p = w.p;
    if x.value.is_some() && !matches!(x.kind, ExprKind::RoutineAddr(_)) {
        return;
    }
    match &x.kind {
        ExprKind::Var { var, .. } => match &p.var(*var).storage {
            Storage::Extern { symbol } => {
                let s = symbol.clone();
                w.cur().cell_once(&s);
            }
            // A variable of a named (overlay) section: one cell for the
            // section's base, pass A (Reported by ../source: db's
            // os_cmds_$data, eval A5-72, dbcmds and os_cmds A5-20).
            Storage::Static { section, .. } if super::is_overlay(p, section) => {
                let s = crate::overlay_symbol(section);
                w.cur().cell_once(&s);
            }
            // The unit's own variable of another data section than the
            // routine's: one cell for that section's block, holding its
            // base (bead domain-pascal-43px).
            Storage::Static { section, .. } if *section != w.data => {
                let s = section.clone();
                w.cur().other_data_cell_once(&s, 0);
            }
            // The unit's own variable beyond A5+32767.
            Storage::Static { section, offset, .. }
                if *section == w.data
                    && p.large_statics.iter().any(|(s, from)| s == section && offset >= from) =>
            {
                let o = *offset as i32;
                w.cur().data_cell(o);
            }
            _ => {}
        },
        // A routine's address, of another unit or of this one (its stub
        // then the `lea` form: new_dispose, pasio, pbu).
        ExprKind::RoutineAddr(id) => {
            let s = p.routine(*id).symbol.clone();
            if w.defined(*id) {
                w.through.insert(s.clone());
            }
            w.cur().cell_once(&s);
        }
        ExprKind::Field { base, .. } | ExprKind::Deref(base) => expr(w, base),
        ExprKind::Index { base, index, .. } => {
            expr(w, base);
            expr(w, index);
        }
        ExprKind::Unary { operand, .. } => expr(w, operand),
        ExprKind::Binary { op, lhs, rhs } => {
            expr(w, lhs);
            expr(w, rhs);
            // The power of two integers: the run time's routine.
            if *op == dpc_syntax::ast::BinOp::Pow && !is_real(p, lhs) && !is_real(p, rhs) {
                w.call_of("M$EIS$LLL".to_string());
            }
            // An M$ARITH call of the selector's, or the floating point
            // interpreter's, after its operands.
            if let Some(k) = pending_helper(w, op, x, lhs, rhs) {
                let n = w.pending.remove(k);
                w.call_of(n);
            }
        }
        ExprKind::SetCons(items) => {
            for (a, b) in items {
                expr(w, a);
                if let Some(b) = b {
                    expr(w, b);
                }
            }
        }
        ExprKind::Call(c) => call(w, c),
        ExprKind::Builtin { builtin, args } => {
            for a in args {
                expr(w, a);
            }
            if *builtin == dpc_sema::Builtin::Eof {
                w.call_of("PAS_$EOF".to_string());
            }
            if *builtin == dpc_sema::Builtin::Eoln {
                w.call_of("PAS_$EOLN".to_string());
            }
        }
        ExprKind::Transfer(y) => expr(w, y),
        _ => {}
    }
}
