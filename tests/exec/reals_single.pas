{ Execution test (bead domain-pascal-m1i5): single precision real
  arithmetic in the forms of the SR10.2 /com Pascal programs
  (codegen-patterns 8.9): linteger operands converted unsigned
  (`sfltu32_v`), with a product computed by M$ARITH before the pushes;
  an integer quotient in single; variables by value (`_v` words), the
  sequence entered at fpp_$eslv/fpp_$esla; a computed right operand with
  a variable left one (`srsub_v`, `srdiv_v`, `sadd_v`); two computed
  operands through a temporary; functions' results stored into
  temporaries before the sequence; a single function result through its
  frame home; `sqrt`; compares against 0.0 by `stest` (the condition codes
  branched on); compares by `scmp`; a loop whose counters live across the
  calls (D2-D5 written by the interpreter); double := single and single
  := double; a constant loaded first (fpp_$eslc) and as a reversed
  operand.  The last three kinds, the 16-bit conversions and `scmp` are
  best effort (not seen in /com).

  call: REALS_SINGLE_$RUN w:7
  expect:
    42857
    90000
    90049
    -1714
    1275
    -13
    100
    200
    3257
    1
    0
    1
    0
    1
    0
    1
    1
    0
    1
    0
    28
    56
    15
    15
    -1
    -11
    301
}
module reals_single;
%include 'exec.ins.pas';

type
  linteger = 0..2147483647;

var
  s, t, u: real;
  d: double;
  cur: array[1..4] of real;
  ln1, ln2: linteger;
  i32: integer32;

function float(n: integer32): real;
begin
  float := n;
end;

function half(x: real): real;
begin
  half := x / 2.0;
end;

procedure reals_single_$run(n: integer); options(val_param);
var
  k, j: integer;
  acc: integer32;
  sum: real;
begin
  ln1 := 300;
  ln2 := 7;
  s := ln1 / ln2;
  exec_$logv_l(round(s * 1000.0));
  s := ln1 * ln1;
  exec_$logv_l(round(s));
  s := s + ln2 * ln2;
  exec_$logv_l(round(s));
  i32 := -12;
  s := float(i32) * 100.0 / float(n);
  exec_$logv_l(round(s * 10.0));
  t := 3.0;
  u := 4.0;
  s := t * u + t / u;
  exec_$logv_l(round(s * 100.0));
  s := t - u * u;
  exec_$logv_l(round(s));
  s := u / (t + 1.0);
  exec_$logv_l(round(s * 100.0));
  s := (t + 1.0) / (u - 2.0);
  exec_$logv_l(round(s * 100.0));
  cur[1] := 1.5;
  cur[2] := sqrt((t * 30.0 - n * cur[1] * cur[1]) / n);
  exec_$logv_l(round(cur[2] * 1000.0));
  if cur[1] > 0.0 then exec_$logv_w(1) else exec_$logv_w(0);
  s := -2.0;
  if s > 0.0 then exec_$logv_w(1) else exec_$logv_w(0);
  if s < 0.0 then exec_$logv_w(1) else exec_$logv_w(0);
  if s >= 0.0 then exec_$logv_w(1) else exec_$logv_w(0);
  s := 0.0;
  if s = 0.0 then exec_$logv_w(1) else exec_$logv_w(0);
  if s <> 0.0 then exec_$logv_w(1) else exec_$logv_w(0);
  if 0.0 < t then exec_$logv_w(1) else exec_$logv_w(0);
  if t < u then exec_$logv_w(1) else exec_$logv_w(0);
  if u < t then exec_$logv_w(1) else exec_$logv_w(0);
  if t = 3.0 then exec_$logv_w(1) else exec_$logv_w(0);
  if (t + u) > (u * 2.0) then exec_$logv_w(1) else exec_$logv_w(0);
  acc := 0;
  sum := 0.0;
  for k := 1 to n do begin
    j := k * 2;
    sum := sum + k;
    acc := acc + j;
  end;
  exec_$logv_l(round(sum));
  exec_$logv_l(acc);
  s := half(t);
  exec_$logv_l(round(s * 10.0));
  d := s;
  s := d;
  exec_$logv_l(round(s * 10.0));
  s := 2.0 - t;
  exec_$logv_l(round(s));
  s := 1.0 - t * u;
  exec_$logv_l(round(s));
  s := ln1 + 1;
  exec_$logv_l(round(s));
end;
