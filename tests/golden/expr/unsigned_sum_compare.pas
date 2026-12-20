{ Sums and products of unsigned values, however deep, are ordered
  unsigned; a difference is signed (codegen-patterns 5, "Signedness of
  results"; ROUTE_$INCOMING 0xE87934 `bls`, DIR_$DO_OP_DIR_READU 0xE4DA88
  `bhi`; bead domain-pascal-o0h7y). }
module unsigned_sum_compare;

type
  pinteger = 0..65535;
  linteger = 0..16#7FFFFFFF;

var
  r: integer;

procedure nested(a, b, c: pinteger);
begin
  if a + b + 4 > c then r := 1;
end;

procedure long(l, m: linteger; a: pinteger);
begin
  if l * 2 + a > m then r := 1;
end;

procedure diff(l, m: linteger);
begin
  if l - m > 8 then r := 1;
end;
