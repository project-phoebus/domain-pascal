{ Golden: codegen-patterns 7.1, "A plain `and`/`or` of comparisons in a
  program", boolean variables (Reported by ../source,
  evidence/com/setand-survey.txt): beside a comparison or a set test a
  boolean variable is a simple operand of the jumping code (lst 0x8862
  `(bit6 in opts) and print'); a condition of booleans only is computed as
  a value (lusr do_who 0x84E0 `(not pgo_mode and no_one) or full'). }
program and_bool_branches;

type opt = (o1, o2, o3); opts = set of opt;

var o: opts; print, pgo, none, full: boolean; z: integer;

begin
  if (o2 in o) and print then z := 1;
  if (not pgo and none) or full then z := 2;
end.
