{ Execution test: `--size-class-layout` (codegen-patterns 2, "Size-class
  layout"; SR10.2 /com/siotf and /com/siorf).  The unit's statics and its
  routines' locals are laid out by size class, each class in reverse
  declaration order; every object keeps its own bytes: each is filled,
  the others are filled after it, and each is read back.

  - sc_$locals: locals of every class (an 8-byte record, a 9-byte array,
    longwords, a 6-byte clock, words, booleans and a char), a value
    parameter's 8-byte copy and the function result variable, a nested
    routine filling some of them through the static link;
  - sc_$run: statics of every class, one with an initial value (laid out
    where declared) and one `define`d after its `extern` declaration.

  dpc: --size-class-layout
  warns: a static with an initial value under --size-class-layout
  call: SC_$RUN
  expect:
    11
    12
    13
    14
    true
    false
    66
    mem 21 22 23 24 25 26 27 28 29
    100
    -8
    7
    1
    2
    3
    4
    5
    6
    7
    true
    false
    90
    mem 01 02 03 04 05 06 07 08 09
    43
}
module size_class_layout;
%include 'exec.ins.pas';
type
  uid_$t = record high, low: integer32; end;
  clock_t = record high: integer32; low: integer; end;
  b9 = array[1..9] of char;
var
  gflag: boolean;
  gw: integer;
  gl: integer32;
  gname: b9;
  gu: uid_$t;
  gclock: clock_t;
  gcount: integer := 100;
  gc: char;
  gshared: extern integer32;
  gdone: boolean;

define
  gshared;

function sc_$locals(u: uid_$t; n: integer32): integer32;
var
  c: char;
  w1, w2: integer;
  b1: boolean;
  name: b9;
  l1: integer32;
  clk: clock_t;
  b2: boolean;
  v: uid_$t;

  procedure sc_$fill;
  var i: integer;
  begin
    for i := 1 to 9 do name[i] := chr(i);
    clk.high := 5;
    clk.low := 6;
  end;

begin
  v.high := u.high;
  v.low := u.low + 1;
  l1 := n;
  w1 := 4;
  b1 := true;
  b2 := false;
  c := 'Z';
  sc_$fill;
  w2 := 7;
  u.high := -1;
  exec_$log_l(v.high);
  exec_$log_l(v.low);
  exec_$log_l(l1);
  exec_$log_w(w1);
  exec_$log_l(clk.high);
  exec_$log_w(clk.low);
  exec_$log_w(w2);
  exec_$log_bool(b1);
  exec_$log_bool(b2);
  exec_$log_c(c);
  exec_$log_mem(name, 9);
  sc_$locals := l1 + w1 + w2 + 30;
end;

procedure sc_$run;
var
  i: integer;
begin
  gl := 11;
  gu.high := 12;
  gu.low := 13;
  gw := 14;
  gflag := true;
  gdone := false;
  gc := 'B';
  for i := 1 to 9 do gname[i] := chr(i + 16#20);
  gshared := -8;
  gclock.high := 7;
  gclock.low := 2;
  exec_$log_l(gl);
  exec_$log_l(gu.high);
  exec_$log_l(gu.low);
  exec_$log_w(gw);
  exec_$log_bool(gflag);
  exec_$log_bool(gdone);
  exec_$log_c(gc);
  exec_$log_mem(gname, 9);
  exec_$log_w(gcount);
  exec_$log_l(gshared);
  exec_$log_l(gclock.high);
  gu.high := 1;
  gu.low := 1;
  exec_$log_l(sc_$locals(gu, 3) - gu.high);
end;
