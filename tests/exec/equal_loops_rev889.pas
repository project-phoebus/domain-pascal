{ Execution test (codegen-patterns 7.1, "Rev 8.89's cross-jumping"; bead
  domain-pascal-kwb5i): two arms that end in equal loops, one loop in the
  code; the counts differ, and one arm's loop is empty.

  call: EQ_$F w:3 w:2 w:4
  call: EQ_$F w:0 w:2 w:4
  call: EQ_$F w:3 w:0 w:4
  call: EQ_$F w:0 w:2 w:0
  dpc: --compiler-revision=8.89
  expect:
    mark 11
    mark 12
    mark 99
    mark 11
    mark 12
    mark 13
    mark 14
    mark 99
    mark 99
    mark 99
}
module equal_loops_rev889;
%include 'exec.ins.pas';
type
  s_t = record
    n: integer;
    p: array [1..9] of integer;
  end;
  s_p = ^s_t;

procedure walk(k: integer; r, q: s_p); options(val_param); internal;
var
  i: integer;
begin
  if k = 3 then
    for i := 1 to q^.n do
      exec_$mark(r^.p[i])
  else
    for i := 1 to r^.n do
      exec_$mark(r^.p[i]);
end;

procedure eq_$f(k, m, n: integer); options(val_param);
var
  a, b: s_t;
  i: integer;
begin
  for i := 1 to 9 do
    a.p[i] := 10 + i;
  a.n := n;
  b.n := m;
  walk(k, addr(a), addr(b));
  exec_$mark(99);
end;
