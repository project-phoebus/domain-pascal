{ Execution test (bead domain-pascal-0y0q1): constant ranges added to a set
  of 0..127, whole longwords and parts of them, and to a set of 0..79,
  whose first word is no whole longword; the members beside the range stay
  as they were, and the words around the sets too
  (/usr/apollo/bin/kbm 0x8762).
  dpc: --compiler-revision=8.7.127

  call: LSR_$RUN
  expect:
    65
    1
    64
    127
    97
    3
    125
    40
    2
    79
    64
    0
    127
    4660
    4660
}
module lsr;
%include 'exec.ins.pas';

type
  s16 = set of 0..127;
  s10 = set of 0..79;

var
  g1: integer := 16#1234;
  a: s16;
  g2: integer := 16#1234;
  b: s10;

procedure show(in x: s16); internal;
var
  i, n, lo, hi: integer;
begin
  n := 0;
  lo := -1;
  hi := -1;
  for i := 0 to 127 do
    if i in x then begin
      n := n + 1;
      if lo < 0 then lo := i;
      hi := i;
    end;
  exec_$logv_l(n);
  exec_$logv_l(lo);
  exec_$logv_l(hi);
end;

procedure lsr_$run;
var
  i, n, lo, hi: integer;
  c: s16;
begin
  a := [1];
  a := a + [64..127];
  n := 0;
  for i := 0 to 127 do if i in a then n := n + 1;
  exec_$logv_l(n);
  if 1 in a then exec_$logv_l(1);
  for i := 127 downto 2 do if i in a then lo := i;
  exec_$logv_l(lo);
  if 127 in a then exec_$logv_l(127);
  c := [3];
  c := [30..125] + c;
  show(c);
  b := [2];
  b := b + [41..79];
  n := 0;
  hi := 0;
  for i := 0 to 79 do if i in b then begin n := n + 1; hi := i; end;
  exec_$logv_l(n);
  if 2 in b then exec_$logv_l(2);
  exec_$logv_l(hi);
  a := [];
  a := a + [0..31, 96..127];
  show(a);
  exec_$logv_l(g1);
  exec_$logv_l(g2);
end;
