{ aarch64 execution test (docs/aarch64.md, "aarch64_be-apollo-domainos";
  bead domain-pascal-3qnf): the C calling convention's arguments without
  the run time, so that it also runs under the SAU 31 PROM: reals in v
  registers among integers, nine integers (the ninth on the stack), alone
  and beside a record result's address, and records by value under
  c_param in registers, by reference and on the stack.  Pascal calls C,
  Pascal calls Pascal, C calls Pascal.  The run-time tests of the same
  are many_args, record_args_c and record_results_c.

  call: AA_$RUN
  expect:
    1754000
    1754000
    1754000
    9036
    9036
    3
    7
    11
    15
    900
    c: 1 2 3 | 4 5 6 | 7 8 9 10 11 | 0.500 1.500 | 2.25 3.25 4.25 | 12
    25
    7
    25
    7
    c: => 25, c.a 7
    c: 1 2 3 4 5 6 7 | 31 32 33 | 8
    c: 1.0 2.0 3.0 4.0 5.0 6.0 7.0 | 0.25 0.75 | 0.125
    41875
    41875
    c: => 41.875
}
module aa;
%include 'exec.ins.pas';

type
  rec6 = record a, b, c: integer; end;
  rec12 = record a, b, c: integer32; end;
  rec20 = record a, b, c, d, e: integer32; end;
  dpair = record x, y: double; end;
  ftrip = record a, b, c: real; end;
  many_t = ^function (a, b, c, d, e, f, g, h: integer32; x: double; y: real;
                      z: double): double; options(val_param);

function exec_$many(a, b, c, d, e, f, g, h: integer32; x: double; y: real;
                    z: double): double; options(val_param); extern;
function exec_$nine(a, b, c, d, e, f, g, h, i: integer32): integer32; options(val_param); extern;
function exec_$take_recs(a: rec6; b: rec12; c: rec20; d: dpair; e: ftrip;
                         tail: integer32): integer32; options(c_param, extern);
procedure exec_$call_take(f: univ_ptr); options(c_param, extern);
function exec_$spill_recs(a, b, c, d, e, f, g: integer32; r: rec12; h: integer32;
                          x1, x2, x3, x4, x5, x6, x7: double; p: dpair;
                          y: double): double; options(c_param, extern);
procedure exec_$call_spill(f: univ_ptr); options(c_param, extern);

function pmany(a, b, c, d, e, f, g, h: integer32; x: double; y: real;
               z: double): double; options(val_param);
begin
  pmany := a + 2 * b + 3 * c + 4 * d + 5 * e + 6 * f + 7 * g + 8 * h + x * 100.0 + y * 1000.0
           + z * 10000.0;
end;

function pnine(a, b, c, d, e, f, g, h, i: integer32): integer32; options(val_param);
begin
  pnine := a + b + c + d + e + f + g + h + i * 1000;
end;

function psum(a, b, c, d, e, f, g, h, i: integer32): rec20; options(val_param);
var r: rec20;
begin
  r.a := a + b; r.b := c + d; r.c := e + f; r.d := g + h; r.e := i * 100;
  psum := r;
end;

function ptake(a: rec6; b: rec12; c: rec20; d: dpair; e: ftrip;
               tail: integer32): integer32; options(c_param);
begin
  ptake := a.a + b.a + c.b + tail + trunc(d.y - 1.5) + trunc(e.c - 4.25) + (a.c - 3) + (b.c - 6);
  c.a := 999;
end;

function pspill(a, b, c, d, e, f, g: integer32; r: rec12; h: integer32;
                x1, x2, x3, x4, x5, x6, x7: double; p: dpair;
                y: double): double; options(c_param);
begin
  pspill := r.c + h + p.y + y + (r.a - 31) + (g - 7) + (x7 - 7.0) + (p.x - 0.25);
end;

procedure show(x: double); options(val_param);
begin
  exec_$logv_l(trunc(x * 1000.0));
end;

procedure aa_$run;
var
  m: many_t;
  x6: rec6;
  x12: rec12;
  x20: rec20;
  xp: dpair;
  xt: ftrip;
  r: integer32;
begin
  show(exec_$many(1, 2, 3, 4, 5, 6, 7, 8, 0.5, 0.25, 0.125));
  show(pmany(1, 2, 3, 4, 5, 6, 7, 8, 0.5, 0.25, 0.125));
  m := addr(pmany);
  show(m^(1, 2, 3, 4, 5, 6, 7, 8, 0.5, 0.25, 0.125));
  exec_$logv_l(exec_$nine(1, 2, 3, 4, 5, 6, 7, 8, 9));
  exec_$logv_l(pnine(1, 2, 3, 4, 5, 6, 7, 8, 9));
  x20 := psum(1, 2, 3, 4, 5, 6, 7, 8, 9);
  exec_$logv_l(x20.a);
  exec_$logv_l(x20.b);
  exec_$logv_l(x20.c);
  exec_$logv_l(x20.d);
  exec_$logv_l(x20.e);
  x6.a := 1; x6.b := 2; x6.c := 3;
  x12.a := 4; x12.b := 5; x12.c := 6;
  x20.a := 7; x20.b := 8; x20.c := 9; x20.d := 10; x20.e := 11;
  xp.x := 0.5; xp.y := 1.5;
  xt.a := 2.25; xt.b := 3.25; xt.c := 4.25;
  r := exec_$take_recs(x6, x12, x20, xp, xt, 12);
  exec_$logv_l(r);
  exec_$logv_l(x20.a);
  r := ptake(x6, x12, x20, xp, xt, 12);
  exec_$logv_l(r);
  exec_$logv_l(x20.a);
  exec_$call_take(addr(ptake));
  x12.a := 31; x12.b := 32; x12.c := 33;
  xp.x := 0.25; xp.y := 0.75;
  show(exec_$spill_recs(1, 2, 3, 4, 5, 6, 7, x12, 8, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0,
                        xp, 0.125));
  show(pspill(1, 2, 3, 4, 5, 6, 7, x12, 8, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0,
              xp, 0.125));
  exec_$call_spill(addr(pspill));
end;
