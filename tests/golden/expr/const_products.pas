{ Golden: codegen-patterns 7.1 "A product of constants" (bead
  domain-pascal-v6xl2): a word compared with a product of constants, or
  with an integer32 one, is compared as a longword: MEM_$PARITY_LOG SAU7
  0x3C40C75C `ext.l D1; cmpi.l #8,D1`.  Not with the constant itself
  (0x3C40C754 `cmpi.w #4,D0`) nor with a sum of constants (SAU2
  MST_$ALLOC_TABLE_PAGE 0xE43F66 `cmpi.w #12,D0`). }
module const_products;
const
  board = 4;
  last = 11;

function limit(mb: integer): integer; options(val_param);
begin
  if mb < board then
    limit := 1
  else if mb < 2 * board then
    limit := 2
  else if mb < integer32(12) then
    limit := 3
  else
    limit := 4;
end;

function sum(k: integer): integer; options(val_param);
begin
  sum := 0;
  if k < last + 1 then
    sum := 1;
end;
