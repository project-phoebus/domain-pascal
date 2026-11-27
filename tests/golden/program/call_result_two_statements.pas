{ Golden: codegen-patterns 7.1, a function's result assigned to a local
  and tested in the next statement, in a program: the test on D0, the
  copy dropped while the local is dead after it (Reported by ../source,
  evidence/com/callcmp-87-survey.txt: /com/prf 0x9964 `jsr; cmpi.l
  #10,D0; bne', no store; cmf 0x93A8 `tst.w D0; bne'). }
program call_result_two_statements;
var sr10: boolean;
function get_build_rev: integer32; extern;
function g: integer; extern;
procedure p; extern;
procedure q;
var v: integer32; w: integer;
begin
  v := get_build_rev;
  if v = 10 then sr10 := true else sr10 := false;
  w := g;
  if w <> 0 then p;
  p;
end;
begin q; end.
