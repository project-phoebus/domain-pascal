{ Golden: codegen-patterns 8, "Other longword `div`" (bead
  domain-pascal-cex6e): under Rev 8.89 a longword divided by a word
  constant and used as a word calls M$DIS$LLW (mu_$free_tle cc.m68k
  0x059A9C, `(p - q) div 524'); a word widened for it is divided in place,
  `ext.l; divs.w' (every `divs.w' by a constant of cc.m68k and cc.a88k).
  The kernel's compiler divides the longword in place (0xE10CA6). }
module div_const_rev889;
var n: integer32; w: integer; v: integer;
procedure p;
begin
  w := n div 524;
  v := (w + 1) div 7;
end;
