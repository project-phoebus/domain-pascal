{ aarch64 execution test (owner, 2026-11-27: Apple's arm64 ABI,
  docs/aarch64.md "Records by value"): records passed by value under
  c_param (ref 5.5.12, p. 5-21: "pass all record data types by value",
  for "Any Pascal procedure that calls or is called by a C program") as
  C passes structs: 16 bytes or less in x registers (6 and 12 bytes), a
  homogeneous floating point aggregate in v registers (two doubles,
  three singles), a larger record (20 bytes) by reference to the
  caller's copy, which the callee may change.  `spill' runs out of
  registers: its 12-byte record needs two x registers when one is left,
  so it and the integer after it go on the stack; its pair of doubles
  needs two v registers when one is left, so it and the double after it
  go on the stack.  Pascal calls C, Pascal calls Pascal, C calls Pascal
  through pointers (a routine pointer type takes no `c_param', so C gets
  them as `univ_ptr's).

  call: RA_$RUN
  expect:
    c: 1 2 3 | 4 5 6 | 7 8 9 10 11 | 0.500 1.500 | 2.25 3.25 4.25 | 12
    25 7
    p: 1 2 3 | 4 5 6 | 7 8 9 10 11 | 0.500 1.500 | 2.25 3.25 4.25 | 12
    25 7
    p: 1 2 3 | 4 5 6 | 7 8 9 10 11 | 0.500 1.500 | 2.25 3.25 4.25 | 12
    c: => 25, c.a 7
    c: 1 2 3 4 5 6 7 | 31 32 33 | 8
    c: 1.0 2.0 3.0 4.0 5.0 6.0 7.0 | 0.25 0.75 | 0.125
    41.875
    p: 1 2 3 4 5 6 7 | 31 32 33 | 8
    p: 1.0 2.0 3.0 4.0 5.0 6.0 7.0 | 0.25 0.75 | 0.125
    41.875
    p: 1 2 3 4 5 6 7 | 31 32 33 | 8
    p: 1.0 2.0 3.0 4.0 5.0 6.0 7.0 | 0.25 0.75 | 0.125
    c: => 41.875
}
module ra;

type
  rec6 = record a, b, c: integer; end;
  rec12 = record a, b, c: integer32; end;
  rec20 = record a, b, c, d, e: integer32; end;
  dpair = record x, y: double; end;
  ftrip = record a, b, c: real; end;

function exec_$take_recs(a: rec6; b: rec12; c: rec20; d: dpair; e: ftrip;
                         tail: integer32): integer32; options(c_param, extern);
procedure exec_$call_take(f: univ_ptr); options(c_param, extern);
function exec_$spill_recs(a, b, c, d, e, f, g: integer32; r: rec12; h: integer32;
                          x1, x2, x3, x4, x5, x6, x7: double; p: dpair;
                          y: double): double; options(c_param, extern);
procedure exec_$call_spill(f: univ_ptr); options(c_param, extern);

function ptake(a: rec6; b: rec12; c: rec20; d: dpair; e: ftrip;
               tail: integer32): integer32; options(c_param);
begin
  writeln('p: ', a.a:1, ' ', a.b:1, ' ', a.c:1, ' | ', b.a:1, ' ', b.b:1, ' ', b.c:1, ' | ',
          c.a:1, ' ', c.b:1, ' ', c.c:1, ' ', c.d:1, ' ', c.e:1, ' | ', d.x:1:3, ' ', d.y:1:3,
          ' | ', e.a:1:2, ' ', e.b:1:2, ' ', e.c:1:2, ' | ', tail:1);
  ptake := a.a + b.a + c.b + tail;
  c.a := 999;
end;

function pspill(a, b, c, d, e, f, g: integer32; r: rec12; h: integer32;
                x1, x2, x3, x4, x5, x6, x7: double; p: dpair;
                y: double): double; options(c_param);
begin
  writeln('p: ', a:1, ' ', b:1, ' ', c:1, ' ', d:1, ' ', e:1, ' ', f:1, ' ', g:1, ' | ',
          r.a:1, ' ', r.b:1, ' ', r.c:1, ' | ', h:1);
  writeln('p: ', x1:1:1, ' ', x2:1:1, ' ', x3:1:1, ' ', x4:1:1, ' ', x5:1:1, ' ', x6:1:1, ' ',
          x7:1:1, ' | ', p.x:1:2, ' ', p.y:1:2, ' | ', y:1:3);
  pspill := r.c + h + p.y + y;
end;

procedure ra_$run;
var
  x6: rec6;
  x12: rec12;
  x20: rec20;
  xp: dpair;
  xt: ftrip;
  r: integer32;
begin
  x6.a := 1; x6.b := 2; x6.c := 3;
  x12.a := 4; x12.b := 5; x12.c := 6;
  x20.a := 7; x20.b := 8; x20.c := 9; x20.d := 10; x20.e := 11;
  xp.x := 0.5; xp.y := 1.5;
  xt.a := 2.25; xt.b := 3.25; xt.c := 4.25;
  r := exec_$take_recs(x6, x12, x20, xp, xt, 12);
  writeln(r:1, ' ', x20.a:1);
  r := ptake(x6, x12, x20, xp, xt, 12);
  writeln(r:1, ' ', x20.a:1);
  exec_$call_take(addr(ptake));
  x12.a := 31; x12.b := 32; x12.c := 33;
  xp.x := 0.25; xp.y := 0.75;
  writeln(exec_$spill_recs(1, 2, 3, 4, 5, 6, 7, x12, 8, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0,
                           xp, 0.125):1:3);
  writeln(pspill(1, 2, 3, 4, 5, 6, 7, x12, 8, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0,
                 xp, 0.125):1:3);
  exec_$call_spill(addr(pspill));
end;
