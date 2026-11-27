//! DWARF line information for `dpc -g` (owner, 2026-11-27;
//! docs/aarch64.md, "Debug information").
//!
//! The emitter writes `.file N "path"` for every source file (the main
//! file and its `%include`s, N = the file's [`FileId::index`] + 1) and a
//! `.loc N line column` before the code of each statement; the assembler
//! (clang's integrated assembler) builds `__DWARF,__debug_line` from them.
//! What it does not build is the compile unit that points a debugger at
//! that table: [`LineInfo::sections`] writes it, DWARF 4, into
//! `__DWARF,__debug_abbrev` and `__DWARF,__debug_info`: one
//! `DW_TAG_compile_unit` (name, directory, producer, language Pascal 83,
//! `DW_AT_stmt_list`, the text's low and high pc) with a
//! `DW_TAG_subprogram` per routine (name, pc range, frame base x29,
//! declaration file and line).  The linker then records the object in the
//! executable's debug map, where lldb finds it.
//!
//! Only directives and labels are added: the instructions are the same
//! with and without `-g`.

use std::fmt::Write as _;
use std::rc::Rc;

use dpc_syntax::{SourceMap, Span};

/// `DW_LANG_Pascal83` (DWARF 4, 7.12).
const DW_LANG_PASCAL83: u16 = 0x0009;

/// The source files of one compilation, for `.file` and `.loc`.
#[derive(Clone, Debug)]
pub struct LineInfo {
    /// The compilation directory (`DW_AT_comp_dir`): relative file names
    /// are relative to it.
    pub comp_dir: String,
    files: Vec<SrcFile>,
}

#[derive(Clone, Debug)]
struct SrcFile {
    path: String,
    text: Rc<str>,
    line_starts: Vec<u32>,
}

/// A source position as the line table takes it: (file number, line,
/// column), all 1-based.
pub(crate) type Loc = (u32, u32, u32);

/// One routine for the compile unit's `DW_TAG_subprogram`s.
pub(crate) struct Subprogram {
    /// The name the debugger shows (the Pascal symbol, `SUM_TO`).
    pub name: String,
    /// Labels at the routine's first instruction and right after its last.
    pub begin: String,
    pub end: String,
    pub global: bool,
    /// Where it is declared (file number, line).
    pub decl: (u32, u32),
}

impl LineInfo {
    /// The files of `sm` (all loaded so far: the main file first, then the
    /// `%include`d ones), with `comp_dir` as the compilation directory.
    pub fn new(sm: &SourceMap, comp_dir: impl Into<String>) -> LineInfo {
        let files = sm
            .files()
            .map(|f| {
                let mut line_starts = vec![0];
                line_starts.extend(
                    f.text
                        .bytes()
                        .enumerate()
                        .filter(|&(_, b)| b == b'\n')
                        .map(|(i, _)| i as u32 + 1),
                );
                SrcFile {
                    path: f.path.display().to_string(),
                    text: f.text.clone(),
                    line_starts,
                }
            })
            .collect();
        LineInfo {
            comp_dir: comp_dir.into(),
            files,
        }
    }

    fn line_col(&self, file: usize, offset: u32) -> (u32, u32) {
        let f = &self.files[file];
        let line = f.line_starts.partition_point(|&s| s <= offset) - 1;
        (line as u32 + 1, offset - f.line_starts[line] + 1)
    }

    /// The position of `span`'s start.
    pub(crate) fn locate(&self, span: Span) -> Loc {
        let k = span.file.index();
        let (line, col) = self.line_col(k, span.lo);
        (k as u32 + 1, line, col)
    }

    /// The line of `span`'s last byte, at its first non-blank column: a
    /// routine's `end` (its span runs to the `;` after `end`).
    pub(crate) fn end_of(&self, span: Span) -> Loc {
        let k = span.file.index();
        let (line, _) = self.line_col(k, span.hi.saturating_sub(1).max(span.lo));
        let f = &self.files[k];
        let start = f.line_starts[line as usize - 1] as usize;
        let blanks = f.text.as_bytes()[start..]
            .iter()
            .take_while(|&&b| b == b' ' || b == b'\t')
            .count();
        (k as u32 + 1, line, blanks as u32 + 1)
    }

    /// The `.file` directives, one per source file.
    pub(crate) fn file_directives(&self, out: &mut String) {
        for (k, f) in self.files.iter().enumerate() {
            let _ = writeln!(out, "\t.file\t{} {}", k + 1, quote(&f.path));
        }
    }

    /// The compile unit: `__debug_abbrev`, `__debug_info`, and the start
    /// of `__debug_line` that the assembler fills from the `.loc`s.  The
    /// unit covers the text from label `text_begin` to `text_end`.
    pub(crate) fn sections(
        &self,
        out: &mut String,
        subprograms: &[Subprogram],
        text_begin: &str,
        text_end: &str,
    ) {
        // Forms: DW_FORM_string 0x08, data2 0x05, sec_offset 0x17, addr
        // 0x01, data4 0x06, exprloc 0x18, udata 0x0f, flag_present 0x19.
        out.push_str("\n\t.section\t__DWARF,__debug_abbrev,regular,debug\nLdpc_debug_abbrev:\n");
        let abbrevs: [(u8, u8, bool, &[(u8, u8)]); 3] = [
            // DW_TAG_compile_unit, children: producer, language, name,
            // stmt_list, comp_dir, low_pc, high_pc.
            (
                1,
                0x11,
                true,
                &[
                    (0x25, 0x08),
                    (0x13, 0x05),
                    (0x03, 0x08),
                    (0x10, 0x17),
                    (0x1b, 0x08),
                    (0x11, 0x01),
                    (0x12, 0x06),
                ],
            ),
            // DW_TAG_subprogram (external): name, low_pc, high_pc,
            // frame_base, decl_file, decl_line, external.
            (
                2,
                0x2e,
                false,
                &[
                    (0x03, 0x08),
                    (0x11, 0x01),
                    (0x12, 0x06),
                    (0x40, 0x18),
                    (0x3a, 0x0f),
                    (0x3b, 0x0f),
                    (0x3f, 0x19),
                ],
            ),
            // DW_TAG_subprogram (local): the same without external.
            (
                3,
                0x2e,
                false,
                &[
                    (0x03, 0x08),
                    (0x11, 0x01),
                    (0x12, 0x06),
                    (0x40, 0x18),
                    (0x3a, 0x0f),
                    (0x3b, 0x0f),
                ],
            ),
        ];
        for (code, tag, children, attrs) in abbrevs {
            let _ = writeln!(out, "\t.byte\t{code}, 0x{tag:02x}, {}", children as u8);
            for (at, form) in attrs {
                let _ = writeln!(out, "\t.byte\t0x{at:02x}, 0x{form:02x}");
            }
            out.push_str("\t.byte\t0, 0\n");
        }
        out.push_str("\t.byte\t0\n");

        out.push_str("\n\t.section\t__DWARF,__debug_info,regular,debug\nLdpc_debug_info:\n");
        out.push_str(".set Ldpc_set.len, Ldpc_debug_info_end-Ldpc_debug_info_start\n");
        out.push_str("\t.long\tLdpc_set.len\nLdpc_debug_info_start:\n");
        out.push_str("\t.short\t4\n"); // DWARF version
        out.push_str(".set Ldpc_set.abbrev, Ldpc_debug_abbrev-Ldpc_debug_abbrev\n");
        out.push_str("\t.long\tLdpc_set.abbrev\n");
        out.push_str("\t.byte\t8\n"); // address size
        out.push_str("\t.byte\t1\n"); // DW_TAG_compile_unit
        let _ = writeln!(
            out,
            "\t.asciz\t{}",
            quote(&format!("dpc {}", env!("CARGO_PKG_VERSION")))
        );
        let _ = writeln!(out, "\t.short\t{DW_LANG_PASCAL83}");
        let name = self.files.first().map_or("", |f| f.path.as_str());
        let _ = writeln!(out, "\t.asciz\t{}", quote(name));
        out.push_str(".set Ldpc_set.line, Ldpc_debug_line-Ldpc_debug_line_section\n");
        out.push_str("\t.long\tLdpc_set.line\n");
        let _ = writeln!(out, "\t.asciz\t{}", quote(&self.comp_dir));
        let _ = writeln!(out, "\t.quad\t{text_begin}");
        let _ = writeln!(out, ".set Ldpc_set.text, {text_end}-{text_begin}");
        out.push_str("\t.long\tLdpc_set.text\n");
        for (k, s) in subprograms.iter().enumerate() {
            let _ = writeln!(out, "\t.byte\t{}", if s.global { 2 } else { 3 });
            let _ = writeln!(out, "\t.asciz\t{}", quote(&s.name));
            let _ = writeln!(out, "\t.quad\t{}", s.begin);
            let _ = writeln!(out, ".set Ldpc_set.fn{k}, {}-{}", s.end, s.begin);
            let _ = writeln!(out, "\t.long\tLdpc_set.fn{k}");
            out.push_str("\t.byte\t1, 0x6d\n"); // DW_OP_reg29
            let mut uleb = |v: u32| {
                let mut v = v;
                let mut bytes = Vec::new();
                loop {
                    let b = (v & 0x7f) as u8;
                    v >>= 7;
                    if v == 0 {
                        bytes.push(b);
                        break;
                    }
                    bytes.push(b | 0x80);
                }
                let s: Vec<String> = bytes.iter().map(|b| format!("0x{b:02x}")).collect();
                let _ = writeln!(out, "\t.byte\t{}", s.join(", "));
            };
            uleb(s.decl.0);
            uleb(s.decl.1);
        }
        out.push_str("\t.byte\t0\n"); // the compile unit's children end
        out.push_str("Ldpc_debug_info_end:\n");

        // The assembler appends the line table built from the `.loc`s.
        out.push_str(
            "\n\t.section\t__DWARF,__debug_line,regular,debug\n\
             Ldpc_debug_line_section:\nLdpc_debug_line:\n",
        );
    }
}

/// `s` as an assembler string.
fn quote(s: &str) -> String {
    let mut q = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => q.push_str("\\\""),
            '\\' => q.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                let _ = write!(q, "\\{:03o}", c as u32);
            }
            c => q.push(c),
        }
    }
    q.push('"');
    q
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info() -> (LineInfo, dpc_syntax::FileId, dpc_syntax::FileId) {
        let mut sm = SourceMap::new();
        let m = sm.add(
            "m.pas",
            "program m;\n  begin\n  x := 1;\n  end.\n".to_string(),
        );
        let i = sm.add("dir/i.ins.pas", "procedure p;\nbegin\nend;\n".to_string());
        (LineInfo::new(&sm, "/work"), m, i)
    }

    #[test]
    fn locate_and_end() {
        let (li, m, i) = info();
        assert_eq!(li.locate(Span::new(m, 21, 22)), (1, 3, 3));
        assert_eq!(li.locate(Span::new(i, 13, 18)), (2, 2, 1));
        // A routine's span runs from `procedure` to the `;` after `end`.
        assert_eq!(li.end_of(Span::new(i, 0, 23)), (2, 3, 1));
        assert_eq!(li.end_of(Span::new(m, 0, 35)), (1, 4, 3));
    }

    #[test]
    fn file_directives_number_from_one() {
        let (li, _, _) = info();
        let mut out = String::new();
        li.file_directives(&mut out);
        assert_eq!(out, "\t.file\t1 \"m.pas\"\n\t.file\t2 \"dir/i.ins.pas\"\n");
    }

    #[test]
    fn quoting() {
        assert_eq!(quote(r#"a"b\c"#), r#""a\"b\\c""#);
        assert_eq!(quote("t\tx"), "\"t\\011x\"");
    }
}
