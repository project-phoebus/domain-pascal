//! Integration tests of the reference's compiler options (ref 6.4,
//! Table 6-2, pp. 6-6..6-8; `crates/dpc/src/refopts.rs`,
//! `docs/compiler-options.md`): run the `dpc` binary.

use std::path::PathBuf;
use std::process::Command;

fn dpc() -> Command {
    Command::new(env!("CARGO_BIN_EXE_dpc"))
}

/// A fresh scratch directory under the cargo target dir.
fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("options")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

struct Run {
    code: Option<i32>,
    stdout: String,
    stderr: String,
    /// The output file `m.s`, if written.
    asm: Option<String>,
}

/// Compile `src` as `m.pas` in a scratch directory: `dpc m.pas ARGS`, the
/// source first as in the reference's `pas source [options]` (6.3,
/// p. 6-4); the output is `m.s` there unless ARGS say otherwise.
fn run(name: &str, src: &str, args: &[&str]) -> Run {
    let dir = scratch(name);
    std::fs::write(dir.join("m.pas"), src).unwrap();
    let out = dpc()
        .current_dir(&dir)
        .arg("m.pas")
        .args(args)
        .output()
        .unwrap();
    Run {
        code: out.status.code(),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        asm: std::fs::read_to_string(dir.join("m.s")).ok(),
    }
}

/// The reference's %error example (4.7 "%error", p. 4-51), in a module:
/// an error with `-config mono`.
const ERROR_EXAMPLE: &str = "module m;
%VAR color mono
%IF color %THEN
  {Code for color node.}
  procedure p; begin end;
%ELSEIF mono %THEN
   %ERROR 'I have not finished the code for a monochromatic node.'
%ENDIF
";

/// The reference's %warning example (4.7 "%warning", p. 4-52), in a
/// module: a warning without `-config color`.  The page prints the string
/// without its closing quote (an erratum); it is closed here.
const WARNING_EXAMPLE: &str = "module m;
%VAR color mono
%IF color %THEN
  {Code for color node.}
  procedure p; begin end;
%ELSE
   %WARNING 'You forgot to use the -CONFIG color option.'
%ENDIF
";

#[test]
fn config_reference_error_example() {
    let r = run("config_error_none", ERROR_EXAMPLE, &[]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    assert_eq!(r.stderr, "");
    let asm = r.asm.unwrap();
    assert!(!asm.contains("P:"), "{asm}");
    let r = run("config_error_color", ERROR_EXAMPLE, &["-config", "color"]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    assert!(r.asm.unwrap().contains("P:"));
    // "If you do compile with the -config mono option, Domain Pascal prints
    // out the following error message ... does not create an executable
    // object" (p. 4-51).
    let r = run("config_error_mono", ERROR_EXAMPLE, &["-config", "mono"]);
    assert_eq!(r.code, Some(1));
    assert!(
        r.stderr.starts_with(
            "m.pas:7:4: error: I have not finished the code for a monochromatic node."
        ),
        "{}",
        r.stderr
    );
    assert!(r.asm.is_none());
}

#[test]
fn config_reference_warning_example() {
    // "if you don't compile with the -config color option, Domain Pascal
    // prints out [the warning] ... A warning does not prevent the compiler
    // from creating an executable object" (p. 4-52).
    let r = run("config_warning_none", WARNING_EXAMPLE, &[]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    assert!(
        r.stderr
            .starts_with("m.pas:7:4: warning: You forgot to use the -CONFIG color option."),
        "{}",
        r.stderr
    );
    assert!(r.asm.is_some());
    let r = run("config_warning_mono", WARNING_EXAMPLE, &["-config", "mono"]);
    assert!(r.stderr.contains("warning: You forgot"), "{}", r.stderr);
    let r = run(
        "config_warning_color",
        WARNING_EXAMPLE,
        &["-config", "COLOR"],
    );
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    assert_eq!(r.stderr, "");
    assert!(r.asm.unwrap().contains("P:"));
    // With -nwarn the warning is not shown (ref 6.4.30, p. 6-35), but
    // -msgs still counts it.
    let r = run(
        "config_warning_nwarn",
        WARNING_EXAMPLE,
        &["-nwarn", "-msgs"],
    );
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    assert_eq!(
        r.stderr,
        format!(
            "No errors, 1 warning, no info msgs, dpc {}\n",
            env!("CARGO_PKG_VERSION")
        )
    );
}

#[test]
fn config_several_names_and_percent_config() {
    // Figure 6-2 (p. 6-13) run as "-config first third" (p. 6-14), its
    // statements replaced by routines (no I/O in dpc); its %VAR list with
    // commas (owner, 2026-10-20).
    let src = "module m;
%VAR first, second, third
%IF first %THEN procedure x5; begin end; %ENDIF
%IF second %THEN procedure y10; begin end; %ENDIF
%IF third %THEN procedure z15; begin end; %ENDIF
%IF %config %THEN procedure configured; begin end; %ENDIF
";
    let asm = run("config_none", src, &[]).asm.unwrap();
    assert!(!asm.contains("X5:") && !asm.contains("Z15:") && !asm.contains("CONFIGURED:"));
    let r = run("config_first_third", src, &["-config", "first", "third"]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    let asm = r.asm.unwrap();
    assert!(
        asm.contains("X5:") && !asm.contains("Y10:") && asm.contains("Z15:"),
        "{asm}"
    );
    assert!(asm.contains("CONFIGURED:"));
    // The list ends at the next option; `--` ends the options.
    let dir = scratch("config_dashdash");
    std::fs::write(dir.join("m.pas"), src).unwrap();
    let out = dpc()
        .current_dir(&dir)
        .args(["-config", "second", "--", "m.pas"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let asm = std::fs::read_to_string(dir.join("m.s")).unwrap();
    assert!(asm.contains("Y10:") && !asm.contains("X5:"));
    // Without `--` the file name is taken as a name of the list.
    let out = dpc()
        .current_dir(&dir)
        .args(["-config", "second", "m.pas"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("no input file (-config took the arguments after it"),
        "{err}"
    );
}

#[test]
fn config_errors() {
    let src = "module m;\n%var a\n";
    // p. 4-50: set to true more than once.
    let r = run("config_twice", src, &["-config", "a", "A"]);
    assert_eq!(r.code, Some(1));
    assert!(
        r.stderr
            .contains("`A` is set to true more than once by -config"),
        "{}",
        r.stderr
    );
    let r = run(
        "config_enable",
        "module m;\n%var a\n%enable a\n",
        &["-config", "a"],
    );
    assert_eq!(r.code, Some(1));
    assert!(r.stderr.contains("already set to true"), "{}", r.stderr);
    // p. 4-48: not a predeclared variable.
    let r = run("config_predeclared", src, &["-config", "_ISP__M68K"]);
    assert_eq!(r.code, Some(1));
    assert!(
        r.stderr.contains("cannot be set with -config"),
        "{}",
        r.stderr
    );
    let r = run("config_predeclared_ptr", src, &["-config", "_PTR__64"]);
    assert_eq!(r.code, Some(1));
    assert!(
        r.stderr.contains("cannot be set with -config"),
        "{}",
        r.stderr
    );
    // A usage error: no names, or not a name.
    let r = run("config_empty", src, &["-config"]);
    assert_eq!(r.code, Some(2));
    assert!(
        r.stderr.contains("-config needs at least one"),
        "{}",
        r.stderr
    );
    let r = run("config_bad", src, &["-config", "a-b"]);
    assert_eq!(r.code, Some(2));
}

#[test]
fn cond_compiles_debug_lines() {
    // ref 6.4.7, p. 6-12; %debug, pp. 4-54..4-55.
    let src = "module m;\n%debug; procedure dbg; begin end;\nprocedure p; begin end;\n";
    let asm = run("ncond", src, &[]).asm.unwrap();
    assert!(!asm.contains("DBG:") && asm.contains("P:"));
    let asm = run("cond", src, &["-cond"]).asm.unwrap();
    assert!(asm.contains("DBG:") && asm.contains("P:"));
    assert_eq!(
        run("ncond2", src, &["-ncond"]).asm,
        run("ncond3", src, &[]).asm
    );
}

#[test]
fn idir_and_dash_i_search_in_order() {
    let dir = scratch("idir");
    for (d, name) in [("a", "pa"), ("b", "pb")] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
        std::fs::write(
            dir.join(d).join("x.ins.pas"),
            format!("procedure {name}; begin end;\n"),
        )
        .unwrap();
    }
    std::fs::write(dir.join("m.pas"), "module m;\n%include 'x.ins.pas';\n").unwrap();
    let asm = |args: &[&str]| {
        let out = dpc()
            .current_dir(&dir)
            .arg("m.pas")
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        std::fs::read_to_string(dir.join("m.s")).unwrap()
    };
    assert!(asm(&["-idir", "a", "b"]).contains("PA:"));
    assert!(asm(&["-idir", "b", "a"]).contains("PB:"));
    assert!(asm(&["-I", "b", "-idir", "a"]).contains("PB:"));
    assert!(asm(&["-idir", "a", "-Ib"]).contains("PA:"));
}

#[test]
fn natural_is_the_directive_at_the_start() {
    // ref 6.4.22, p. 6-26: "-natural has the same effect as the
    // %natural_alignment compiler directive."
    let src = "module m;
type r = record c: char; i: integer32; end;
var v: r;
procedure p(var x: r); begin x.i := 1; end;
";
    let plain = run("nnatural", src, &[]).asm.unwrap();
    let natural = run("natural", src, &["-natural"]).asm.unwrap();
    let directive = run("directive", &format!("%natural_alignment;\n{src}"), &[])
        .asm
        .unwrap();
    assert_ne!(plain, natural);
    assert_eq!(natural, directive);
    assert_eq!(run("nnatural2", src, &["-nnatural"]).asm.unwrap(), plain);
}

#[test]
fn binary_options() {
    let src = "module m;\nprocedure p; begin end;\n";
    // -nb: compiled, nothing written (ref 6.4.3, p. 6-9).
    let r = run("nb", src, &["-nb"]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    assert!(r.asm.is_none());
    // ... but errors are still found.
    let r = run(
        "nb_error",
        "module m;\nprocedure p; begin x := 1; end;\n",
        &["-nb"],
    );
    assert_eq!(r.code, Some(1));
    // -b pathname: pathname.s (p. 6-10's `pathname.bin`).
    let dir = scratch("b_path");
    std::fs::write(dir.join("m.pas"), src).unwrap();
    for (arg, file) in [("jest", "jest.s"), ("other.s", "other.s")] {
        let out = dpc()
            .current_dir(&dir)
            .args(["m.pas", "-b", arg])
            .output()
            .unwrap();
        assert!(out.status.success());
        assert!(dir.join(file).is_file(), "{file}");
    }
    let r = run("b_o", src, &["-b", "x", "-o", "y.s"]);
    assert_eq!(r.code, Some(2));
    let r = run("b_default", src, &["-b"]);
    assert!(r.asm.is_some());
}

#[test]
fn comchk_warns_of_unbalanced_comments() {
    // ref 6.4.5, p. 6-11.
    let src = "module m;\n{This comment should be closed, but I forgot to do it!\n\
               procedure p; {We need this statement. }\nprocedure q; begin end;\n";
    let r = run("ncomchk", src, &[]);
    assert_eq!(r.stderr, "");
    let r = run("comchk", src, &["-comchk"]);
    assert_eq!(r.code, Some(0));
    assert!(
        r.stderr.starts_with(
            "m.pas:3:14: warning: Unbalanced comment; another comment start found before end."
        ),
        "{}",
        r.stderr
    );
}

#[test]
fn msgs_report() {
    let ok = "module m;\n";
    let r = run("msgs", ok, &["-msgs"]);
    let v = env!("CARGO_PKG_VERSION");
    assert_eq!(
        r.stderr,
        format!("No errors, no warnings, no info msgs, dpc {v}\n")
    );
    let r = run(
        "msgs_err",
        "module m;\nprocedure p; begin x := 1; y := 2; end;\n",
        &["-msgs"],
    );
    assert!(
        r.stderr
            .ends_with(&format!("2 errors, no warnings, no info msgs, dpc {v}\n")),
        "{}",
        r.stderr
    );
    assert_eq!(run("nmsgs", ok, &["-nmsgs"]).stderr, "");
}

#[test]
fn version() {
    // The version and the commit the binary was built from (build.rs);
    // `--version` is the same.
    for flag in ["-version", "--version"] {
        let out = dpc().arg(flag).output().unwrap();
        assert!(out.status.success());
        let s = String::from_utf8_lossy(&out.stdout).into_owned();
        let head = format!("dpc {} (commit ", env!("CARGO_PKG_VERSION"));
        assert!(s.starts_with(&head) && s.ends_with(")\n"), "{flag}: {s}");
        let commit = &s[head.len()..s.len() - 2];
        assert!(!commit.is_empty() && !commit.contains(' '), "{flag}: {s}");
    }
    // "do not include the filename" (ref 6.4.29, p. 6-35).
    let r = run("version_file", "module m;\n", &["-version"]);
    assert_eq!(r.code, Some(2));
    assert!(r.stderr.contains("-version is used alone"), "{}", r.stderr);
}

#[test]
fn accepted_noted_and_refused() {
    let src = "module m;\nprocedure p; begin end;\n";
    let base = run("base", src, &[]).asm.unwrap();
    // Defaults and options without effect on dpc: same output, silent.
    let r = run(
        "silent",
        src,
        &[
            "-ac",
            "-bounds_violation",
            "-ncomchk",
            "-compress",
            "-ncond",
            "-ndb",
            "-nexp",
            "-nfrnd",
            "-nimap",
            "-nindexl",
            "-ninfo",
            "-niso",
            "-nl",
            "-nmap",
            "-nmsgs",
            "-nnatural",
            "-nclines",
            "-opt",
            "3",
            "-nprasm",
            "-nstd",
            "-nsubchk",
            "-warn",
            "-xrs",
            "-cpu",
            "any",
        ],
    );
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    assert_eq!(r.stderr, "");
    assert_eq!(r.asm.unwrap(), base);
    // Accepted with a note each: same output (`-cpu mathchip` selects
    // MC68020 code, which this program has no use for: only the `.arch`
    // line differs).
    let r = run(
        "noted",
        src,
        &[
            "-map", "-exp", "-l", "-dbs", "-alnchk", "-std", "-info", "4", "-cpu", "mathchip",
        ],
    );
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    assert_eq!(r.stderr.lines().count(), 8, "{}", r.stderr);
    assert!(
        r.stderr.lines().all(|l| l.starts_with("dpc: note: -")),
        "{}",
        r.stderr
    );
    let asm = r.asm.unwrap();
    assert!(asm.contains("\t.arch\t68020\n"), "{asm}");
    assert_eq!(asm.replace("\t.arch\t68020\n", ""), base);
    // Refused: a usage error, nothing written.
    for args in [
        &["-subchk"][..],
        &["-opt", "0"],
        &["-pic"],
        &["-iso"],
        &["-cpu", "a88k"],
        &["-dba"],
        &["-nxrs"],
    ] {
        let r = run("refused", src, args);
        assert_eq!(r.code, Some(2), "{args:?}");
        assert!(r.stderr.contains("is not supported"), "{}", r.stderr);
        assert!(r.asm.is_none());
    }
    // A pair given twice.
    let r = run("pair", src, &["-warn", "-nwarn"]);
    assert_eq!(r.code, Some(2));
    assert!(
        r.stderr.contains("-nwarn conflicts with -warn"),
        "{}",
        r.stderr
    );
    // dpc's own long options still work beside them.
    let r = run(
        "mixed",
        src,
        &["--strict", "-config", "x", "--loop-align=off"],
    );
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    // `x` is declared by no %var: a warning naming it (owner, 2026-10-20).
    assert_eq!(
        r.stderr,
        "dpc: warning: -config variable `x` is not declared with %var\n"
    );
    assert!(r.asm.unwrap().contains("0x0000"), "--loop-align=off taken");
}

/// `--native-user` (docs/aarch64.md, "User code"): only for Domain/OS on
/// aarch64; a main program is then an ordinary routine, a division by a
/// variable is tested first, a longword loaded whole at any address.
#[test]
fn native_user() {
    let be = "--target=aarch64_be-apollo-domainos";
    let src = "program m;
type t = record a: integer; l: integer32 end;
var p: ^t; x, y: integer32;
begin
  x := p^.l div y;
  x := x mod 7;
end.
";
    let r = run("native_user_m68k", src, &["--native-user"]);
    assert_ne!(r.code, Some(0));
    assert!(r.stderr.contains("--native-user: only with"), "{}", r.stderr);
    let r = run("native_user_kernel", src, &[be]);
    assert_ne!(r.code, Some(0));
    assert!(r.stderr.contains("a main program is not supported"), "{}", r.stderr);
    let r = run("native_user", src, &[be, "--native-user"]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    let asm = r.asm.unwrap();
    // Its descriptor and its code (../source docs/sau31-native-format.md, 2).
    assert!(asm.contains("\t.globl\t\"m.entry\"\n\t.hidden\t\"m.entry\"\n\"m.entry\":\n"), "{asm}");
    assert!(
        asm.contains("\"m\":\n\t.hword\t0xa31f, 0\n\t.word\t\"m.entry\"\n\t.word\t0\n\t.hword\t0, 0\n"),
        "{asm}"
    );
    assert_eq!(asm.matches("\tbrk\t#5\n").count(), 1, "{asm}");
    assert!(!asm.contains("ldrh"), "{asm}");
}

/// A change of a volatile object by the counters of the kernel's page
/// (../source docs/sau31-native-format.md, 8; docs/sau31-native-user.md,
/// 3.2; bead domain-pascal-cnlb6), in user code only; also a
/// store into a packed field beside a volatile one (`a`), whose byte it
/// shares.
#[test]
fn native_user_volatile() {
    let src = "module m;
type r = [volatile] record l: integer32; n: integer; s: set of 0..15 end;
  f = packed record a: 0..7; b: [volatile] boolean; c: 0..15 end;
  d = [device] record l: integer32 end;
  rp = ^r; fp = ^f; dp = ^d;
procedure p(in x: rp; in y: fp; in z: dp; in k: integer);
begin
  x^.l := x^.l + 1;
  x^.n := x^.n - k;
  x^.s := x^.s - [3];
  y^.b := true;
  y^.a := k;
  x^.l := k;
  z^.l := z^.l + 1;
end;
";
    let be = "--target=aarch64_be-apollo-domainos";
    let calls = |asm: &str| asm.matches("\tblr\tx16\n").count();
    let at = |asm: &str, n: u32| asm.contains(&format!("\tmovz\tx16, #{n}, lsl #0\n\tmovk\tx16, #15423, lsl #16\n\tblr\tx16\n"));
    let r = run("native_user_volatile", src, &[be, "--native-user"]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    let asm = r.asm.unwrap();
    assert_eq!(calls(&asm), 6, "{asm}");
    assert!([0xf100, 0xf200, 0xf220, 0xf320, 0xf340].iter().all(|&n| at(&asm, n)), "{asm}");
    let r = run("native_kernel_volatile", src, &[be]);
    assert_eq!(calls(&r.asm.unwrap()), 0);
}

/// The elementary functions in user code: ../source's static routines by a
/// `bl`, a double in d0 (bead domain-pascal-3wmki); `**` has none.
/// A nested routine passed as an argument (bead domain-pascal-sr0t): a
/// descriptor copied into the frame in user code; the kernel's routine
/// pointers are plain addresses, so it is refused there, and in a
/// position-independent unit.
#[test]
fn nested_routine_passed() {
    let src = "module m;
procedure walk(procedure p(n: integer32); options(val_param)); options(val_param); extern;
procedure run;
var s: integer32;
  procedure add(n: integer32); options(val_param);
  begin s := s + n end;
begin
  s := 0;
  walk(add);
end;
";
    // The DOMAIN C compiler's trampoline (cc.m68k 6.9, 0x0ABCB2) but for
    // its `nop`.
    let r = run("nested_passed_m68k", src, &[]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    let asm = r.asm.unwrap();
    let words = ["#0x41f9,", "#0x43f9,", "move.l\t%fp,(", "#0x4ef9,", "#ADD,", "CACHE_$CLEAR", "pea\t("];
    let mut at = asm.find("RUN:").unwrap();
    for w in words {
        at += asm[at..].find(w).unwrap_or_else(|| panic!("{w}: {asm}"));
    }
    let be = "--target=aarch64_be-apollo-domainos";
    let r = run("nested_passed_user", src, &[be, "--native-user"]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    let asm = r.asm.unwrap();
    assert!(asm.contains("ldr\tw15, [x16, #16]\n\tb\t\"add.entry\""), "{asm}");
    let r = run("nested_passed_kernel", src, &[be]);
    assert!(r.stderr.contains("a nested routine as an argument on this target"), "{}", r.stderr);
    let r = run("nested_passed_pic", src, &["--pic"]);
    assert!(r.stderr.contains("in a position-independent unit"), "{}", r.stderr);
    let r = run("nested_passed_strict", src, &["--strict"]);
    assert_ne!(r.code, Some(0));
}

#[test]
fn native_user_mathematics() {
    let flags = ["--target=aarch64_be-apollo-domainos", "--native-user"];
    let src = |e: &str| format!("module m;\nprocedure p(var x: double; var s: single);\nbegin {e} end;\n");
    let r = run("native_user_math", &src("x := exp(x) + sin(x) * cos(x) - arctan(x) / ln(x); s := exp(s)"), &flags);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    let asm = r.asm.unwrap();
    for (f, n) in [("exp", 2), ("sin", 1), ("cos", 1), ("arctan", 1), ("ln", 1)] {
        assert_eq!(asm.matches(&format!("\tbl\t\"native_${f}\"\n")).count(), n, "{f}: {asm}");
    }
    assert!(asm.contains("\tfcvt\td0, s16\n\tbl\t\"native_$exp\"\n\tldp\td16, d17, [sp], #16\n\tfcvt\ts16, d0\n"), "{asm}");
    let r = run("native_user_pow", &src("x := x ** 2.5"), &flags);
    assert!(r.stderr.contains("`**` of reals with --native-user"), "{}", r.stderr);
}

/// Signatures and cells (../source docs/sau31-native-format.md, 2.2, 3.1),
/// and a routine that comes back twice by its name (6.4).
#[test]
fn native_user_cells() {
    let src = "module m;
type st = integer32; cb = ^procedure(in w: integer); options(val_param);
var c: cb;
function pfm_$cleanup(out h: st): st; extern;
procedure e(in w: integer; in l: integer32; in b: char; in x: single); options(val_param); extern;
procedure p(in w: integer; in l: integer32); options(val_param);
var h: st;
begin
  if pfm_$cleanup(h) <> 0 then return;
  e(w, l, 'a', 1.0);
  c^(w);
end;
";
    let r = run("native_user_cells", src, &["--target=aarch64_be-apollo-domainos", "--native-user"]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    let asm = r.asm.unwrap();
    assert!(asm.contains("\t.word\t0x3c3ff020\n\t.word\t\"pfm_$cleanup\"\n\t.word\t0\n\t.hword\t1, 1\n"), "{asm}");
    // word, longword, byte, single; and the word and longword of p.
    for sig in ["0x02,0x01,0x05,0x06,0x00", "0x02,0x01,0x00", "0x02,0x00"] {
        assert!(asm.contains(&format!("\t.byte\t{sig}\n")), "{sig}: {asm}");
    }
    assert!(asm.contains("\tblr\tx11\n") && asm.contains("stp\td8, d9"), "{asm}");
}

/// Data sections' names in lower case (the same page, 10.2); the kernel's
/// stay in capitals.
#[test]
fn native_user_sections() {
    let src = "module ovl, my_code$, my_data$;
var (trait_data$) a: integer32 := 5;
var c: integer32 := 4;
function f: integer32; begin f := a + c; end;
";
    let be = "--target=aarch64_be-apollo-domainos";
    let user = run("native_user_sections", src, &[be, "--native-user"]).asm.unwrap();
    assert!(user.contains("\".data.overlay.trait_data$\"") && user.contains("\".moddata.OVL.my_data$\""), "{user}");
    let kernel = run("native_user_sections_k", src, &[be]).asm.unwrap();
    assert!(kernel.contains("\".data.overlay.TRAIT_DATA$\"") && kernel.contains("\".moddata.OVL.MY_DATA$\""), "{kernel}");
}

/// The m68k's data model on macOS (docs/dcc-data-model.md): 4-byte
/// pointers, values turned round, an address in initialised data as the
/// distance from its cell, in the list for the start-up code.
#[test]
fn m68k_data() {
    let src = "module m;
type p_t = ^integer32;
var x: integer32 := 16#12345678; q: p_t := addr(x);
function f(p: p_t): integer32; options(val_param); begin f := p^ + sizeof(p_t); end;
";
    let r = run("m68k_data_m68k", src, &["--m68k-data"]);
    assert!(r.stderr.contains("--m68k-data: only with"), "{}", r.stderr);
    let r = run("m68k_data", src, &["--target=arm64-apple-darwin", "--m68k-data"]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    let asm = r.asm.unwrap();
    assert!(asm.contains("0x12,0x34,0x56,0x78"), "{asm}");
    assert!(asm.contains("l_dpc.fix.0:\n\t.long\tl_dpc.data.0+0-l_dpc.fix.0\n"), "{asm}");
    assert!(asm.contains("l_dpc.at.0:\n\t.long\tl_dpc.fix.0-l_dpc.at.0\n"), "{asm}");
    assert!(asm.contains("#0x100000000") && asm.contains("\trev\tw"), "{asm}");
}

/// Arguments in native user code are formed in their own registers (bead
/// domain-pascal-2952t): constants and addresses always, a load only where
/// nothing between it and the call may change what it reads.
#[test]
fn native_user_arguments() {
    let src = "module m;
function g(var x: integer32): integer32; options(val_param); extern;
procedure q(a, b: integer32); options(val_param); extern;
procedure p(k: integer32); options(val_param);
var n: integer32;
begin
  n := k;
  q(5, n);
  q(g(n), n);
  q(n, g(n));
end;
";
    let flags = ["--target=aarch64_be-apollo-domainos", "--native-user"];
    let r = run("native_user_arguments", src, &flags);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    let asm = r.asm.unwrap();
    assert!(asm.contains("w0, #5"), "{asm}");
    // `n` read before `g` in the second call (right to left), so held
    // across it; after `g` in the third, so in w0 at once.
    let second = asm.split("\tblr\tx17").nth(1).unwrap();
    assert!(!second.contains("ldr\tw1,") && !second.contains("ldur\tw1,"), "{asm}");
    let last = asm.split("\tblr\tx17").nth(4).unwrap();
    assert!(last.contains("ldr\tw0, [x29") || last.contains("ldur\tw0, [x29"), "{asm}");
}

/// A variant label given twice in one variant part is a warning, one given
/// again in a nested part is not (bead domain-pascal-fvc).
#[test]
fn repeated_variant_label() {
    let src = "module m;
type
  r = record
    case integer of
      1, 2: (a: integer32);
      2: (b: integer);
      3: (case integer of 1: (c: integer32));
  end;
procedure p(out x: r);
begin
  x.a := 1;
end;
";
    let r = run("repeated_variant_label", src, &[]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    assert_eq!(r.stderr.matches("this variant label has already been given").count(), 1, "{}", r.stderr);
    assert!(r.stderr.contains("m.pas:6:7"), "{}", r.stderr);
}

/// `--list-unset-results`: the functions that can return without their
/// result, one line each, and no others (bead domain-pascal-vabgd).
#[test]
fn list_unset_results() {
    let src = "module m;
type
  r = record a, b: integer; end;
  c = (red, green);
procedure stop; options(noreturn); extern; procedure pgm_$exit; extern;
function g(in n: integer): integer; extern;

function never(in n: integer): integer;
begin discard(g(n)); end;

function early(in n: integer): integer;
begin
  if n = 0 then return;
  early := 1;
end;

function branch(in n: integer): integer;
begin if n = 0 then branch := 1; end;

function none_of(in n: integer): integer;
begin case n of 1: none_of := 1; 2: none_of := 2; end; end;

function loop(in n: integer): integer;
var i: integer;
begin for i := 1 to n do loop := i; end;

function left(in n: integer): integer;
begin while true do begin if n = 0 then exit; left := 1; return; end; end;

function jump(in n: integer): integer;
label 1;
begin if n = 0 then goto 1; jump := 1; 1: end;

function inner(in n: integer): integer;
  procedure s; begin if n = 0 then inner := 1; end;
begin s; end;

function self(in n: integer): integer;
begin if n = 0 then self := 1 else discard(self(n - 1)); end;

procedure fatal; internal; begin stop; end;

function ok1(in n: integer): integer;
begin if n = 0 then ok1 := 1 else ok1 := 2; end;
function ok2(in n: integer): integer;
begin if n = 0 then begin ok2 := 1; return; end; fatal; end;
function ok3(in n: integer): r;
begin with ok3 do a := n; end;
function ok4(in n: c): integer;
begin case n of red: ok4 := 1; green: ok4 := 2; end; end;
function ok5(in n: integer): integer;
  procedure s; begin ok5 := 1; end;
begin s; end;
function ok6(in n: integer): integer;
begin repeat if g(n) = 0 then begin ok6 := 1; exit; end; until false; end;
function ok7(in n: integer): integer;
label 1;
begin if n = 0 then goto 1; stop; 1: ok7 := 1; end;
function ok8(in n: integer): integer;
var i: integer;
begin for i := 1 to 3 do ok8 := i; end;
function ok9(in n: integer): integer;
begin if n = 0 then ok9 := 1 else pgm_$exit; end;
procedure p; begin return; end;
";
    let r = run("list_unset_results", src, &["--list-unset-results"]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    let lines: Vec<&str> = r.stdout.lines().map(|l| &l[l.find("m.pas:").unwrap() + 6..]).collect();
    assert_eq!(
        lines,
        [
            "8: never: result never set, at the end",
            "11: early: result not set on a path, at the return on line 13",
            "17: branch: result not set on a path, at the end",
            "20: none_of: result not set on a path, at the end",
            "23: loop: result not set on a path, at the end",
            "27: left: result not set on a path, at the end",
            "30: jump: result not set on a path, at the end",
            "34: inner: result not set on a path, at the end",
            "38: self: result not set on a path, at the end",
        ]
    );
}
