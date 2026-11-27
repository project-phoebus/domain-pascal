{ Golden: codegen-patterns 7.1, a function's result compared with a
  constant in a program: formed as a boolean and tested, `Scc D2; tst.b
  D2; bmi/bpl', in `while', `if' and `until' (Reported by ../source,
  evidence/com/fmtwords-callcompare-survey.txt: ios_test 0x82AE `while
  cmd_$parse(..) = 1', ctnode 0x85C8 `until strl_$compare(..) >= 0');
  a word result tested `<> 0' too (edacl 0x9224); `v := f; if v = k'
  in two statements tests D0 (cmf 0x93A8). }
program call_compare_branches;
var x: integer;
function f: integer; extern;
function g: integer32; extern;
procedure p; extern;
begin
  while f = 1 do p;
  if f <> 0 then p;
  if g <> 0 then p;
  repeat p until g >= 5;
end.
