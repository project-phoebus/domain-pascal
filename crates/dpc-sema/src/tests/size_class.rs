//! `--size-class-layout` (`crate::Options::size_class_layout`): statics
//! and frame locals by size class, each class in reverse declaration
//! order, as the SR10.2 /com compiler laid them out (codegen-patterns 2,
//! "Size-class layout"; Reported by ../source, evidence/com/siotf,
//! siorf and uctnode), and the declaration-order layout without it.

use super::{analyze_src_with, M68kAbi};
use crate::program::{Program, Storage};

fn compile(src: &str, size_class_layout: bool) -> Program {
    let opts = crate::Options {
        size_class_layout,
        ..crate::Options::default()
    };
    analyze_src_with(src, &M68kAbi, &opts).unwrap_or_else(|e| panic!("unexpected errors: {e:#?}"))
}

/// The static offset of the unit-level variable `name`.
fn static_at(p: &Program, name: &str) -> u32 {
    let v = p
        .vars
        .iter()
        .find(|v| v.name == name && v.owner.is_none())
        .unwrap_or_else(|| panic!("no static {name}"));
    match v.storage {
        Storage::Static { offset, .. } => offset,
        ref s => panic!("{name} is not static: {s:?}"),
    }
}

/// The frame offset of `routine`'s local (or result variable) `name`.
fn frame_at(p: &Program, routine: &str, name: &str) -> i32 {
    let r = p
        .routines
        .iter()
        .find(|r| r.name == routine)
        .unwrap_or_else(|| panic!("no routine {routine}"));
    let v = r
        .frame_vars
        .iter()
        .map(|&v| p.var(v))
        .find(|v| v.name == name)
        .unwrap_or_else(|| panic!("no local {name} in {routine}"));
    match v.storage {
        Storage::Frame { offset } => offset,
        ref s => panic!("{name} is not in the frame: {s:?}"),
    }
}

fn data_size(p: &Program) -> u32 {
    p.data_sections
        .iter()
        .find(|(n, _)| n == ".data")
        .map_or(0, |(_, s)| *s)
}

/// /com/uctnode's edns.export block (A5 0x100A8, 0x28 bytes; Reported by
/// ../source, evidence/com/uctnode): edns_my_addr (12 bytes) +0x00, a
/// hole, server (12 bytes) +0x10, start_clock (time_$clock_t) +0x1C,
/// edns_verbose +0x22, edns_debug +0x24, trace +0x26.  `edns_my_addr` is
/// an `extern` defined in the unit: it takes its place at the `define`.
const UCTNODE_EXPORT: &str = "module edns_export;
type
  edns_addr_t = record net: integer32; node: integer32; sock: integer; pad: integer; end;
  time_$clock_t = [aligned(1)] packed record high: integer32; low: 0..65535; end;
var
  edns_my_addr: extern edns_addr_t;
  trace: boolean;
  edns_debug: boolean;
  edns_verbose: boolean;
  start_clock: time_$clock_t;
  server: edns_addr_t;
define
  edns_my_addr;

";

#[test]
fn module_statics_by_size_class() {
    let p = compile(UCTNODE_EXPORT, true);
    assert_eq!(static_at(&p, "edns_my_addr"), 0x00);
    assert_eq!(static_at(&p, "server"), 0x10);
    assert_eq!(static_at(&p, "start_clock"), 0x1C);
    assert_eq!(static_at(&p, "edns_verbose"), 0x22);
    assert_eq!(static_at(&p, "edns_debug"), 0x24);
    assert_eq!(static_at(&p, "trace"), 0x26);
    assert_eq!(data_size(&p), 0x27);
}

#[test]
fn module_statics_in_declaration_order_by_default() {
    let p = compile(UCTNODE_EXPORT, false);
    assert_eq!(static_at(&p, "trace"), 0x00);
    assert_eq!(static_at(&p, "edns_debug"), 0x02);
    assert_eq!(static_at(&p, "edns_verbose"), 0x04);
    // The packed `time_$clock_t` at a multiple of 4 (a longword at 0).
    assert_eq!(static_at(&p, "start_clock"), 0x08);
    assert_eq!(static_at(&p, "server"), 0x10);
    assert_eq!(static_at(&p, "edns_my_addr"), 0x1C);
    assert_eq!(data_size(&p), 0x28);
}

/// A cut of /com/siorf's program variables (siorf.pas, Apollo's shipped
/// source; the image's data block A5 0x100CC, Reported by ../source,
/// evidence/com/siorf): the classes 8 bytes and more (8-aligned), 4..7,
/// 2..3, 1, each in reverse declaration order.  The offsets are the
/// image's relative to the first object of each class: `line` (9
/// bytes) and `key` (12) leave holes to the next multiple of 8, `time`
/// (6 bytes, a longword field) takes 8; `i,j,k,l` lie l, k, j, i.
const SIORF_STATICS: &str = "program siorf;
type
  string_t = array[1..256] of char;
  stream_$sk_t = record a, b, c: integer32; end;
  time_$clock_t = [aligned(1)] packed record high: integer32; low: 0..65535; end;
var
  status, st: integer32;
  filename, xmitname: string_t;
  filenamelen, xmitnamelen: integer;
  format: char;
  key: stream_$sk_t;
  line: array[1..9] of char;
  i, j, k, l: integer;
  time: time_$clock_t;
  secs, giveup_time: integer32;
  goteof, forever: boolean;
  hostptr: ^string_t;
begin
end.
";

#[test]
fn program_statics_by_size_class() {
    let p = compile(SIORF_STATICS, true);
    // 8 bytes and more: line, key, xmitname, filename.
    assert_eq!(static_at(&p, "line"), 0x000);
    assert_eq!(static_at(&p, "key"), 0x010);
    assert_eq!(static_at(&p, "xmitname"), 0x020);
    assert_eq!(static_at(&p, "filename"), 0x120);
    // 4..7: hostptr, giveup_time, secs, time, st, status.
    assert_eq!(static_at(&p, "hostptr"), 0x220);
    assert_eq!(static_at(&p, "giveup_time"), 0x224);
    assert_eq!(static_at(&p, "secs"), 0x228);
    assert_eq!(static_at(&p, "time"), 0x22C);
    assert_eq!(static_at(&p, "st"), 0x234);
    assert_eq!(static_at(&p, "status"), 0x238);
    // 2..3: l, k, j, i, xmitnamelen, filenamelen.
    assert_eq!(static_at(&p, "l"), 0x23C);
    assert_eq!(static_at(&p, "k"), 0x23E);
    assert_eq!(static_at(&p, "j"), 0x240);
    assert_eq!(static_at(&p, "i"), 0x242);
    assert_eq!(static_at(&p, "xmitnamelen"), 0x244);
    assert_eq!(static_at(&p, "filenamelen"), 0x246);
    // 1: forever, goteof, format, each at an even address.
    assert_eq!(static_at(&p, "forever"), 0x248);
    assert_eq!(static_at(&p, "goteof"), 0x24A);
    assert_eq!(static_at(&p, "format"), 0x24C);
    assert_eq!(data_size(&p), 0x24D);
}

#[test]
fn program_statics_in_declaration_order_by_default() {
    let p = compile(SIORF_STATICS, false);
    assert_eq!(static_at(&p, "status"), 0x000);
    assert_eq!(static_at(&p, "st"), 0x004);
    assert_eq!(static_at(&p, "filename"), 0x008);
    assert_eq!(static_at(&p, "format"), 0x20C);
    assert_eq!(static_at(&p, "key"), 0x210);
    assert_eq!(static_at(&p, "line"), 0x21C);
    assert_eq!(static_at(&p, "i"), 0x226);
    // The packed `time_$clock_t` at a multiple of 4 (a longword at 0).
    assert_eq!(static_at(&p, "time"), 0x230);
    assert_eq!(static_at(&p, "hostptr"), 0x244);
}

/// Statics with an initial value are placed by their size class as any
/// other (Reported by ../source: /com/cmf's cmf_subs, `nl_ptr` +0x1AC0
/// first of the 4..7 class, `first`, `ff`, `nl` +0x1AD4..+0x1AD8 among the
/// bytes), a `define`d `extern` with one too.  A routine's `static`
/// variable is allocated where declared, with a best-effort warning (not
/// settled).  Overlay sections keep their declaration order.
#[test]
fn initialized_statics_by_class_overlays_in_declaration_order() {
    let src = "module m;
type t14 = record a, b, c: integer32; d: integer; end;
var
  late: boolean;
  last_id: integer := 100;
  template: t14 := [a := 1, b := 2, c := 3, d := 4];
  big: t14;
  ext: extern integer32;
var (shared)
  s1: boolean;
  s2: t14;
define ext := 5;
procedure q;
var keep: static integer;
begin keep := 1; end;
";
    let was = dpc_syntax::diag::set_strict(false);
    let p = compile(src, true);
    let warned = dpc_syntax::diag::take_best_effort();
    dpc_syntax::diag::set_strict(was);
    assert!(
        !warned
            .iter()
            .any(|w| w.message.contains("a static with an initial value")),
        "{warned:#?}"
    );
    assert!(
        warned
            .iter()
            .any(|w| w.message.contains("a routine's static variable")),
        "{warned:#?}"
    );
    // The first class in reverse declaration order: big, template; then
    // the rest; `keep` (a routine's static) after the unit's classes
    // (/com/wbak's write_tree statics after the unit's).
    assert_eq!(static_at(&p, "big"), 0x00);
    assert_eq!(static_at(&p, "template"), 0x10);
    assert_eq!(static_at(&p, "ext"), 0x20);
    assert_eq!(static_at(&p, "last_id"), 0x24);
    assert_eq!(static_at(&p, "late"), 0x26);
    assert_eq!(static_at_owned(&p, "keep"), 0x28);
    assert_eq!(static_at(&p, "s1"), 0x00);
    assert_eq!(static_at(&p, "s2"), 0x04);
}

/// The static offset of the routine's `static` variable `name`.
fn static_at_owned(p: &Program, name: &str) -> u32 {
    let v = p
        .vars
        .iter()
        .find(|v| v.name == name)
        .unwrap_or_else(|| panic!("no static {name}"));
    match v.storage {
        Storage::Static { offset, .. } => offset,
        ref s => panic!("{name} is not static: {s:?}"),
    }
}

/// /com/siorf's processfile (0x9A42, `link #-48`) and its nested
/// create_file (0x9688, two link slots, redef_mask -12), declarations as
/// in siorf.pas; the offsets are the image's.
const SIORF_PROCESSFILE: &str = "program siorf;
type
  aptr_t = ^integer;
  string_t = array[1..256] of char;
procedure processfile;
var
   uasc_file: boolean;
   partial_rec: boolean;
   new_len_mapped, filepos, absfilepos, oldfilepos: integer32;
   len: integer;
   fileptr: aptr_t;
   created_file: boolean;

   function create_file(in file_type: char): boolean;
   var
       redef_mask: integer32;
   begin
       redef_mask := 0;
       uasc_file := file_type = 'u';
       create_file := redef_mask = 0;
   end;

begin
   created_file := create_file('u');
   partial_rec := false;
   new_len_mapped := 0; filepos := 0; absfilepos := 0; oldfilepos := 0;
   len := 0;
   fileptr := nil;
end;

function wait_ack: boolean;
var ch : char;
    ackbuff : string_t;
    acklen : integer32;
    junk : boolean;
begin
    ch := 'a'; ackbuff[1] := ch; acklen := 1; junk := false;
    wait_ack := junk;
end;

function exists: boolean;
var
    p: univ_ptr;
    len: integer32;
begin
    p := nil; len := 0;
    exists := len = 0;
end;

begin
  processfile;
end.
";

#[test]
fn frame_locals_by_size_class() {
    let p = compile(SIORF_PROCESSFILE, true);
    let at = |n| frame_at(&p, "processfile", n);
    assert_eq!(at("fileptr"), -8);
    assert_eq!(at("oldfilepos"), -12);
    assert_eq!(at("absfilepos"), -16);
    assert_eq!(at("filepos"), -20);
    assert_eq!(at("new_len_mapped"), -24);
    assert_eq!(at("len"), -26);
    assert_eq!(at("created_file"), -28);
    assert_eq!(at("partial_rec"), -30);
    assert_eq!(at("uasc_file"), -32);
    assert_eq!(frame_at(&p, "create_file", "redef_mask"), -12);
    // wait_ack 0x8BE4 (`link #-276`): ackbuff -264 (8-aligned under the
    // slot), acklen -268, junk and ch, the result variable last.
    let at = |n| frame_at(&p, "wait_ack", n);
    assert_eq!(at("ackbuff"), -264);
    assert_eq!(at("acklen"), -268);
    assert_eq!(at("junk"), -270);
    assert_eq!(at("ch"), -272);
    assert_eq!(at("wait_ack"), -274);
    // exists 0x9564: len -8, p -12 (declared p, len).
    assert_eq!(frame_at(&p, "exists", "len"), -8);
    assert_eq!(frame_at(&p, "exists", "p"), -12);
}

#[test]
fn frame_locals_in_declaration_order_by_default() {
    let p = compile(SIORF_PROCESSFILE, false);
    let at = |n| frame_at(&p, "processfile", n);
    assert_eq!(at("uasc_file"), -6);
    assert_eq!(at("partial_rec"), -8);
    assert_eq!(at("new_len_mapped"), -12);
    assert_eq!(at("oldfilepos"), -24);
    assert_eq!(at("len"), -26);
    assert_eq!(at("fileptr"), -32);
    assert_eq!(at("created_file"), -34);
    assert_eq!(frame_at(&p, "exists", "p"), -8);
    assert_eq!(frame_at(&p, "exists", "len"), -12);
}

/// The compiler's objects go among the sorted locals as without the
/// option: in front of the first local taking fewer frame bytes (the
/// 8-byte copy of `u` above the longword local, the longword result
/// between the longword and the word locals; the copies' place is not
/// settled by /com/siotf or siorf, which copy no parameter).
#[test]
fn compiler_objects_among_sorted_locals() {
    let src = "module m;
type uid_t = record high, low: integer32; end;
function f(u: uid_t): integer32;
var
  b: boolean;
  w: integer;
  l: integer32;
begin
  b := true; w := 1; l := u.high;
  f := l + w;
end;
";
    let p = compile(src, true);
    let at = |n| frame_at(&p, "f", n);
    let r = p.routines.iter().find(|r| r.name == "f").unwrap();
    assert_eq!(r.params[0].copy_offset, Some(-8));
    assert_eq!(at("l"), -12);
    assert_eq!(at("f"), -16);
    assert_eq!(at("w"), -18);
    assert_eq!(at("b"), -20);
}

/// The 4..7 class at multiples of 4, sets too (Reported by ../source:
/// /com/cpt's 4-byte set `opts` at +0xC34 after the 6-byte clock at
/// +0xC2C); without the option a set keeps its word alignment.
#[test]
fn a_set_in_the_4_to_7_class_is_4_aligned() {
    let src = "program p;
type clock = [aligned(1)] packed record high: integer32; low: 0..65535; end;
  s_t = set of 0..31;
var s: s_t; c: clock; d: integer32;
begin end.
";
    let p = compile(src, true);
    assert_eq!(
        (static_at(&p, "d"), static_at(&p, "c"), static_at(&p, "s")),
        (0, 4, 12)
    );
    let p = compile(src, false);
    assert_eq!(static_at(&p, "s"), 0);
}

/// In a frame, a 6-byte array of words at a multiple of 4 below a
/// longword (Reported by ../source: /com/xsubs main's `connv` at -560
/// below `status` at -552), and an 8-byte array of words with the 4..7
/// class, not the first (help dump_to_std_out's `connv` at -24); a
/// record of words of 8 bytes or more stays in the first class.
#[test]
fn word_arrays_in_frames_take_the_4_to_7_class() {
    let p = compile(
        "program p;
type w3 = array[0..2] of integer; w4 = array[0..3] of integer;
  r = record a, b, c, d: integer; end;
procedure q;
var c: w3; s: integer32;
begin end;
procedure t;
var big: r; v: w4; x: integer32;
begin end;
begin end.
",
        true,
    );
    assert_eq!((frame_at(&p, "q", "s"), frame_at(&p, "q", "c")), (-8, -16));
    // `big` (first class, 8-aligned) highest, then the 4..7 class in
    // reverse declaration order: x, then v.
    assert_eq!(frame_at(&p, "t", "big"), -16);
    assert_eq!(frame_at(&p, "t", "x"), -20);
    assert_eq!(frame_at(&p, "t", "v"), -28);
}

/// The first large static of the unit's `.data` ([`Program::large_statics`]).
fn large_from(p: &Program) -> Option<u32> {
    p.large_statics
        .iter()
        .find(|(n, _)| n == ".data")
        .map(|&(_, o)| o)
}

/// Large statics (more than 8192 bytes) come after the four size classes,
/// at their own alignment (Reported by ../source: /com/fpat's patterns,
/// 75 x 1024 bytes, at +0x1048 just after its byte class; /com/lst's avg,
/// 1000 records of 40 bytes, at +0x571C, A5 0x10098: 4 mod 8, just after
/// its last boolean).
#[test]
fn large_statics_after_the_classes() {
    let src = "program p;
type rec40 = record sum, count: integer32; w: array[1..16] of integer; end;
var
  avg: array[0..999] of rec40;
  patterns: array[1..75] of array[1..1024] of char;
  buf: array[1..1024] of char;
  n: integer32;
  len: integer;
  all: boolean;
  found: boolean;
begin end.
";
    let p = compile(src, true);
    assert_eq!(static_at(&p, "buf"), 0x000);
    assert_eq!(static_at(&p, "n"), 0x400);
    assert_eq!(static_at(&p, "len"), 0x404);
    assert_eq!(static_at(&p, "found"), 0x406);
    assert_eq!(static_at(&p, "all"), 0x408);
    // Reverse declaration order (not settled), each on a word, directly
    // after the one before (send_alarm's lists at +0x4E56, 2 mod 4, a
    // record with longwords; lst's avg fits either): patterns right after
    // `all`, avg right after it.
    assert_eq!(static_at(&p, "patterns"), 0x40A);
    assert_eq!(static_at(&p, "avg"), 0x40A + 76800);
    assert_eq!(large_from(&p), Some(0x40A));
    assert_eq!(data_size(&p), 0x40A + 76800 + 40000);
    // Without the option: declaration order, no large statics.
    let q = compile(src, false);
    assert_eq!(static_at(&q, "avg"), 0);
    assert_eq!(static_at(&q, "patterns"), 40000);
    assert!(q.large_statics.is_empty());
}

/// /com/pst's data block (A5 0x104A0; Reported by ../source,
/// evidence/com/pst): the byte class ends at +0x35BA, the compiler's
/// temporaries take 0x5C bytes from +0x35BC (`--data-temps`), and the four
/// large arrays follow: proc_lists (2 x 0x2008 bytes) +0x3618, names
/// (1024 x 80) +0x7628, infos (2 x 1024 x 0x200) +0x1B628, l1_infos
/// (2 x 64 x 0x200) +0x11B628; upids (1024 x 6 = 6144 bytes) stays in the
/// first class.  Declared here in the reverse of their order in the block.
#[test]
fn pst_large_statics_after_the_temporaries() {
    let src = "program pst;
type
  upids_t = array[1..6] of char;
  proc_list_t = record n: integer; pad: integer; l: array[1..2049] of integer32; end;
  name_t = array[1..80] of char;
  proc_reply_t = array[1..128] of integer32;
var
  l1_infos: array[0..1, 1..64] of proc_reply_t;
  infos: array[0..1, 1..1024] of proc_reply_t;
  names: array[1..1024] of name_t;
  proc_lists: array[0..1] of proc_list_t;
  ampm: char;
  rest: array[1..1464] of char;
  name_lens: array[1..1024] of upids_t;
  upids: array[1..1024] of upids_t;
begin end.
";
    let opts = crate::Options {
        size_class_layout: true,
        data_temps: 0x5C,
        ..crate::Options::default()
    };
    let p = analyze_src_with(src, &M68kAbi, &opts).unwrap();
    assert_eq!(static_at(&p, "upids"), 0x0000);
    assert_eq!(static_at(&p, "name_lens"), 0x1800);
    assert_eq!(static_at(&p, "rest"), 0x3000);
    assert_eq!(static_at(&p, "ampm"), 0x35B8);
    assert_eq!(static_at(&p, "proc_lists"), 0x3618);
    assert_eq!(static_at(&p, "names"), 0x7628);
    assert_eq!(static_at(&p, "infos"), 0x1B628);
    assert_eq!(static_at(&p, "l1_infos"), 0x11B628);
    assert_eq!(large_from(&p), Some(0x3618));
    assert_eq!(data_size(&p), 0x12B628);
}

/// The threshold: 16180 bytes stays in the first class (/com/wbak's
/// bkcom, 1989-07-13), 16400 is large (/com/pst's proc_lists,
/// 1989-09-07); between, dpc takes more than 16384 as large, with a
/// best-effort warning.
#[test]
fn large_static_threshold() {
    let src = "program p;
var
  a16400: array[1..16400] of char;
  a16385: array[1..16385] of char;
  a16384: array[1..16384] of char;
  a16182: array[1..16182] of char;
  a16180: array[1..16180] of char;
begin end.
";
    let was = dpc_syntax::diag::set_strict(false);
    let p = compile(src, true);
    let warned = dpc_syntax::diag::take_best_effort();
    dpc_syntax::diag::set_strict(was);
    let sized = |n: u32| {
        warned
            .iter()
            .any(|w| w.message.contains(&format!("a static of {n} bytes")))
    };
    assert!(sized(16385) && sized(16384) && sized(16182), "{warned:#?}");
    assert!(!sized(16180) && !sized(16400), "{warned:#?}");
    // The first class, 8-aligned, in reverse declaration order.
    assert_eq!(static_at(&p, "a16180"), 0);
    assert_eq!(static_at(&p, "a16182"), 16184);
    assert_eq!(static_at(&p, "a16384"), 32368);
    // The large ones after it, in reverse declaration order.
    assert_eq!(static_at(&p, "a16385"), 48752);
    assert_eq!(static_at(&p, "a16400"), 48752 + 16386);
    assert_eq!(large_from(&p), Some(48752));
}

/// The compiler of 1988-05-11 (/com/lst; Reported by ../source) keeps a
/// 20000-byte static in the first class (lev_stats at +0x50) and places a
/// 40000-byte one after the classes (avg at +0x571C): `--compiler-date`
/// before 1988-08-16 takes more than 32767 bytes as large.  Between lst's
/// and pst's dates, a size between pst's 16400 and lst's 20000 is not
/// settled (a best-effort warning).
#[test]
fn large_static_threshold_before_august_1988() {
    let src = "program p;
var
  avg: array[1..40000] of char;
  lev_stats: array[1..20000] of char;
  tot: array[1..40] of char;
begin end.
";
    let opts = |date| crate::Options {
        size_class_layout: true,
        compiler_date: Some(date),
        ..crate::Options::default()
    };
    let was = dpc_syntax::diag::set_strict(false);
    let p = analyze_src_with(src, &M68kAbi, &opts(19880511)).unwrap();
    let early = dpc_syntax::diag::take_best_effort();
    let q = analyze_src_with(src, &M68kAbi, &opts(19881011)).unwrap();
    let between = dpc_syntax::diag::take_best_effort();
    let r = analyze_src_with(src, &M68kAbi, &opts(19890907)).unwrap();
    let late = dpc_syntax::diag::take_best_effort();
    dpc_syntax::diag::set_strict(was);
    assert!(early.is_empty() && late.is_empty(), "{early:#?} {late:#?}");
    assert!(
        between
            .iter()
            .any(|w| w.message.contains("a static of 20000 bytes")),
        "{between:#?}"
    );
    assert_eq!(static_at(&p, "tot"), 0);
    assert_eq!(static_at(&p, "lev_stats"), 40);
    assert_eq!(static_at(&p, "avg"), 20040);
    assert_eq!(large_from(&p), Some(20040));
    // From 1988-08-16 on, pst's rule: both after the classes, in reverse
    // declaration order.
    for s in [&q, &r] {
        assert_eq!(static_at(s, "lev_stats"), 40);
        assert_eq!(static_at(s, "avg"), 20040);
        assert_eq!(large_from(s), Some(40));
    }
}

/// The v2057 compiler (`--compiler-revision=v2057`; Reported by ../source:
/// /com/send_alarm, linked 1989-04-05) places a 16000-byte static after the
/// classes, where the date's rule keeps it in the first class; a
/// 5200-byte one stays (/com/ctnode, v2057).
#[test]
fn large_static_threshold_of_v2057() {
    let src = "program p;
var
  lists: array[1..16000] of char;
  names: array[1..5200] of char;
  tot: array[1..40] of char;
begin end.
";
    let opts = |rev: Option<&str>| crate::Options {
        size_class_layout: true,
        compiler_date: Some(19890405),
        compiler_revision: rev.map(String::from),
        ..crate::Options::default()
    };
    let v = analyze_src_with(src, &M68kAbi, &opts(Some("v2057"))).unwrap();
    let d = analyze_src_with(src, &M68kAbi, &opts(None)).unwrap();
    // v2057: lists after the classes; names in the first class.
    assert_eq!(large_from(&v), Some(static_at(&v, "lists")));
    assert!(static_at(&v, "names") < static_at(&v, "lists"));
    // The date's rule: both in the first class.
    assert_eq!(large_from(&d), None);
}

/// In a frame, a word array of 10 bytes stays in the first class
/// (Reported by ../source: /com/cmf initialize_fd's `name_lens:
/// array[1..5] of integer` at -0x20, between `names` and `tm`, both of the
/// first class); only one of exactly 8 bytes takes the 4..7 class (help's
/// `connv`, `word_arrays_in_frames_take_the_4_to_7_class`).
#[test]
fn ten_byte_word_array_in_a_frame_stays_first_class() {
    let p = compile(
        "program p;
type uid_t = record high, low: integer32; end;
procedure q;
var names: array[1..16] of char; name_lens: array[1..5] of integer; tm: uid_t;
  n: integer32;
begin end;
begin end.
",
        true,
    );
    // Reverse declaration order in the first class: tm, name_lens, names.
    assert_eq!(frame_at(&p, "q", "tm"), -16);
    assert_eq!(frame_at(&p, "q", "name_lens"), -32);
    assert_eq!(frame_at(&p, "q", "names"), -48);
    assert_eq!(frame_at(&p, "q", "n"), -52);
}

/// A 4-byte record word-aligned by its own `[aligned(1)]`, with a longword
/// at 0, stays at a multiple of 4 in a frame and among statics (Reported by
/// ../source: the kernel's MEM_$ECCC_LOG local `csr` of type mem_$ecc_csr_t
/// at -12 in the SAU4 image), without the option too.
#[test]
fn an_aligned_1_longword_record_stays_on_4() {
    let src = "module m;
type c = [aligned(1)] record case integer of
    1: (all: integer32); 2: (f: integer; l: integer); end;
var w: integer; s: c;
procedure p;
var w2: integer; csr: c;
begin end;
";
    let p = compile(src, false);
    assert_eq!(static_at(&p, "s"), 4);
    assert_eq!(frame_at(&p, "p", "csr"), -8);
}

/// A routine's statics go after the unit's classes, in declaration order
/// across the unit, each at its own alignment (Reported by ../source:
/// /com/send_alarm, v2057, is_node_data's node_data_prefix (10 bytes) at
/// +0x4E46, 2 mod 8, then name_this_process's delay; prf's strings,
/// 8.7(127); /com/wbak's write_tree statics ascending fit too).
#[test]
fn routine_statics_after_the_unit_in_declaration_order() {
    let src = "module m;
var a: array[1..8] of integer;
procedure p;
var w: static integer; s: static array[1..256] of char;
begin end;
";
    let was = dpc_syntax::diag::set_strict(false);
    let p = compile(src, true);
    let _ = dpc_syntax::diag::take_best_effort();
    dpc_syntax::diag::set_strict(was);
    assert_eq!(static_at(&p, "a"), 0);
    assert_eq!(static_at_owned(&p, "w"), 0x10);
    assert_eq!(static_at_owned(&p, "s"), 0x12);
}

/// The pointer slots of locals too large for the frame come after the
/// size classes, in declaration order (Reported by ../source: SR10.2
/// /com/ld list_dir, PRISM 8.7(226), the slots at -0x4D2 and -0x4D6
/// after the byte class).
#[test]
fn out_of_frame_slots_after_the_classes() {
    let was = dpc_syntax::diag::set_strict(false);
    let p = compile(
        "program p;
procedure q;
var a: array[1..30000] of integer; b: boolean; c: integer32;
    d: array[1..20000] of integer;
begin a[1] := 1; b := true; c := 2; d[2] := 3; end;
begin q; end.
",
        true,
    );
    let _ = dpc_syntax::diag::take_best_effort();
    dpc_syntax::diag::set_strict(was);
    let r = p.routines.iter().find(|r| r.name == "q").unwrap();
    let slot = |name: &str| {
        let v = r.frame_vars.iter().map(|&v| p.var(v)).find(|v| v.name == name).unwrap();
        match v.storage {
            Storage::OutOfFrame { slot } => slot,
            ref s => panic!("{name}: {s:?}"),
        }
    };
    let lowest = frame_at(&p, "q", "b").min(frame_at(&p, "q", "c"));
    assert!(slot("a") < lowest, "a's slot {} below the classes {lowest}", slot("a"));
    assert_eq!(slot("d"), slot("a") - 4);
}

/// A module's routine statics start on 8, a program's right after the
/// classes (Reported by ../source: modules itestm hex at +0x3530 after
/// +0x352A, backup ltext9 at +0x4C28 after +0x4C26; programs send_alarm
/// +0x4E46, prf +0x1A64 at the classes' end).
#[test]
fn routine_statics_start_on_8_in_a_module() {
    let decls = "var a: array[1..5] of integer;
procedure p;
var s: static array[1..10] of char;
begin end;
";
    let was = dpc_syntax::diag::set_strict(false);
    let m = compile(&format!("module m;\n{decls}"), true);
    let p = compile(&format!("program q;\n{decls}begin end.\n"), true);
    let _ = dpc_syntax::diag::take_best_effort();
    dpc_syntax::diag::set_strict(was);
    assert_eq!(static_at(&m, "a"), 0);
    assert_eq!(static_at_owned(&m, "s"), 0x10);
    assert_eq!(static_at_owned(&p, "s"), 0x0A);
}

/// `--size-class-frames`: the kernel's frames, by size alone, each class's
/// locals in reverse declaration order, then the value copies, last
/// parameter first; statics stay in declaration order (bead
/// domain-pascal-g1jug; VOLX_$MOUNT: `pv_idx` -50, the word copies -52 to
/// -58, the boolean local -60, the boolean copies -62 and -64).
#[test]
fn frames_alone() {
    let src = "module m;
type clock_t = record high: integer32; low: integer; end;
var s1: boolean; s2: integer32;
procedure p(dev: integer; force: boolean; bus: integer); 
var b1: boolean; w1: integer; l1: integer32; a: array [1..4] of integer;
    c: clock_t; w2: integer; b2: boolean;
begin end;
";
    let opts = crate::Options {
        size_class_frames: true,
        ..crate::Options::default()
    };
    let p = analyze_src_with(src, &M68kAbi, &opts).unwrap_or_else(|e| panic!("{e:#?}"));
    let at = |n: &str| frame_at(&p, "p", n);
    assert_eq!(
        [at("a"), at("c"), at("l1"), at("w2"), at("w1"), at("b2"), at("b1")],
        [-8, -16, -20, -22, -24, -30, -32]
    );
    let r = p.routines.iter().find(|r| r.name == "p").unwrap();
    let copies: Vec<_> = r.params.iter().map(|p| p.copy_offset).collect();
    assert_eq!(copies, [Some(-28), Some(-34), Some(-26)]);
    assert_eq!((static_at(&p, "s1"), static_at(&p, "s2")), (0, 4));
}
