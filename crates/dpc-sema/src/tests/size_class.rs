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
  time_$clock_t = record high: integer32; low: integer; end;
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
  time_$clock_t = record high: integer32; low: integer; end;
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
    assert_eq!(static_at(&p, "time"), 0x230);
    assert_eq!(static_at(&p, "hostptr"), 0x244);
}

/// Statics with an initial value are allocated where declared (ahead of
/// the sorted ones: /com/uctnode's edns.msg1, `last_id` +0x00 and
/// `template` +0x08, does not follow the classes; not settled, a
/// best-effort warning), still 8-aligned at 8 bytes and more.  Overlay
/// sections keep their declaration order.
#[test]
fn initialized_and_overlay_statics_keep_declaration_order() {
    let src = "module m;
type t14 = record a, b, c: integer32; d: integer; end;
var
  late: boolean;
  last_id: integer := 100;
  template: t14 := [a := 1, b := 2, c := 3, d := 4];
  big: t14;
var (shared)
  s1: boolean;
  s2: t14;
";
    let was = dpc_syntax::diag::set_strict(false);
    let p = compile(src, true);
    let warned = dpc_syntax::diag::take_best_effort();
    dpc_syntax::diag::set_strict(was);
    assert!(
        warned.iter().any(|w| w
            .message
            .contains("a static with an initial value under --size-class-layout")),
        "{warned:#?}"
    );
    assert_eq!(static_at(&p, "last_id"), 0x00);
    assert_eq!(static_at(&p, "template"), 0x08);
    assert_eq!(static_at(&p, "big"), 0x18);
    assert_eq!(static_at(&p, "late"), 0x26);
    assert_eq!(static_at(&p, "s1"), 0x00);
    assert_eq!(static_at(&p, "s2"), 0x04);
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
type clock = record high: integer32; low: integer; end;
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
