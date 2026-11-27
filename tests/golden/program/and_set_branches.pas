{ Golden: codegen-patterns 7.1, "A plain `and`/`or` of comparisons in a
  program", with set tests and position (Reported by ../source,
  evidence/com/setand-survey.txt): a top-level plain `and' of a set test
  and a comparison is jumping code (lopstr 0x847A, lst fu_$list_tuid
  0x872C); a plain `and' that is the left operand of an `or' (or `or
  else') is computed as values, `bmi' to the or's target, the or's last
  operand jumping (lst fu_$list_tuid 0x83B2). }
program and_set_branches;

type opt = (a, b, c, d); opts = set of opt;

var o: opts; x, y: integer32; z: integer;

begin
  if (b in o) and (x > y) then z := 2;
  if ((c in o) and (x > y)) or else (y = 0) then z := 3;
  if ((c in o) and (x > y)) or (y = 0) then z := 4;
end.
