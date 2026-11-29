{ Execution test: a variable held in a register compared with a value
  whose evaluation calls (M$ARITH, a function), in jumping code
  (Reported by ../source: db's mst, `if (x > l*m) or else ...').
  call: CMP_CALL_RHS
  warns: best effort (not byte-identical): a comparison of a variable with a value whose evaluation calls
  expect:
    mark 3
    mark 2
}
program cmp_call_rhs;
%include 'exec.ins.pas';

var w: integer;

function twice(v: integer32): integer32;
begin
  twice := v + v;
end;

procedure p(l, m: integer32; n: integer32);
var x: integer32;
begin
  w := 0;
  x := n;
  while x > 0 do begin
    if (x > l * m) or else (x = 3) then w := w + 1;
    x := x - 1;
  end;
end;

procedure q(n: integer32);
var x: integer32;
begin
  w := 0;
  x := n;
  while x > 0 do begin
    if x > twice(3) then w := w + 1;
    x := x - 1;
  end;
end;

begin
  p(2, 3, 8);
  exec_$mark(w);
  q(8);
  exec_$mark(w);
end.
