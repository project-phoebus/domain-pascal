{ Golden: codegen-patterns 7.1, "A plain `and` of booleans in a program"
  (Reported by ../source, evidence/com/two-boolean-survey.md): with every
  variable in memory, jumping code when it is no longer than the value
  (lusr do_one_node 0x8C36 `not pgo_mode and no_one', acl 0x90AA `not
  (dir or all) and init', 0x96F0 `a and (b or c or d)'), the value
  otherwise (lusr 0x84AE `allprocs and first', do_one_node 0x8B1C, three
  variables); the `and`s nested in a jumping `and` are one flattened chain
  (rwmt rw_prompt 0x8A7E, ulkob 0x8616 `a and not b and (cmp)'). }
program and_bool_jumping;

var a, b, c, d: boolean; i: integer;
procedure p; extern;
begin
  if not a and b then p;             { jumping, 4 vs 4 }
  if a and b then p;                 { values, 3 vs 4 }
  if a and b and c then p;           { values }
  if not (a or b) and c then p;      { jumping, 5 vs 5 }
  if a and (b or c or d) then p;     { jumping, 6 vs 6 }
  if a and not b and (i = 3) then p; { flattened chain }
end.
