{ Golden: codegen-patterns 7.4, "An unsigned word index from 0 to a
  longword bound, in a program" (Reported by ../source: SR10.2 /com/lst
  0x9124, `for nest := 0 to max_lev`, `pinteger` and `linteger`): the
  bound's low word, a word `dbf`, no guard. }
program for_unsigned_from0;
type pinteger = 0..65535; linteger = 0..2147483647;
var max_lev: linteger; nest: pinteger; s: integer32;
procedure f(var x: pinteger); extern;
begin
  for nest := 0 to max_lev do f(nest);
end.
