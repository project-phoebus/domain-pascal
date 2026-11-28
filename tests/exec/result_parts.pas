{ Execution test: a function's result assigned by elements or fields
  inside the function, `f[i] := x', `f.a := x' (Reported by ../source:
  SR9's /com/lbr fix_oname, a function returning a char array; bind_sr9.7).
  An array result through the hidden address, a 4-byte record in D0.
  call: RESULT_PARTS
  warns: best effort (not byte-identical): a function result assigned only by elements or fields
  expect:
    mark 66
    mark 67
    mark 9
}
program result_parts;
%include 'exec.ins.pas';

type name_t = array[1..4] of char;
     pair_t = record a, b: integer end;

var n: name_t; q: pair_t;

function shifted(in s: name_t): name_t;
var i: integer;
begin
  for i := 1 to 4 do shifted[i] := chr(ord(s[i]) + 1);
end;

function pair(v: integer): pair_t;
begin
  pair.a := v;
  pair.b := v + 4;
end;

begin
  n := 'ABCD';
  n := shifted(n);
  exec_$mark(ord(n[1]));
  exec_$mark(ord(n[2]));
  q := pair(5);
  exec_$mark(q.b);
end.
