{ Golden: codegen-patterns 7.1, "A plain `and`/`or` with a call in a
  program" (Reported by ../source's boolean re-try): a call beside a
  comparison, and an `and` of calls, are jumping code in written order,
  a boolean result `tst.b D0' and a branch, a comparison on a call's
  result formed and tested (ppri 0x84C8, ctnode catalog_node 0x9CFE, cmf
  parse_arguments 0xA046).  (An `or` of calls alone is a value, rwmt's
  `cl_$get_flag(..) or cl_$get_flag(..)': best effort, not here.) }
program and_call_branches;
var v: integer32; a: boolean;
function g(n: integer): boolean; extern;
function h: integer; extern;
procedure p; extern;
begin
  if not (g(2) and g(3)) then p;
  if g(4) and (v > 0) then p;
  if not a or (h > 3) or a then p;
end.
