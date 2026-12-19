{ Golden: neighbouring comparisons of a jumping condition with one
  constant take it from a register (codegen-patterns 7.1, "One constant
  compared several times"; bead domain-pascal-f7tw).  XNS_$IS_LOCAL_ADDR
  0xE17858 `move.w #-1,D1; cmp.w (8,A0),D1; bne.s; cmp.w (4,A0),D1; bne.s;
  cmp.w (6,A0),D1; bne.s'; 0xE51B98 `move.w #255,D0; cmp.w (A0),D0; bcs.s;
  cmp.w (A4),D0; bcc.s'; 0xE4DA2E `moveq #46,D1; cmp.b (A1),D1; bne.s;
  cmp.b (1,A1),D1'.  Not over another comparison (0xE49E8C, 0xE49E9A), nor
  where the second may run without the first. }
module const_run;

type
  pinteger = 0..65535;
  addr_t = record
    net: integer32;
    a, b, c: pinteger;
  end;
  name_t = array[1..4] of char;

function cr_$all_ones(in x: addr_t): boolean;
begin
  cr_$all_ones := false;
  if (x.c = 65535) and then (x.a = 65535) and then (x.b = 65535) then
    cr_$all_ones := true;
end;

procedure cr_$range(in x: addr_t; out r: integer);
begin
  if (x.a > 255) or else (x.b > 255) then
    r := 1;
end;

procedure cr_$dots(in n: name_t; out r: integer);
begin
  if (n[1] = '.') and then (n[2] = '.') then
    r := 1;
end;

procedure cr_$apart(in n: name_t; out r: integer);
begin
  if (n[1] = '/') and then (n[3] = '.') and then (n[2] = '/') then
    r := 2;
end;

procedure cr_$skipped(in x: addr_t; out r: integer);
begin
  if ((x.net = 0) or else (x.a = 300)) and then (x.b = 300) then
    r := 1;
end;
