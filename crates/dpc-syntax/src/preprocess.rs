//! `%` compiler directives (ref 4.7 "Compiler Directives", pp. 4-43..4-58).
//!
//! Token-level preprocessing.  The preprocessor pulls tokens from a stack
//! of [`Lexer`]s (one per open `%include` file), acts on
//! [`TokenKind::Directive`] tokens, and returns the flat token stream the
//! parser reads.  Every token keeps the span of the file it was lexed from,
//! so diagnostics point into the right include file.  The output never
//! contains `Directive` tokens; it ends with exactly one `Eof`.
//!
//! What each directive does here:
//!
//! | directive | effect |
//! |---|---|
//! | `%include 'p';` | tokens of file `p` are spliced in (p. 4-55; search order ref 6.4.13, p. 6-20) |
//! | `%if`/`%ifdef`/`%elseif`/`%elseifdef` *pred* `%then`, `%else`, `%endif` | conditional compilation (pp. 4-45..4-50); a `;` right after `%then`, `%else` or `%endif` is passed on as [`TokenKind::CondSemi`] (owner ruling 2026-10-21: the parser decides by context) |
//! | `%var n...`, `%enable n...` | declare / set conditional variables (p. 4-50); the predeclared ones come from [`Options::predeclared`] (p. 4-46) and cannot be enabled or set with `-config` (p. 4-48) or declared again (p. 4-49); the `-config` names ([`Options::config`]) are true once declared (ref 6.4.8, p. 6-12) |
//! | `%config` (in a predicate) | true iff `-config` was given (p. 4-50) |
//! | `%error 's'`, `%warning 's'` | a diagnostic (pp. 4-51..4-52) |
//! | `%exit` | stop reading the current file (p. 4-52) |
//! | `%debug;` | without [`Options::cond`], drop the rest of the line (pp. 4-54..4-55; ref 6.4.7, p. 6-12) |
//! | `%natural_alignment;` `%word_alignment;` `%push_alignment;` `%pop_alignment;` `%begin_inline;` `%end_inline;` `%begin_noinline;` `%end_noinline;` | passed on as [`TokenKind::Pragma`] |
//! | `%list;` `%nolist;` `%eject;` | dropped: they only affect the listing file (pp. 4-55..4-56), which we do not produce |
//! | `%slibrary 'p';` | rejected: precompiled libraries are not supported (p. 4-56) |
//!
//! Directives may be written as statements (`%name`) or as the first thing
//! in a comment (`{%name}`, p. 4-43), except the conditional ("-config")
//! directives, which "cannot be used as comments" (p. 4-45).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::diag::Diagnostic;
use crate::lexer::{DirectiveForm, Keyword, Lexer, Pragma, Token, TokenKind};
use crate::source::{FileId, SourceMap, Span};

/// Preprocessor options.
#[derive(Debug, Default, Clone)]
pub struct Options {
    /// `%include` search directories (`-idir`, here `-I`), in order.
    pub include_dirs: Vec<PathBuf>,
    /// The "current working directory" searched first for relative
    /// include names (ref 6.4.13, p. 6-20).  `None` means the process's
    /// working directory.  Relative `include_dirs` are taken relative to it.
    pub cwd: Option<PathBuf>,
    /// `-config var1 ... varN` (ref 6.4.8, p. 6-12).  `None` when the option
    /// was not given, which also makes `%config` false (p. 4-50).
    pub config: Option<Vec<String>>,
    /// `-cond`: compile `%debug` lines (ref 6.4.7, p. 6-12).  Default off
    /// (`-ncond`).
    pub cond: bool,
    /// `-comchk`: warn of unbalanced comments (ref 6.4.5, p. 6-11;
    /// [`Lexer::set_comchk`]).  Default off (`-ncomchk`).
    pub comchk: bool,
    /// The predeclared conditional variables and their values (p. 4-46),
    /// e.g. `_ISP__M68K` true.  They depend on the target, so the driver
    /// fills this from `dpc_target::Target::predeclared_cond_vars`
    /// (CLAUDE.md 4.5); this crate knows no target.  Names are
    /// case-insensitive like all conditional variables (p. 4-50).  Empty by
    /// default: then no variable is predeclared.
    pub predeclared: Vec<(String, bool)>,
    /// Those of [`Options::predeclared`] that `-config` may set to true
    /// (`dpc_target::Target::settable_cond_vars`), lower case.
    pub settable: Vec<String>,
    /// The directory that stands for the Aegis root `/` in include names
    /// (driver option `--root`).  With it, a name beginning with a single
    /// `/` (`/sys/ins/base.ins.pas`, the form Apollo's programs use) is
    /// looked up under this directory instead of the host's root, so a
    /// copy of an Apollo installation can be compiled in place.  `//node`
    /// names are never mapped.  `None`: `/` names are host paths.
    pub root: Option<PathBuf>,
}

/// Preprocessor result.  `tokens` ends with `Eof`.  Compilation should stop
/// if [`Output::has_errors`]; warnings (from `%warning`) may be present
/// either way.
#[derive(Debug)]
pub struct Output {
    pub tokens: Vec<Token>,
    pub diagnostics: Vec<Diagnostic>,
}

impl Output {
    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(Diagnostic::is_error)
    }
}

/// Run the preprocessor over `file`.  `%include`d files are loaded into
/// `sm`.
pub fn preprocess(sm: &mut SourceMap, file: FileId, opts: &Options) -> Output {
    let mut vars = HashMap::new();
    // Predeclared conditional variables (p. 4-46), from the target.
    for (n, v) in &opts.predeclared {
        vars.insert(
            n.to_ascii_lowercase(),
            Var {
                enabled: *v,
                predeclared: true,
            },
        );
    }
    // -config (ref 6.4.8, p. 6-12): the names are set to true, and become
    // so when `%var` declares them (p. 4-50: "%Enable and the -config
    // compiler option perform the same function").  A name is not
    // declared by -config ("var must be a conditional variable declared
    // with %var", p. 6-12), so `%ifdef` of a name only -config gives is
    // false and `%if` of it is an error (p. 4-50).  Names are
    // case-insensitive like every conditional variable.
    let mut config: HashSet<String> = HashSet::new();
    let mut diags = Vec::new();
    for n in opts.config.iter().flatten() {
        let folded = n.to_ascii_lowercase();
        let settable = opts.settable.contains(&folded);
        if let Some(v) = vars.get_mut(&folded).filter(|_| settable) {
            v.enabled = true;
        } else if vars.contains_key(&folded) {
            // p. 4-48: "Since _ISP__M68K and _ISP__A88K are predeclared,
            // you cannot use the %enable directive or the -config option
            // with them."
            diags.push(Diagnostic::error_nopos(format!(
                "predeclared conditional variable `{n}` cannot be set with -config"
            )));
        } else if !config.insert(folded) {
            // p. 4-50: "The compiler preprocessor issues an error message
            // if you attempt to set (with %enable or -config) the same
            // variable to true more than once."
            diags.push(Diagnostic::error_nopos(format!(
                "conditional variable `{n}` is set to true more than once by -config"
            )));
        }
    }
    let key = std::fs::canonicalize(&sm.file(file).path).ok();
    let mut lexer = Lexer::new(sm, file);
    lexer.set_comchk(opts.comchk);
    let mut pp = Pp {
        sm,
        opts,
        files: vec![FileState { lexer, key }],
        frames: Vec::new(),
        vars,
        config,
        out: Vec::new(),
        diags,
        debug_skip: None,
    };
    pp.run();
    // A -config name that no compiled `%var` declared: p. 6-12 says it
    // "must be a conditional variable declared with %var"; the owner
    // ruled (2026-10-20, docs/reference-clarifications.md) that it
    // compiles, with a warning naming it.
    let mut warned = HashSet::new();
    for n in opts.config.iter().flatten() {
        let folded = n.to_ascii_lowercase();
        if !pp.vars.contains_key(&folded) && warned.insert(folded) {
            pp.diags.push(Diagnostic {
                severity: crate::diag::Severity::Warning,
                span: None,
                message: format!("-config variable `{n}` is not declared with %var"),
            });
        }
    }
    Output {
        tokens: pp.out,
        diagnostics: pp.diags,
    }
}

struct FileState {
    lexer: Lexer,
    /// Canonical path, for include-cycle detection.
    key: Option<PathBuf>,
}

/// One open `%if` ... `%endif`.
struct Frame {
    /// Index in the include stack of the file that opened it.
    depth: usize,
    span: Span,
    parent_active: bool,
    /// Some branch has been selected (so later `%elseif`/`%else` are off).
    taken: bool,
    active: bool,
    seen_else: bool,
}

struct Var {
    enabled: bool,
    predeclared: bool,
}

/// The conditional ("-config") directives (p. 4-45).
const CONDITIONAL: [&str; 13] = [
    "if",
    "then",
    "elseif",
    "else",
    "endif",
    "ifdef",
    "elseifdef",
    "var",
    "enable",
    "config",
    "error",
    "warning",
    "exit",
];

struct Pp<'a> {
    sm: &'a mut SourceMap,
    opts: &'a Options,
    files: Vec<FileState>,
    frames: Vec<Frame>,
    vars: HashMap<String, Var>,
    config: HashSet<String>,
    out: Vec<Token>,
    diags: Vec<Diagnostic>,
    /// `%debug` without `-cond`: drop the tokens on this line of this file.
    debug_skip: Option<(FileId, u32)>,
}

type PredResult = Result<bool, (Span, String)>;

impl Pp<'_> {
    fn active(&self) -> bool {
        self.frames.last().is_none_or(|f| f.active)
    }

    fn error(&mut self, span: Span, msg: impl Into<String>) {
        self.diags.push(Diagnostic::error(span, msg));
    }

    fn run(&mut self) {
        while let Some(mut fs) = self.files.pop() {
            let tok = fs.lexer.next_token();
            let ld = fs.lexer.take_diagnostics();
            let mut debug_skipped = false;
            if let Some((f, line)) = self.debug_skip {
                if tok.kind != TokenKind::Eof
                    && tok.span.file == f
                    && self.sm.line_of(tok.span) == line
                {
                    debug_skipped = true;
                } else {
                    self.debug_skip = None;
                }
            }
            // Without -cond, %debug lines are treated "as comments" (ref
            // 6.4.7, p. 6-12), so their lexer errors are not reported.
            if self.active() && !debug_skipped {
                self.diags.extend(ld);
            }
            if debug_skipped {
                self.files.push(fs);
                continue;
            }
            match tok.kind {
                TokenKind::Eof => self.end_of_file(tok),
                TokenKind::Directive { .. } => self.directive(fs, tok),
                _ => {
                    if self.active() {
                        self.out.push(tok);
                    }
                    self.files.push(fs);
                }
            }
        }
    }

    /// The file at depth `self.files.len()` has ended (it is already
    /// popped).
    fn end_of_file(&mut self, eof: Token) {
        let depth = self.files.len();
        while self.frames.last().is_some_and(|f| f.depth >= depth) {
            let f = self.frames.pop().unwrap();
            self.error(f.span, "unterminated conditional: missing %endif");
        }
        if self.files.is_empty() {
            self.out.push(eof);
        }
    }

    /// The innermost `%if` frame, if it was opened in the current file.
    fn frame_here(&mut self, depth: usize, span: Span, name: &str) -> Option<usize> {
        match self.frames.last() {
            Some(f) if f.depth == depth => Some(self.frames.len() - 1),
            _ => {
                self.error(span, format!("%{name} without a matching %if in this file"));
                None
            }
        }
    }

    /// Handle one directive.  `fs` (the file it came from, popped off the
    /// stack) must be pushed back unless the directive ends the file.
    fn directive(&mut self, mut fs: FileState, tok: Token) {
        let TokenKind::Directive { name, form } = tok.kind.clone() else {
            unreachable!()
        };
        let depth = self.files.len();
        let active = self.active();
        let span = tok.span;
        let mut sub = match form {
            DirectiveForm::Comment { body } => {
                Some(Lexer::new_range(self.sm, body.file, body.lo, body.hi))
            }
            DirectiveForm::Statement => None,
        };
        let in_comment = sub.is_some();
        let conditional = CONDITIONAL.contains(&name.as_str());
        if in_comment && conditional {
            // p. 4-45: "Unlike the other compiler directives, conditional
            // directives cannot be used as comments."
            // TODO(ref-question): is such a comment an error or silently a
            // plain comment?  We reject it.
            if active {
                self.error(
                    span,
                    format!("conditional directive %{name} cannot be written inside a comment"),
                );
            }
            self.files.push(fs);
            return;
        }
        let lx: &mut Lexer = match sub.as_mut() {
            Some(s) => s,
            None => &mut fs.lexer,
        };
        let mut include: Option<(PathBuf, Span)> = None;
        let mut exit = false;
        match name.as_str() {
            // ---- conditional compilation, pp. 4-47..4-50 ----
            "if" | "ifdef" => {
                let v = self.predicate(lx, name == "ifdef", active, span);
                self.frames.push(Frame {
                    depth,
                    span,
                    parent_active: active,
                    taken: active && v,
                    active: active && v,
                    seen_else: false,
                });
                self.cond_semi(lx);
            }
            "elseif" | "elseifdef" => {
                let fi = self.frame_here(depth, span, &name);
                if let Some(i) = fi {
                    if self.frames[i].seen_else {
                        self.error(span, format!("%{name} after %else"));
                    }
                }
                let eval =
                    fi.is_some_and(|i| self.frames[i].parent_active && !self.frames[i].taken);
                let v = self.predicate(lx, name == "elseifdef", eval, span);
                if let Some(i) = fi {
                    let f = &mut self.frames[i];
                    f.active = eval && v;
                    f.taken |= f.active;
                }
                self.cond_semi(lx);
            }
            "else" => {
                if let Some(i) = self.frame_here(depth, span, "else") {
                    if self.frames[i].seen_else {
                        self.error(span, "second %else for the same %if");
                    }
                    let f = &mut self.frames[i];
                    f.active = f.parent_active && !f.taken;
                    f.taken = true;
                    f.seen_else = true;
                }
                self.cond_semi(lx);
            }
            "endif" => {
                if self.frame_here(depth, span, "endif").is_some() {
                    self.frames.pop();
                }
                // The reference writes `%ENDIF;` and `%ENDIF ;` (pp. 4-47,
                // 4-48); the parser decides what the `;` is.
                self.cond_semi(lx);
            }
            // Everything else has no effect in a skipped region (p. 4-52
            // for %exit, p. 4-55 for %include).
            _ if !active => {}
            "var" => {
                for (n, nspan) in self.names(lx, span, &name) {
                    let enabled = self.config.contains(&n);
                    match self.vars.entry(n) {
                        // p. 4-50.
                        std::collections::hash_map::Entry::Occupied(e) => {
                            let m =
                                format!("conditional variable `{}` is already declared", e.key());
                            self.error(nspan, m);
                        }
                        std::collections::hash_map::Entry::Vacant(e) => {
                            e.insert(Var {
                                enabled,
                                predeclared: false,
                            });
                        }
                    }
                }
                self.semi(lx, false, in_comment, &name, span);
            }
            "enable" => {
                for (n, nspan) in self.names(lx, span, &name) {
                    let msg = match self.vars.get_mut(&n) {
                        None => Some(format!(
                            "conditional variable `{n}` must be declared with %var before %enable"
                        )),
                        // p. 4-48: predeclared variables cannot be enabled.
                        Some(v) if v.predeclared => Some(format!(
                            "predeclared conditional variable `{n}` cannot be enabled"
                        )),
                        // p. 4-50: setting a variable true twice is an error.
                        Some(v) if v.enabled => {
                            Some(format!("conditional variable `{n}` is already set to true"))
                        }
                        Some(v) => {
                            v.enabled = true;
                            None
                        }
                    };
                    if let Some(m) = msg {
                        self.error(nspan, m);
                    }
                }
                self.semi(lx, false, in_comment, &name, span);
            }
            "error" | "warning" => {
                // pp. 4-51..4-52: `%error 'string'`.  The %config example
                // (p. 4-51) writes `%warning('...');`; the owner ruled
                // both forms valid, for %error too (2026-10-20,
                // docs/reference-clarifications.md).
                let paren = lx.peek().kind == TokenKind::LParen;
                if paren {
                    lx.next_token();
                }
                let s = self.expect_str(lx, &name, span);
                if paren && s.is_some() {
                    if lx.peek().kind == TokenKind::RParen {
                        lx.next_token();
                    } else {
                        self.error(span, format!("missing `)` after %{name}('string'"));
                    }
                }
                if let Some(s) = s {
                    self.diags.push(if name == "error" {
                        Diagnostic::error(span, s)
                    } else {
                        Diagnostic::warning(span, s)
                    });
                }
                self.semi(lx, false, in_comment, &name, span);
            }
            "exit" => {
                // p. 4-52: stop reading this file.
                self.semi(lx, false, in_comment, &name, span);
                exit = true;
            }
            "then" => self.error(span, "%then without %if or %elseif"),
            "config" => self.error(span, "%config can only be used in a predicate"),
            "include" | "insert" => {
                if name == "insert" {
                    // Message 321, p. 9-42: "Unrecognized option
                    // (%token1); assuming %token2. ... if the compiler
                    // finds %insert which is not legal in Domain Pascal,
                    // the compiler substitutes %include and warns you."
                    // Only this documented substitution is made.
                    self.diags.push(Diagnostic::warning(
                        span,
                        "unrecognized option (%insert); assuming %include",
                    ));
                }
                if let Some(p) = self.expect_str(lx, &name, span) {
                    let sspan = span;
                    match self.resolve(&p) {
                        Ok(path) => include = Some((path, sspan)),
                        Err(m) => self.error(span, m),
                    }
                }
                self.semi(lx, true, in_comment, &name, span);
            }
            "slibrary" => {
                self.expect_str(lx, &name, span);
                self.semi(lx, true, in_comment, &name, span);
                self.error(span, "%slibrary (precompiled libraries) is not supported");
            }
            "debug" => {
                self.semi(lx, true, in_comment, &name, span);
                if !self.opts.cond {
                    // pp. 4-54..4-55: "applies to one physical line";
                    // text to the right of it is conditionally compiled.
                    self.debug_skip = Some((span.file, self.sm.line_of(span)));
                }
            }
            "list" | "nolist" | "eject" => {
                // Listing-file only (pp. 4-55..4-56).  TODO: no listing.
                self.semi(lx, true, in_comment, &name, span);
            }
            _ => match pragma(&name) {
                Some(p) => {
                    // push/pop are not in the "must place a semicolon"
                    // list on p. 4-43, so their `;` is optional.
                    let required = !matches!(p, Pragma::PushAlignment | Pragma::PopAlignment);
                    self.semi(lx, required, in_comment, &name, span);
                    self.out.push(Token {
                        kind: TokenKind::Pragma(p),
                        span,
                    });
                }
                None => self.error(span, format!("unknown compiler directive %{name}")),
            },
        }
        if active {
            if let Some(s) = sub.as_mut() {
                let t = s.next_token();
                if t.kind != TokenKind::Eof {
                    self.error(t.span, format!("unexpected text after %{name} in comment"));
                }
            }
            let ld = lx_diags(&mut fs, sub.as_mut());
            self.diags.extend(ld);
        } else {
            lx_diags(&mut fs, sub.as_mut());
        }
        if exit {
            self.frames.retain(|f| f.depth < depth);
            if self.files.is_empty() {
                self.out.push(Token {
                    kind: TokenKind::Eof,
                    span: Span::new(span.file, span.hi, span.hi),
                });
            }
            return;
        }
        self.files.push(fs);
        if let Some((path, ispan)) = include {
            self.open_include(&path, ispan);
        }
    }

    fn open_include(&mut self, path: &Path, span: Span) {
        let key = std::fs::canonicalize(path).ok();
        if key.is_some() && self.files.iter().any(|f| f.key == key) {
            self.error(
                span,
                format!("include cycle: {} is already being read", path.display()),
            );
            return;
        }
        match self.sm.load(path) {
            Ok(id) => {
                self.sm.set_included_from(id, span);
                let mut lexer = Lexer::new(self.sm, id);
                lexer.set_comchk(self.opts.comchk);
                self.files.push(FileState { lexer, key });
            }
            Err(e) => self.error(span, format!("cannot read {}: {e}", path.display())),
        }
    }

    /// Include search, ref 6.4.13, p. 6-20: names beginning with `/`,
    /// `//`, `~` or `.` are absolute; others are tried in the working
    /// directory, then in each `-idir` directory, in order.  The reference
    /// does not search the including file's directory.  A name the host
    /// considers absolute ([`Path::is_absolute`], e.g. a Windows drive or
    /// UNC path) is not searched either; `/`-leading names stay absolute on
    /// every host (on Windows `/x` is not `is_absolute`, but `join` keeps
    /// only the base's drive prefix).
    fn resolve(&self, name: &str) -> Result<PathBuf, String> {
        let base = self.opts.cwd.as_deref().unwrap_or(Path::new(""));
        if name.starts_with('~') {
            // `~` is the Aegis naming directory; nothing maps it here.
            return Err(format!(
                "include file `{name}`: `~` pathnames are not supported"
            ));
        }
        // TODO: `//node/...` network paths are taken as host paths
        // unchanged; `/...` too unless `Options::root` maps it.
        if let (Some(root), Some(rest)) = (&self.opts.root, name.strip_prefix('/')) {
            if !rest.starts_with('/') {
                // Only plain components are joined: on Windows a `rest`
                // with a root (`\x`) or a drive prefix (`C:x`) would make
                // `join` leave the root directory.
                use std::path::Component;
                if !Path::new(rest).components().all(|c| {
                    matches!(
                        c,
                        Component::Normal(_) | Component::CurDir | Component::ParentDir
                    )
                }) {
                    return Err(format!(
                        "include file `{name}` cannot be looked up under --root"
                    ));
                }
                let p = base.join(root).join(rest);
                return if p.is_file() {
                    Ok(p)
                } else {
                    Err(format!("include file `{name}` not found"))
                };
            }
        }
        let candidates: Vec<PathBuf> =
            if name.starts_with('/') || name.starts_with('.') || Path::new(name).is_absolute() {
                vec![base.join(name)]
            } else {
                std::iter::once(base.join(name))
                    .chain(
                        self.opts
                            .include_dirs
                            .iter()
                            .map(|d| base.join(d).join(name)),
                    )
                    .collect()
            };
        candidates
            .into_iter()
            .find(|p| p.is_file())
            .ok_or_else(|| format!("include file `{name}` not found"))
    }

    /// A `;` right after `%then`, `%else` or `%endif` (pp. 4-47..4-49):
    /// passed on as [`TokenKind::CondSemi`] when the code after the
    /// directive is compiled, for the parser to decide.  Owner ruling
    /// 2026-10-21 (docs/reference-clarifications.md): where a `;` is
    /// accepted it is that `;` (the statement separator in `x := 1 %if b
    /// %then else x := 2 %endif ; x := 4`); where a stray `;` would be an
    /// error it belongs to the directive.  The preprocessor cannot tell
    /// the two apart, so it keeps the `;`.
    fn cond_semi(&mut self, lx: &mut Lexer) {
        if lx.peek().kind == TokenKind::Semi {
            let t = lx.next_token();
            if self.active() {
                self.out.push(Token {
                    kind: TokenKind::CondSemi,
                    span: t.span,
                });
            }
        }
    }

    /// Consume a `;` after a directive.  `required` lists the directives the
    /// reference says need one when written as statements (p. 4-43); inside
    /// a comment it is never needed.
    fn semi(&mut self, lx: &mut Lexer, required: bool, in_comment: bool, name: &str, span: Span) {
        if lx.peek().kind == TokenKind::Semi {
            lx.next_token();
        } else if required && !in_comment {
            self.error(span, format!("expected `;` after %{name}"));
        }
    }

    fn expect_str(&mut self, lx: &mut Lexer, name: &str, span: Span) -> Option<String> {
        // Peek, not next+seek: a token lexed and then pushed back would
        // report its lexer diagnostics twice.
        if let TokenKind::Str(s) = lx.peek().kind {
            lx.next_token();
            return Some(s);
        }
        self.error(span, format!("%{name} needs a quoted string"));
        None
    }

    /// The names after `%var` / `%enable` (p. 4-50).
    /// TODO(ref-question): the reference never says how the list ends; we
    /// take the names on the directive's own line.
    fn names(&mut self, lx: &mut Lexer, span: Span, name: &str) -> Vec<(String, Span)> {
        let line = self.sm.line_of(span);
        let mut out = Vec::new();
        lx.set_cond_names(true);
        // Names are separated by blanks, commas or both: Figure 6-2
        // (p. 6-13) writes `%VAR first, second, third`, 4.7 (p. 4-50)
        // `%VAR code.old code.new`; the owner ruled both valid
        // (2026-10-20, docs/reference-clarifications.md).  A comma must
        // stand between two names.
        let mut after_comma: Option<Span> = None;
        loop {
            let t = lx.peek();
            let here = self.sm.line_of(t.span) == line;
            match t.kind {
                TokenKind::Ident(n) if here => {
                    lx.next_token();
                    out.push((n, t.span));
                    after_comma = None;
                }
                TokenKind::Comma if here && !out.is_empty() && after_comma.is_none() => {
                    lx.next_token();
                    after_comma = Some(t.span);
                }
                _ => break,
            }
        }
        lx.set_cond_names(false);
        if let Some(c) = after_comma {
            self.error(c, format!("%{name}: a variable name must follow `,`"));
        }
        if out.is_empty() {
            self.error(span, format!("%{name} needs at least one variable name"));
        }
        out
    }

    /// Read `predicate %then` and evaluate it when `eval` (p. 4-46).  In a
    /// skipped region it is only scanned for `%then`.
    fn predicate(&mut self, lx: &mut Lexer, ifdef: bool, eval: bool, span: Span) -> bool {
        lx.set_cond_names(true);
        let mut toks = Vec::new();
        let mut found_then = false;
        loop {
            let t = lx.next_token();
            match &t.kind {
                TokenKind::Directive {
                    name,
                    form: DirectiveForm::Statement,
                } if name == "then" => {
                    found_then = true;
                    break;
                }
                TokenKind::Directive { name, .. } if name == "config" => toks.push(t),
                TokenKind::Directive { .. } | TokenKind::Eof => {
                    lx.seek(t.span.lo);
                    break;
                }
                _ => toks.push(t),
            }
        }
        lx.set_cond_names(false);
        if !found_then {
            if eval {
                self.error(span, "missing %then after predicate");
            }
            return false;
        }
        if !eval {
            return false;
        }
        let mut p = Pred {
            toks: &toks,
            i: 0,
            vars: &self.vars,
            config: self.opts.config.is_some(),
            ifdef,
            end: span,
        };
        let r = p.or().and_then(|v| match toks.get(p.i) {
            None => Ok(v),
            Some(t) => Err((t.span, "unexpected token in predicate".to_string())),
        });
        match r {
            Ok(v) => v,
            Err((sp, m)) => {
                self.error(sp, m);
                false
            }
        }
    }
}

fn lx_diags(fs: &mut FileState, sub: Option<&mut Lexer>) -> Vec<Diagnostic> {
    let mut d = fs.lexer.take_diagnostics();
    if let Some(s) = sub {
        d.extend(s.take_diagnostics());
    }
    d
}

fn pragma(name: &str) -> Option<Pragma> {
    Some(match name {
        "natural_alignment" => Pragma::NaturalAlignment,
        "word_alignment" => Pragma::WordAlignment,
        "push_alignment" => Pragma::PushAlignment,
        "pop_alignment" => Pragma::PopAlignment,
        "begin_inline" => Pragma::BeginInline,
        "end_inline" => Pragma::EndInline,
        "begin_noinline" => Pragma::BeginNoinline,
        "end_noinline" => Pragma::EndNoinline,
        _ => return None,
    })
}

/// Predicate evaluator (p. 4-46): names, `not`, `and`, `or`, parentheses
/// and `%config`.
/// Precedence is Pascal's (Table 4-3, p. 4-4): `not` > `and` > `or`; the
/// reference gives none for predicates, and the owner ruled for standard
/// Pascal precedence (docs/reference-clarifications.md, question 3).
struct Pred<'t> {
    toks: &'t [Token],
    i: usize,
    vars: &'t HashMap<String, Var>,
    config: bool,
    ifdef: bool,
    end: Span,
}

impl Pred<'_> {
    fn eat_kw(&mut self, k: Keyword) -> bool {
        if self
            .toks
            .get(self.i)
            .is_some_and(|t| t.kind == TokenKind::Keyword(k))
        {
            self.i += 1;
            true
        } else {
            false
        }
    }

    fn or(&mut self) -> PredResult {
        let mut v = self.and()?;
        while self.eat_kw(Keyword::Or) {
            let r = self.and()?;
            v = v || r;
        }
        Ok(v)
    }

    fn and(&mut self) -> PredResult {
        let mut v = self.not()?;
        while self.eat_kw(Keyword::And) {
            let r = self.not()?;
            v = v && r;
        }
        Ok(v)
    }

    fn not(&mut self) -> PredResult {
        if self.eat_kw(Keyword::Not) {
            return Ok(!self.not()?);
        }
        self.primary()
    }

    fn primary(&mut self) -> PredResult {
        let Some(t) = self.toks.get(self.i) else {
            return Err((self.end, "incomplete predicate".to_string()));
        };
        self.i += 1;
        match &t.kind {
            TokenKind::LParen => {
                let v = self.or()?;
                match self.toks.get(self.i) {
                    Some(t) if t.kind == TokenKind::RParen => {
                        self.i += 1;
                        Ok(v)
                    }
                    _ => Err((t.span, "missing `)` in predicate".to_string())),
                }
            }
            TokenKind::Directive { name, .. } if name == "config" => Ok(self.config),
            TokenKind::Ident(n) => match self.vars.get(n) {
                // %ifdef: true if declared; %if: true if enabled (p. 4-49).
                Some(v) => Ok(self.ifdef || v.enabled),
                None if self.ifdef => Ok(false),
                // p. 4-50: "You cannot use a name in a predicate unless you
                // first declare it with the %var directive."
                None => Err((
                    t.span,
                    format!("conditional variable `{n}` is not declared with %var"),
                )),
            },
            _ => Err((t.span, "unexpected token in predicate".to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use TokenKind as K;

    /// Scratch dir under the cargo target dir (never outside the repo).
    fn scratch(name: &str) -> PathBuf {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-scratch/preprocess")
            .join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    struct Run {
        sm: SourceMap,
        out: Output,
    }

    impl Run {
        fn kinds(&self) -> Vec<K> {
            let mut k: Vec<K> = self.out.tokens.iter().map(|t| t.kind.clone()).collect();
            assert_eq!(k.pop(), Some(K::Eof));
            k
        }
        fn diags(&self) -> Vec<String> {
            self.out
                .diagnostics
                .iter()
                .map(|d| d.render(&self.sm, "dpc"))
                .collect()
        }
        /// Identifier names in the output.
        fn idents(&self) -> Vec<String> {
            self.kinds()
                .into_iter()
                .filter_map(|k| match k {
                    K::Ident(s) => Some(s),
                    _ => None,
                })
                .collect()
        }
    }

    fn run_opts(src: &str, opts: &Options) -> Run {
        let mut sm = SourceMap::new();
        let f = sm.add("t.pas", src.to_string());
        let out = preprocess(&mut sm, f, opts);
        Run { sm, out }
    }

    /// The predeclared conditional variables the tests run with: the m68k
    /// list (dpc-m68k `Target::predeclared_cond_vars`), written out here
    /// because this crate does not depend on the targets.
    const PREDECLARED: [(&str, bool); 9] = [
        ("_ISP__M68K", true),
        ("_ISP__A88K", false),
        ("_BFMT__COFF", true),
        ("isp_$m68k", true),
        ("isp_$a88k", false),
        ("obj_$coff", true),
        ("obj_$bin", false),
        ("_PTR__32", true),
        ("_PTR__64", false),
    ];

    fn opts() -> Options {
        Options {
            predeclared: PREDECLARED
                .iter()
                .map(|&(n, v)| (n.to_string(), v))
                .collect(),
            ..Default::default()
        }
    }

    fn run(src: &str) -> Run {
        run_opts(src, &opts())
    }

    /// Identifiers of a run that must be clean.
    fn clean(src: &str) -> Vec<String> {
        let r = run(src);
        assert!(r.out.diagnostics.is_empty(), "{:?}", r.diags());
        r.idents()
    }

    fn errs(src: &str) -> Vec<String> {
        run(src).diags()
    }

    #[test]
    fn passes_tokens_through() {
        let r = run("module m; x := 1;");
        assert!(r.out.diagnostics.is_empty());
        assert_eq!(r.kinds().len(), 7);
        assert_eq!(r.out.tokens.last().unwrap().kind, K::Eof);
    }

    #[test]
    fn if_else_endif() {
        let src = "%var color mono\n%if color %then a %elseif mono %then b %else c %endif; d";
        assert_eq!(clean(src), ["c", "d"]);
        let opts = Options {
            config: Some(vec!["MONO".into()]),
            ..opts()
        };
        let r = run_opts(src, &opts);
        assert!(r.out.diagnostics.is_empty(), "{:?}", r.diags());
        assert_eq!(r.idents(), ["b", "d"]);
        let src2 = "%var color mono\n%enable color\n%if color %then a %elseif mono %then b %else c %endif d";
        assert_eq!(clean(src2), ["a", "d"]);
    }

    /// Owner ruling 2026-10-21: the `;` after %then/%else/%endif is kept,
    /// as `CondSemi`, for the parser to decide; only in a compiled region.
    #[test]
    fn semi_after_conditional_is_kept() {
        let r = run("%var b\n%if b %then; a %else; c %endif; d");
        assert!(r.out.diagnostics.is_empty(), "{:?}", r.diags());
        let k = r.kinds();
        assert_eq!(
            k,
            [
                K::CondSemi,
                K::Ident("c".into()),
                K::CondSemi,
                K::Ident("d".into())
            ]
        );
        // `%var`'s `;` still belongs to the directive.
        assert_eq!(run("%var b;\nx").kinds(), [K::Ident("x".into())]);
    }

    #[test]
    fn first_true_branch_wins() {
        // p. 4-48: if both are true the first branch is compiled.
        let src =
            "%var color mono\n%enable color mono\n%if color %then a %elseif mono %then b %endif";
        assert_eq!(clean(src), ["a"]);
    }

    #[test]
    fn nested_conditionals() {
        let src = "%var a b\n%enable a\n\
                   %if a %then x %if b %then y %else z %endif w %else \
                   %if a %then q %endif %endif e";
        assert_eq!(clean(src), ["x", "z", "w", "e"]);
        // Inner directives in a skipped region are only tracked.
        let src = "%var a\n%if a %then %if undeclared %then x %else y %endif %error 'no' %endif e";
        assert_eq!(clean(src), ["e"]);
    }

    #[test]
    fn predicates() {
        let pre = "%var a b\n%enable a\n";
        for (p, want) in [
            ("a", true),
            ("b", false),
            ("not(a)", false),
            ("not b", true),
            ("a and b", false),
            ("a or b", true),
            ("(a and not b)", true),
            ("b or a and b", false),
            ("not a or a", true),
            ("_isp__m68k", true),
            ("_ISP__A88K", false),
            ("_BFMT__COFF", true),
            ("%config", false),
        ] {
            let got = clean(&format!("{pre}%if {p} %then t %else f %endif"));
            assert_eq!(got, [if want { "t" } else { "f" }], "predicate {p}");
        }
        // Predicate and %then may be on different lines (p. 4-57).
        assert_eq!(clean("%if _ISP__A88K\n%then x\n%endif y"), ["y"]);
        let opts = Options {
            config: Some(vec![]),
            ..opts()
        };
        let r = run_opts("%if %config %then x %endif", &opts);
        assert_eq!(r.idents(), ["x"]);
    }

    #[test]
    fn dotted_names() {
        // p. 4-50: %VAR code.sr9 code.sr8 code.sr7; %ENABLE code.sr9 code.sr7
        let src = "%VAR code.sr9 code.sr8 code.sr7\n%ENABLE code.sr9 code.sr7\n\
                   %IF code.sr8 %THEN a %ELSEIF code.sr7 %THEN b %ENDIF;";
        assert_eq!(clean(src), ["b"]);
    }

    #[test]
    fn ifdef_and_elseifdef() {
        // pp. 4-49..4-50.
        let src = "%ifdef not(color) %then\n%var color\n%endif;\n\
                   %ifdef not(color) %then\n%var color\n%endif;\n\
                   %ifdef color %then a %endif\n\
                   %ifdef mono %then b %elseifdef not(mono) %then c %endif";
        assert_eq!(clean(src), ["a", "c"]);
        assert_eq!(clean("%ifdef _ISP__M68K %then a %endif"), ["a"]);
    }

    #[test]
    fn conditional_errors() {
        assert!(errs("%if x %then %endif")[0].contains("`x` is not declared with %var"));
        assert!(errs("%var x\n%var x")[0].contains("already declared"));
        assert!(errs("%var _isp__m68k")[0].contains("already declared"));
        assert!(errs("%var x\n%enable x\n%enable x")[0].contains("already set to true"));
        let opts = Options {
            config: Some(vec!["x".into()]),
            ..opts()
        };
        assert!(run_opts("%var x\n%enable x", &opts).diags()[0].contains("already set"));
        assert!(errs("%enable y")[0].contains("must be declared with %var"));
        assert!(errs("%enable _ISP__M68K")[0].contains("cannot be enabled"));
        assert!(errs("%endif")[0].contains("%endif without a matching %if"));
        assert!(errs("%else")[0].contains("without a matching %if"));
        assert!(errs("%elseif a %then")[0].contains("without a matching %if"));
        assert!(errs("%var a\n%if a %then %else %else %endif")[0].contains("second %else"));
        assert!(errs("%var a\n%if a %then %else %elseif a %then %endif")[0].contains("after %else"));
        assert_eq!(
            errs("%var a\n%if a %then x"),
            ["t.pas:2:1: error: unterminated conditional: missing %endif"]
        );
        assert!(errs("%var a\n%if a b")[0].contains("missing %then"));
        assert!(errs("%var a\n%if a b %then %endif")[0].contains("unexpected token"));
        assert!(errs("%var a\n%if (a %then %endif")[0].contains("missing `)`"));
        assert!(errs("%if %then %endif")[0].contains("incomplete predicate"));
        assert!(errs("%then")[0].contains("%then without"));
        assert!(errs("%config")[0].contains("only be used in a predicate"));
        assert!(errs("%var")[0].contains("at least one variable"));
        assert!(errs("%frobnicate;")[0].contains("unknown compiler directive %frobnicate"));
    }

    #[test]
    fn conditionals_not_allowed_in_comments() {
        // p. 4-45.
        assert!(errs("{%var x}")[0].contains("cannot be written inside a comment"));
        assert!(errs("(*%endif*)")[0].contains("cannot be written inside a comment"));
    }

    #[test]
    fn var_list_ends_at_line_end() {
        // `module` is a predeclared identifier, not a reserved word.
        assert_eq!(clean("%var color\nmodule m;"), ["module", "m"]);
    }

    #[test]
    fn error_and_warning() {
        let r = run("%error 'I have not finished.'\nx");
        assert_eq!(r.diags(), ["t.pas:1:1: error: I have not finished."]);
        let r = run("%var c\n%if c %then\n%else\n%WARNING 'You forgot -config.';\n%endif\nx");
        assert_eq!(r.diags(), ["t.pas:4:1: warning: You forgot -config."]);
        assert!(!r.out.has_errors());
        assert_eq!(r.idents(), ["x"]);
        assert!(errs("%error x")[0].contains("needs a quoted string"));
        // A rejected argument token is lexed (and diagnosed) only once.
        assert_eq!(
            errs("%error 2#9"),
            [
                "t.pas:1:1: error: %error needs a quoted string",
                "t.pas:1:10: error: `9` is not a base-2 digit"
            ]
        );
        assert_eq!(
            errs("%include 16#;")
                .iter()
                .filter(|d| d.contains("missing digits"))
                .count(),
            1
        );
    }

    #[test]
    fn exit_stops_the_file() {
        assert_eq!(clean("a %exit; b c"), ["a"]);
        // Inside an untaken branch %exit has no effect (p. 4-52).
        assert_eq!(clean("%var v\n%if v %then %exit %endif a"), ["a"]);
        // Open conditionals of the exited file are dropped silently.
        assert_eq!(clean("%if _isp__m68k %then a %exit b"), ["a"]);
    }

    #[test]
    fn debug_lines() {
        // pp. 4-54..4-55.
        let src = "a := 1;\n%DEBUG; writeln(a);\nb\nc %debug; d e\nf";
        assert_eq!(clean(src), ["a", "b", "c", "f"]);
        let opts = Options {
            cond: true,
            ..opts()
        };
        let r = run_opts(src, &opts);
        assert_eq!(r.idents(), ["a", "writeln", "a", "b", "c", "d", "e", "f"]);
        assert!(errs("%debug x")[0].contains("expected `;` after %debug"));
        // Without -cond the line is a comment (ref 6.4.7, p. 6-12): no
        // lexer errors from it.  With -cond they are reported.
        let src = "%debug; writeln('unterminated ?\nx";
        assert_eq!(clean(src), ["x"]);
        let r = run_opts(src, &opts);
        assert!(
            r.diags()[0].contains("unterminated string"),
            "{:?}",
            r.diags()
        );
    }

    #[test]
    fn pragmas_pass_through() {
        let r = run(
            "%natural_alignment; %word_alignment; %push_alignment %pop_alignment; \
             %begin_inline; %end_inline; %begin_noinline; %end_noinline; \
             {%natural_alignment} (*%push_alignment*)",
        );
        assert!(r.out.diagnostics.is_empty(), "{:?}", r.diags());
        use Pragma as P;
        assert_eq!(
            r.kinds(),
            [
                P::NaturalAlignment,
                P::WordAlignment,
                P::PushAlignment,
                P::PopAlignment,
                P::BeginInline,
                P::EndInline,
                P::BeginNoinline,
                P::EndNoinline,
                P::NaturalAlignment,
                P::PushAlignment,
            ]
            .map(K::Pragma)
        );
        assert_eq!(r.sm.span_text(r.out.tokens[8].span), "{%natural_alignment}");
        assert!(errs("%natural_alignment x")[0].contains("expected `;`"));
        // Skipped in an untaken branch.
        assert!(clean("%var v\n%if v %then %natural_alignment; %endif").is_empty());
    }

    #[test]
    fn listing_directives_are_dropped() {
        assert_eq!(
            clean("%list; a %nolist; b %eject; {%eject} c"),
            ["a", "b", "c"]
        );
        assert!(errs("%list")[0].contains("expected `;` after %list"));
        assert!(errs("{%list junk}")[0].contains("unexpected text after %list"));
    }

    #[test]
    fn slibrary_is_rejected() {
        assert!(errs("%slibrary 'x.plb';")[0].contains("not supported"));
    }

    #[test]
    fn include_and_search_path() {
        let dir = scratch("include");
        std::fs::create_dir_all(dir.join("ins")).unwrap();
        std::fs::create_dir_all(dir.join("ins2")).unwrap();
        std::fs::write(dir.join("ins/a.ins.pas"), "a1 %include 'b.ins.pas'; a2").unwrap();
        std::fs::write(dir.join("ins2/b.ins.pas"), "b1").unwrap();
        // Same name in cwd and -idir: the working directory wins (p. 6-20).
        std::fs::write(dir.join("ins/c.ins.pas"), "c_idir").unwrap();
        std::fs::write(dir.join("c.ins.pas"), "c_cwd").unwrap();
        let opts = Options {
            include_dirs: vec!["ins".into(), dir.join("ins2")],
            cwd: Some(dir.clone()),
            ..opts()
        };
        let r = run_opts(
            "m1 %INCLUDE 'a.ins.pas'; {%include 'c.ins.pas'} %include './ins2/b.ins.pas'; m2",
            &opts,
        );
        assert!(r.out.diagnostics.is_empty(), "{:?}", r.diags());
        assert_eq!(r.idents(), ["m1", "a1", "b1", "a2", "c_cwd", "b1", "m2"]);
        // Spans point into the included file.
        let a1 = &r.out.tokens[1];
        assert!(r.sm.file(a1.span.file).path.ends_with("ins/a.ins.pas"));
        assert_eq!(r.sm.span_text(a1.span), "a1");
        // ... and the file records the %include that loaded it.
        let b1 = &r.out.tokens[2];
        let chain = r.sm.include_chain(b1.span.file);
        assert_eq!(chain.len(), 2);
        assert_eq!(chain[0].file, a1.span.file);
        assert_eq!(r.sm.file(chain[1].file).path, PathBuf::from("t.pas"));
        // Eof belongs to the main file.
        let eof = r.out.tokens.last().unwrap();
        assert_eq!(r.sm.file(eof.span.file).path, PathBuf::from("t.pas"));
    }

    #[test]
    fn root_maps_slash_names() {
        // `--root`: `/sys/ins/x` is looked up under the root, relative
        // names are not affected, and a missing file is not searched for
        // elsewhere.
        let dir = scratch("include_root");
        std::fs::create_dir_all(dir.join("r/sys/ins")).unwrap();
        std::fs::write(dir.join("r/sys/ins/x.ins.pas"), "x1").unwrap();
        std::fs::write(dir.join("y.ins.pas"), "y1").unwrap();
        let opts = Options {
            cwd: Some(dir.clone()),
            root: Some("r".into()),
            ..opts()
        };
        let r = run_opts(
            "%include '/sys/ins/x.ins.pas'; %include 'y.ins.pas';",
            &opts,
        );
        assert!(r.out.diagnostics.is_empty(), "{:?}", r.diags());
        assert_eq!(r.idents(), ["x1", "y1"]);
        let d = run_opts("%include '/y.ins.pas';", &opts).diags();
        assert_eq!(d, ["t.pas:1:1: error: include file `/y.ins.pas` not found"]);
    }

    #[test]
    fn insert_is_include_with_a_warning() {
        // Message 321, p. 9-42.
        let dir = scratch("insert");
        std::fs::write(dir.join("a.ins.pas"), "a1").unwrap();
        let opts = Options {
            cwd: Some(dir.clone()),
            ..opts()
        };
        let r = run_opts("%insert 'a.ins.pas'; m", &opts);
        assert_eq!(r.idents(), ["a1", "m"]);
        assert_eq!(
            r.diags(),
            ["t.pas:1:1: warning: unrecognized option (%insert); assuming %include"]
        );
        assert!(!r.out.has_errors());
    }

    #[test]
    fn include_errors() {
        let dir = scratch("include_errors");
        std::fs::write(dir.join("self.ins.pas"), "s %include 'self.ins.pas';").unwrap();
        std::fs::write(dir.join("p.ins.pas"), "%include 'q.ins.pas';").unwrap();
        std::fs::write(dir.join("q.ins.pas"), "%include 'p.ins.pas';").unwrap();
        std::fs::write(dir.join("open.ins.pas"), "%if _isp__m68k %then x").unwrap();
        let opts = Options {
            cwd: Some(dir.clone()),
            ..opts()
        };
        let d = run_opts("%include 'nope.ins.pas';", &opts).diags();
        assert_eq!(
            d,
            ["t.pas:1:1: error: include file `nope.ins.pas` not found"]
        );
        let d = run_opts("%include 'self.ins.pas';", &opts).diags();
        assert_eq!(d.len(), 1);
        assert!(
            d[0].starts_with(&format!(
                "{}:1:3: error: include cycle",
                dir.join("self.ins.pas").display()
            )),
            "{d:?}"
        );
        let d = run_opts("%include 'p.ins.pas';", &opts).diags();
        assert_eq!(d.len(), 1);
        assert!(d[0].contains("include cycle"), "{d:?}");
        let d = run_opts("%include 'open.ins.pas'; %endif", &opts).diags();
        assert_eq!(d.len(), 2, "{d:?}");
        assert!(d[0].contains("open.ins.pas:1:1: error: unterminated conditional"));
        assert!(d[1].contains("%endif without a matching %if"));
        assert!(run_opts("%include 'x'", &opts).diags()[0].contains("`x` not found"));
        assert!(run_opts("%include '~/x';", &opts).diags()[0].contains("not supported"));
        assert!(run_opts("%include 'self.ins.pas'", &opts)
            .diags()
            .iter()
            .any(|d| d.contains("expected `;` after %include")));
        // %include in a skipped region has no effect (p. 4-55).
        let r = run_opts("%var v\n%if v %then %include 'nope'; %endif", &opts);
        assert!(r.out.diagnostics.is_empty());
    }

    #[test]
    fn predeclared_come_from_options() {
        // Without a target's list nothing is predeclared.
        let r = run_opts("%if _ISP__M68K %then x %endif", &Options::default());
        assert!(r.diags()[0].contains("`_isp__m68k` is not declared with %var"));
        assert_eq!(
            run_opts("%var _ISP__M68K", &Options::default()).diags(),
            Vec::<String>::new()
        );
        // Names are case-insensitive, whatever case the target wrote.
        let o = Options {
            predeclared: vec![("Tgt_$X".into(), true)],
            ..Default::default()
        };
        let r = run_opts("%if TGT_$x %then a %endif %ifdef tgt_$X %then b %endif", &o);
        assert!(r.out.diagnostics.is_empty(), "{:?}", r.diags());
        assert_eq!(r.idents(), ["a", "b"]);
    }

    #[test]
    fn sr10_predeclared_names() {
        // Owner ruling on reference question 21 (docs/reference-
        // clarifications.md, "4.7 Predeclared conditional variables").
        for (p, want) in [
            ("isp_$m68k", true),
            ("ISP_$A88K", false),
            ("obj_$coff", true),
            ("OBJ_$BIN", false),
        ] {
            assert_eq!(
                clean(&format!("%if {p} %then t %else f %endif")),
                [if want { "t" } else { "f" }],
                "%if {p}"
            );
            // %ifdef asks whether the variable is declared, not whether it
            // is true (p. 4-49): every predeclared variable is declared.
            assert_eq!(
                clean(&format!("%ifdef {p} %then t %else f %endif")),
                ["t"],
                "%ifdef {p}"
            );
        }
    }

    #[test]
    fn base_ins_pas_guards() {
        // Excerpts of Apollo's SR10.2 /sys/ins/base.ins.pas (lines 35-40,
        // 68-74, 95-99, 123-129, 178-187), conditional lines verbatim,
        // other lines replaced by marker identifiers; the two `obj_$bin`
        // lines at the end are ours (base.ins.pas does not test it).
        let src = "\
%ifdef not isp_$m68k %then
    %var isp_$m68k
%endif
%ifdef not isp_$a88k %then
    %var isp_$a88k
%endif
%IF ISP_$A88K or ISP_$M68k %THEN  { SR10 or later }
    clock_sr10
%ELSE
    clock_sr9
%ENDIF
%IF ISP_$A88K %THEN
    n_user_247
%ELSE
    n_user_56
%ENDIF
%IFDEF obj_$coff %THEN                  { If sr10 or later }
    errout_2
%ELSE
    errout_3
%ENDIF
%IF ISP_$A88K %THEN  
    ec_a88k
%ELSEIF ISP_$M68K %THEN  { SR10 or later 68k }
    ec_m68k
%ELSE
    ec_sr9
%ENDIF
%IFDEF obj_$bin %THEN bin_declared %ENDIF
%IF obj_$bin %THEN bin_true %ENDIF
";
        // The guards do not redeclare the predeclared variables (no
        // "already declared" error), and the SR10 m68k branches are taken.
        assert_eq!(
            clean(src),
            [
                "clock_sr10",
                "n_user_56",
                "errout_2",
                "ec_m68k",
                "bin_declared"
            ]
        );
    }

    #[test]
    fn predeclared_cannot_be_set() {
        // p. 4-48: no %enable or -config of a predeclared variable.
        for n in [
            "isp_$m68k",
            "ISP_$A88K",
            "obj_$coff",
            "obj_$bin",
            "_isp__a88k",
        ] {
            assert!(errs(&format!("%enable {n}"))[0].contains("cannot be enabled"));
            assert!(errs(&format!("%var {n}"))[0].contains("already declared"));
            let o = Options {
                config: Some(vec!["other".into(), n.into()]),
                ..opts()
            };
            assert_eq!(
                run_opts("%var other\nx", &o).diags(),
                [format!(
                    "dpc: error: predeclared conditional variable `{n}` cannot be set with -config"
                )]
            );
        }
    }

    fn with_config(names: &[&str]) -> Options {
        Options {
            config: Some(names.iter().map(|s| s.to_string()).collect()),
            ..opts()
        }
    }

    #[test]
    fn config_sets_several_names() {
        // Figure 6-2, p. 6-13, with its run "-config first third"
        // (p. 6-14), its %VAR list with blanks (the figure's commas:
        // `var_and_enable_lists_with_commas`), statements replaced by
        // markers.
        let src = "%VAR first second third\n\
                   %IF first %THEN x5 %ENDIF\n\
                   %IF second %THEN y10 %ENDIF\n\
                   %IF third %THEN z15 %ENDIF\nend_marker";
        assert_eq!(clean(src), ["end_marker"]);
        let r = run_opts(src, &with_config(&["first", "third"]));
        assert!(r.out.diagnostics.is_empty(), "{:?}", r.diags());
        assert_eq!(r.idents(), ["x5", "z15", "end_marker"]);
    }

    #[test]
    fn config_names_are_case_insensitive() {
        let src = "%var Color mono\n%if COLOR %then c %else m %endif";
        let r = run_opts(src, &with_config(&["cOLOR"]));
        assert!(r.out.diagnostics.is_empty(), "{:?}", r.diags());
        assert_eq!(r.idents(), ["c"]);
        // Dotted names (p. 4-50).
        let src = "%VAR code.sr9 code.sr8\n%IF code.SR8 %THEN a %ELSE b %ENDIF";
        assert_eq!(run_opts(src, &with_config(&["CODE.sr8"])).idents(), ["a"]);
    }

    #[test]
    fn config_does_not_declare() {
        // p. 6-12: "var must be a conditional variable declared with
        // %var"; -config sets, %var declares (p. 4-50).
        let o = with_config(&["color"]);
        let undeclared = "dpc: warning: -config variable `color` is not declared with %var";
        // %ifdef asks "declared with %var" (p. 4-49): not by -config.  A
        // name no %var declares compiles, with a warning (owner,
        // 2026-10-20).
        let r = run_opts("%ifdef color %then d %else u %endif", &o);
        assert_eq!(r.diags(), [undeclared]);
        assert!(!r.out.has_errors());
        assert_eq!(r.idents(), ["u"]);
        // %if of an undeclared name is an error (p. 4-50), -config or not.
        let r = run_opts("%if color %then d %endif", &o);
        assert!(
            r.diags()[0].contains("`color` is not declared with %var"),
            "{:?}",
            r.diags()
        );
        // The name takes effect when %var declares it, also in an
        // include-file guard (p. 4-49).
        let r = run_opts(
            "%ifdef not(color) %then\n%var color\n%endif\n%if color %then c %endif",
            &o,
        );
        assert!(r.out.diagnostics.is_empty(), "{:?}", r.diags());
        assert_eq!(r.idents(), ["c"]);
        // A name never declared: one warning per name, whatever its case.
        let r = run_opts(
            "%var a\n%if a %then x %else y %endif",
            &with_config(&["color", "b"]),
        );
        assert_eq!(
            r.diags(),
            [
                undeclared,
                "dpc: warning: -config variable `b` is not declared with %var"
            ]
        );
        assert_eq!(r.idents(), ["y"]);
        // A %var in a region not compiled declares nothing.
        let r = run_opts(
            "%var a\n%if a %then\n%var color\n%endif\n%ifdef color %then d %else u %endif",
            &o,
        );
        assert_eq!(r.diags(), [undeclared]);
        assert_eq!(r.idents(), ["u"]);
    }

    #[test]
    fn config_sets_true_once() {
        // p. 4-50: setting the same variable to true more than once, with
        // %enable or -config, is an error.
        let r = run_opts("%var a\n%enable a", &with_config(&["a"]));
        assert_eq!(
            r.diags(),
            ["t.pas:2:9: error: conditional variable `a` is already set to true"]
        );
        let r = run_opts("%var a\n%if a %then x %endif", &with_config(&["a", "A"]));
        assert_eq!(
            r.diags(),
            ["dpc: error: conditional variable `A` is set to true more than once by -config"]
        );
    }

    #[test]
    fn config_directive_follows_the_option() {
        // p. 4-50: %config is true iff the command line has -config.
        let src = "%if %config %then on %else off %endif";
        assert_eq!(clean(src), ["off"]);
        assert_eq!(run_opts(src, &with_config(&["x"])).idents(), ["on"]);
        // ... and "you cannot declare %config in a %var directive"
        // (p. 4-51): `%var %config` has no name to declare.
        assert!(errs("%var %config")[0].contains("at least one variable"));
    }

    /// The reference's color/mono examples for %error (p. 4-51) and
    /// %warning (p. 4-52), compiled without and with -config.
    #[test]
    fn reference_color_mono_examples() {
        let error_example = "%VAR color mono\n\
                             %IF color %THEN\n\
                             {Code for color node.}\n\
                             %ELSEIF mono %THEN\n\
                             %ERROR 'I have not finished the code for a monochromatic node.'\n\
                             %ENDIF\n";
        assert!(run(error_example).diags().is_empty());
        assert!(run_opts(error_example, &with_config(&["color"]))
            .diags()
            .is_empty());
        let r = run_opts(error_example, &with_config(&["mono"]));
        assert_eq!(
            r.diags(),
            ["t.pas:5:1: error: I have not finished the code for a monochromatic node."]
        );
        assert!(r.out.has_errors());
        // p. 4-52 prints the string without its closing quote (an
        // erratum); here it is closed.
        let warning_example = "%VAR color mono\n\
                               %IF color %THEN\n\
                               {Code for color node.}\n\
                               %ELSE\n\
                               %WARNING 'You forgot to use the -CONFIG color option.'\n\
                               %ENDIF\n";
        let r = run(warning_example);
        assert_eq!(
            r.diags(),
            ["t.pas:5:1: warning: You forgot to use the -CONFIG color option."]
        );
        assert!(!r.out.has_errors());
        assert_eq!(
            run_opts(warning_example, &with_config(&["mono"])).diags(),
            ["t.pas:5:1: warning: You forgot to use the -CONFIG color option."]
        );
        assert!(run_opts(warning_example, &with_config(&["color"]))
            .diags()
            .is_empty());
        // The %config example (pp. 4-50..4-51), with `%warning 'string'`
        // for the page's `%warning('...')` (a form 4.7 does not define).
        let config_example = "%VAR color mono\n\
                              %IF color %THEN\n\
                              {This is the code for color nodes.}\n\
                              %ELSEIF mono %THEN\n\
                              {This is the code for monochromatic nodes.}\n\
                              %ELSEIF %config %THEN\n\
                              %warning 'You did not set color or mono to true.';\n\
                              %ENDIF\n";
        assert!(run(config_example).diags().is_empty());
        assert!(run_opts(config_example, &with_config(&["mono"]))
            .diags()
            .is_empty());
        let r = run_opts(config_example, &with_config(&["other"]));
        assert_eq!(
            r.diags(),
            [
                "t.pas:7:1: warning: You did not set color or mono to true.",
                "dpc: warning: -config variable `other` is not declared with %var"
            ]
        );
        // ... and as printed, `%warning('...');` (owner, 2026-10-20).
        let printed = config_example.replace(
            "%warning 'You did not set color or mono to true.';",
            "%warning('You did not set color or mono to true.');",
        );
        assert_ne!(printed, config_example);
        let r = run_opts(&printed, &with_config(&["other"]));
        assert_eq!(
            r.diags()[0],
            "t.pas:7:1: warning: You did not set color or mono to true."
        );
        assert_eq!(r.diags().len(), 2, "{:?}", r.diags());
    }

    #[test]
    fn error_and_warning_in_parentheses() {
        // Owner, 2026-10-20: `%warning('x')` and `%error('x')` as well as
        // `%warning 'x'` (p. 4-51).
        let r = run("%warning('w'); a %error('e')\nb %warning 'v'; c");
        assert_eq!(
            r.diags(),
            [
                "t.pas:1:1: warning: w",
                "t.pas:1:18: error: e",
                "t.pas:2:3: warning: v"
            ]
        );
        assert_eq!(r.idents(), ["a", "b", "c"]);
        assert!(errs("%warning('w';")[0].contains("missing `)`"));
        assert!(errs("%warning(w)")[0].contains("needs a quoted string"));
    }

    #[test]
    fn var_and_enable_lists_with_commas() {
        // Figure 6-2 (p. 6-13) `%VAR first, second, third`; owner,
        // 2026-10-20: blanks, commas or both.
        for list in ["a, b, c", "a,b,c", "a b, c", "a ,b c"] {
            let src = format!("%var {list}\n%enable c, a\n%if a and c and not b %then t %endif");
            assert_eq!(clean(&src), ["t"], "{list}");
        }
        // Figure 6-2 itself, with -config first third.
        let src = "%VAR first, second, third\n\
                   %IF first %THEN x5 %ENDIF\n%IF second %THEN y10 %ENDIF\n\
                   %IF third %THEN z15 %ENDIF";
        let r = run_opts(src, &with_config(&["first", "third"]));
        assert!(r.out.diagnostics.is_empty(), "{:?}", r.diags());
        assert_eq!(r.idents(), ["x5", "z15"]);
        // A comma stands between two names.
        assert!(errs("%var a,\nx")[0].contains("a variable name must follow `,`"));
        assert!(errs("%var a,, b")[0].contains("a variable name must follow `,`"));
        assert!(errs("%var , a")[0].contains("at least one variable"));
    }

    #[test]
    fn comment_checking() {
        // ref 6.4.5, p. 6-11, the reference's fragment.
        let src = "{This comment should be closed, but I forgot to do it!\n\
                   x := 0; {We need this statement. }\ny";
        assert_eq!(clean(src), ["y"]);
        let o = Options {
            comchk: true,
            ..opts()
        };
        let r = run_opts(src, &o);
        assert_eq!(
            r.diags(),
            ["t.pas:2:9: warning: Unbalanced comment; another comment start found before end."]
        );
        assert_eq!(r.idents(), ["y"]);
        // Only the comment's own kind is looked for; one warning per
        // extra left delimiter; included files are checked too.
        let r = run_opts("(* { (* x (* *) { { (* } a \"(*\" b", &o);
        assert_eq!(r.diags().len(), 3, "{:?}", r.diags());
        assert_eq!(r.idents(), ["a", "b"]);
        // Not in a region that is not compiled.
        let r = run_opts("%var v\n%if v %then { { } %endif c", &o);
        assert!(r.diags().is_empty(), "{:?}", r.diags());
    }

    #[test]
    fn include_host_absolute_path() {
        // A host-absolute name is used as is, whatever the working
        // directory (ref 6.4.13, p. 6-20; Path::is_absolute, so Windows
        // drive and UNC names count too).
        let dir = scratch("include_host_absolute_path");
        std::fs::create_dir_all(dir.join("cwd")).unwrap();
        std::fs::write(dir.join("abs.ins.pas"), "abs").unwrap();
        let abs = std::fs::canonicalize(dir.join("abs.ins.pas")).unwrap();
        assert!(abs.is_absolute());
        let o = Options {
            cwd: Some(dir.join("cwd")),
            include_dirs: vec!["nope".into()],
            ..opts()
        };
        let r = run_opts(&format!("%include '{}'; m", abs.display()), &o);
        assert!(r.out.diagnostics.is_empty(), "{:?}", r.diags());
        assert_eq!(r.idents(), ["abs", "m"]);
    }

    #[test]
    fn lexer_errors_suppressed_in_skipped_regions() {
        assert_eq!(clean("%var v\n%if v %then @ ? %else a %endif"), ["a"]);
        assert!(errs("@")[0].contains("unexpected character"));
    }
}
