{ Golden: codegen-patterns 8 (bead domain-pascal-w5d31): a computed
  longword sum ANDed with a mask that clears bits of the low byte only is
  masked in the byte, `andi.b' (SAU2 0xE32888 `addq.l #7,D1; andi.b
  #-8,D1'; 0xE5D02E `addq.l #1,D1; andi.b #-2,D1'); a word keeps `andi.w'
  (0xE00936 `addq.w #3,D1; andi.w #-4,D1'), a set's difference `andi.l'
  (0xE68112). }
module and_low_byte_mask;
type s32 = set of 0..31;
var n, m: integer32; w: integer; s: s32;
procedure p;
var t: s32;
begin
  n := (n + 7) & (-8);
  m := (m + 1) & (-2);
  w := (w + 3) & (-4);
  t := s;
  t := t - [5];
  s := t;
end;
