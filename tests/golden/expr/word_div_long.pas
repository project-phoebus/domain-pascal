{ Golden: codegen-patterns 8 ("A word constant divided by a longword";
  bead domain-pascal-92eiy): the dividend compared with the unsigned
  longword divisor, cleared where the divisor is the larger, then divided
  by the divisor's low word: AST_$GET_SEG_MAP 0xE06F1E..0xE06F28 `moveq
  #1,D1; cmp.l (20,A6),D1; bcc.s; clr.l D1; divu.w (22,A6),D1' for `1 div
  seg_count', the quotient used as a word; SAU9 module-local 0x3C41B98E
  `move.l #1024,D0', the quotient used as a longword `clr.l D3; move.w
  D0,D3'. }
module word_div_long;
type linteger = 0..2147483647;
var n: linteger; w: integer; q: linteger;
procedure p(seg_count: linteger; b: integer);
begin
  w := (1 div seg_count) + b - 1;
  q := 1024 div n;
end;
