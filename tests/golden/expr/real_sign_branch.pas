{ `<` and `>=` of a real against 0.0 as a branch: `blt`, `bge` for a single,
  `bmi`, `bpl` for a double (codegen-patterns 8.9; reported by ../source,
  lib/swtlib gap 50: SR10.2 /lib/ftnlib pas_$write 0x14380 and 0x143B4; bead domain-pascal-kyorw). }
module real_sign_branch;
procedure f(in x: single; in d: double; out n: integer);
begin
  n := 0;
  if x < 0.0 then n := 1;
  if x >= 0.0 then n := 2;
  if d < 0.0 then n := 3;
  if d >= 0.0 then n := 4;
end;
