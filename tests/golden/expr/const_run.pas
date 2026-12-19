{ Golden: neighbouring comparisons of a jumping condition with one
  constant take it from a register (codegen-patterns 7.1, "One constant
  compared several times"; bead domain-pascal-f7tw).  XNS_$IS_LOCAL_ADDR
  0xE17858 `move.w #-1,D1; cmp.w (8,A0),D1; bne.s; cmp.w (4,A0),D1; bne.s;
  cmp.w (6,A0),D1; bne.s'; 0xE51B98 `move.w #255,D0; cmp.w (A0),D0; bcs.s;
  cmp.w (A4),D0; bcc.s'; 0xE4DA2E `moveq #46,D1; cmp.b (A1),D1; bne.s;
  cmp.b (1,A1),D1'.  Not over another comparison (0xE49E8C, 0xE49E9A), nor
  where the second may run without the first.
  - order: an object already in a register is the destination (bead
    domain-pascal-ms6w): cc.m68k 0xDD178 `moveq #109,D0; cmp.w (2,A3),D0'
    and 0xDD18C `cmp.w D0,D1'.
  - two_n: another unit's variables, ROUTE_$DECREMENT_PORT 0xE69E9C
    `moveq #2,D0; cmp.w sym,D0; ble.s; cmp.w sym2,D0' (bead
    domain-pascal-y6fe).
  - edges: over an `if' and the `if's its parts begin with, Reported by
    ../source (its gprlib gap 93), tri_decomp edge_pair 0x702DC. }
module const_run;

type
  pinteger = 0..65535;
  addr_t = record
    net: integer32;
    a, b, c: pinteger;
  end;
  name_t = array[1..4] of char;
  kp = ^k_t;
  k_t = record
    x0: integer;
    kind: integer;
    p: kp;
  end;

procedure use(p: kp); options(val_param); extern;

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

procedure cr_$order(a, b: kp); options(val_param);
begin
  if (a^.kind = 109) and then
     ((b^.p^.kind = 109) or else (b^.p^.kind = 145) or else (b^.p^.kind = 147)) then
    use(a);
end;

var
  n1: extern integer;
  n2: extern integer;

procedure cr_$two_n(out r: integer);
begin
  if (n1 > 2) and then (n2 > 2) then
    r := 1;
end;

procedure cr_$edges(a, b: kp); options(val_param);
begin
  if a^.kind = 1 then begin
    if b^.kind = 1 then use(a);
  end
  else if b^.kind <> 1 then use(b);
end;
