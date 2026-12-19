{ codegen-patterns 7.4, "Invariant values before the loop" (bead
  domain-pascal-9k9m): another unit's object compared in a loop, its
  address formed before it and copied for each `cmpm' (ACL_$GET_PROJ_LIST
  0xE48078 `movea.l #UID_$NIL,A2', 0xE4808A `lea (A2),A3'; ref 6.4.24, p. 6-29). }
module loop_base;
type
  e_t = record a, b: integer32; end;
var
  t: array [1..8] of e_t;
  uid_nil: extern e_t;

procedure eq(var n: integer);
var i: integer;
begin
  n := 0;
  for i := 1 to 8 do if t[i] = uid_nil then n := n + 1;
end;
