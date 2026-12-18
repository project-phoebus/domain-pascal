{ Execution test (/lib/gprlib gaps 113 and 114, beads domain-pascal-raov,
  domain-pascal-a7ec; codegen-patterns 7.4): a `for` loop of an unsigned
  longword from 1 to a run-time bound, of no, one, three and more than
  65536 passes, the bound a variable in memory, a widened word and a sum;
  and to the product of two integers.

  call: LF_$RUN
  dpc: --compiler-revision=8.7.127
  expect:
    0
    1
    3
    70000
    0
    6
    4
    6
    0
    20
    300000
}
module linteger_for;
%include 'exec.ins.pas';
type
  linteger = 0..4294967295;
var
  n: integer32;

procedure bound(in b: linteger);
var
  i: linteger;
begin
  n := 0;
  for i := 1 to b do n := n + 1;
  exec_$log_l(n);
end;

procedure words(in w: integer);
var
  i: linteger;
begin
  n := 0;
  for i := 1 to w do n := n + i;
  exec_$log_l(n);
end;

procedure sum(in b: linteger);
var
  i: linteger;
begin
  n := 0;
  for i := 1 to b + 1 do n := n + 1;
  exec_$log_l(n);
end;

procedure product(in x, y: integer);
var
  i: linteger;
begin
  n := 0;
  for i := 1 to x * y do n := n + 1;
  exec_$log_l(n);
end;

procedure lf_$run;
begin
  bound(0);
  bound(1);
  bound(3);
  bound(70000);
  words(0);
  words(3);
  sum(3);
  product(2, 3);
  product(0, 9);
  product(-4, -5);
  product(1000, 300);
end;
