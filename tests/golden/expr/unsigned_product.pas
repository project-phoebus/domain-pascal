{ Golden: codegen-patterns 8, "A `*' of unsigned sums, products or
  quotients is unsigned" (bead domain-pascal-oifu3): MST_$INIT 0xE30BC0
  `lsr.l #6,D3; move.w #58,-(SP); move.l D3,-(SP); jsr M$MIU$LLW',
  here by longwords.  The last product has a signed factor. }
module unsigned_product;
type
  pos_t = 0..2147483647;
  w_t = 0..65535;

function tables(n: pos_t; m: pos_t): pos_t; options(val_param);
begin
  tables := (n div 64) * m;
end;

function round_down(n: pos_t; q: pos_t): pos_t; options(val_param);
begin
  round_down := (n div q) * q;
end;

function offset_product(a: pos_t; b: pos_t): pos_t; options(val_param);
begin
  offset_product := (a + 1) * b;
end;

function signed_factor(n: integer32; q: pos_t): integer32; options(val_param);
begin
  signed_factor := (n div q) * q;
end;
