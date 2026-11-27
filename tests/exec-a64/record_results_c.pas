{ aarch64 execution test (owner, 2026-11-27: Apple's arm64 ABI,
  docs/aarch64.md "Record results"): record function results as C
  returns them, so that Pascal and C call each other: 16 bytes or less
  in x0/x1 (6 and 12 bytes), a homogeneous floating point aggregate in
  v0-v3 (two doubles, three singles), anything larger (20 bytes) in
  memory at the address passed in x8.  Pascal calls C functions
  directly and through pointers C hands it; C calls Pascal functions
  through pointers; Pascal calls Pascal directly and through a pointer.
  `s9' takes nine integer arguments, the ninth on the stack, beside its
  result's address in x8.

  call: RR_$RUN
  expect:
    7 8 9
    5 10 15
    3 13 23 33 43
    1.250 2.500
    0.50 1.50 2.50
    7 -7 21
    5 -5 15
    3 4 5 6 7
    1.250 0.625
    0.50 0.25 0.12
    3 7 11 15 900
    c: 7 -7 21
    c: 5 -5 15
    c: 3 4 5 6 7
    c: 1.250 0.625
    c: 0.50 0.25 0.12
    c: 3 7 11 15 900
    4 8 12
    6 16 26 36 46
    0.750 1.500
    9 10 11 12 13
    3 7 11 15 900
}
module rr;

type
  rec6 = record a, b, c: integer; end;
  rec12 = record a, b, c: integer32; end;
  rec20 = record a, b, c, d, e: integer32; end;
  dpair = record x, y: double; end;
  ftrip = record a, b, c: real; end;
  mk6_t = ^function (n: integer32): rec6; options(val_param);
  mk12_t = ^function (n: integer32): rec12; options(val_param);
  mk20_t = ^function (n: integer32): rec20; options(val_param);
  mkpair_t = ^function (x: double): dpair; options(val_param);
  mktrip_t = ^function (x: real): ftrip; options(val_param);
  sum9_t = ^function (a, b, c, d, e, f, g, h, i: integer32): rec20; options(val_param);

function exec_$mk6(n: integer32): rec6; options(val_param); extern;
function exec_$mk12(n: integer32): rec12; options(val_param); extern;
function exec_$mk20(n: integer32): rec20; options(val_param); extern;
function exec_$mkpair(x: double): dpair; options(val_param); extern;
function exec_$mktrip(x: real): ftrip; options(val_param); extern;
procedure exec_$call_mks(f6: mk6_t; f12: mk12_t; f20: mk20_t; fp: mkpair_t; ft: mktrip_t;
                         s9: sum9_t); options(val_param); extern;
function exec_$ptr_mk12: mk12_t; extern;
function exec_$ptr_mk20: mk20_t; extern;
function exec_$ptr_mkpair: mkpair_t; extern;

function p6(n: integer32): rec6; options(val_param);
var r: rec6;
begin
  r.a := n; r.b := -n; r.c := n * 3;
  p6 := r;
end;

function p12(n: integer32): rec12; options(val_param);
var r: rec12;
begin
  r.a := n; r.b := -n; r.c := n * 3;
  p12 := r;
end;

function p20(n: integer32): rec20; options(val_param);
var r: rec20;
begin
  r.a := n; r.b := n + 1; r.c := n + 2; r.d := n + 3; r.e := n + 4;
  p20 := r;
end;

function ppair(x: double): dpair; options(val_param);
var r: dpair;
begin
  r.x := x; r.y := x / 2.0;
  ppair := r;
end;

function ptrip(x: real): ftrip; options(val_param);
var r: ftrip;
begin
  r.a := x; r.b := x / 2.0; r.c := x / 4.0;
  ptrip := r;
end;

function s9(a, b, c, d, e, f, g, h, i: integer32): rec20; options(val_param);
var r: rec20;
begin
  r.a := a + b; r.b := c + d; r.c := e + f; r.d := g + h; r.e := i * 100;
  s9 := r;
end;

procedure rr_$run;
var
  x6: rec6;
  x12: rec12;
  x20: rec20;
  xp: dpair;
  xt: ftrip;
  g12: mk12_t;
  g20: mk20_t;
  gp: mkpair_t;
  g9: sum9_t;
begin
  { Pascal calls C. }
  x6 := exec_$mk6(7);
  writeln(x6.a:1, ' ', x6.b:1, ' ', x6.c:1);
  x12 := exec_$mk12(5);
  writeln(x12.a:1, ' ', x12.b:1, ' ', x12.c:1);
  x20 := exec_$mk20(3);
  writeln(x20.a:1, ' ', x20.b:1, ' ', x20.c:1, ' ', x20.d:1, ' ', x20.e:1);
  xp := exec_$mkpair(1.25);
  writeln(xp.x:1:3, ' ', xp.y:1:3);
  xt := exec_$mktrip(0.5);
  writeln(xt.a:1:2, ' ', xt.b:1:2, ' ', xt.c:1:2);
  { Pascal calls Pascal. }
  x6 := p6(7);
  writeln(x6.a:1, ' ', x6.b:1, ' ', x6.c:1);
  x12 := p12(5);
  writeln(x12.a:1, ' ', x12.b:1, ' ', x12.c:1);
  x20 := p20(3);
  writeln(x20.a:1, ' ', x20.b:1, ' ', x20.c:1, ' ', x20.d:1, ' ', x20.e:1);
  xp := ppair(1.25);
  writeln(xp.x:1:3, ' ', xp.y:1:3);
  xt := ptrip(0.5);
  writeln(xt.a:1:2, ' ', xt.b:1:2, ' ', xt.c:1:2);
  x20 := s9(1, 2, 3, 4, 5, 6, 7, 8, 9);
  writeln(x20.a:1, ' ', x20.b:1, ' ', x20.c:1, ' ', x20.d:1, ' ', x20.e:1);
  { C calls Pascal through pointers. }
  exec_$call_mks(addr(p6), addr(p12), addr(p20), addr(ppair), addr(ptrip), addr(s9));
  { Pascal calls C through pointers. }
  g12 := exec_$ptr_mk12;
  x12 := g12^(4);
  writeln(x12.a:1, ' ', x12.b:1, ' ', x12.c:1);
  g20 := exec_$ptr_mk20;
  x20 := g20^(6);
  writeln(x20.a:1, ' ', x20.b:1, ' ', x20.c:1, ' ', x20.d:1, ' ', x20.e:1);
  gp := exec_$ptr_mkpair;
  xp := gp^(0.75);
  writeln(xp.x:1:3, ' ', xp.y:1:3);
  { Pascal calls Pascal through pointers. }
  g20 := addr(p20);
  x20 := g20^(9);
  writeln(x20.a:1, ' ', x20.b:1, ' ', x20.c:1, ' ', x20.d:1, ' ', x20.e:1);
  g9 := addr(s9);
  x20 := g9^(1, 2, 3, 4, 5, 6, 7, 8, 9);
  writeln(x20.a:1, ' ', x20.b:1, ' ', x20.c:1, ' ', x20.d:1, ' ', x20.e:1);
end;
