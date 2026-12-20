{ Golden: codegen-patterns 8, a word's AND tested against a constant
  (bead domain-pascal-0hthz): an unsigned word (`0..65535') ANDed with a
  small constant and compared with a constant is ANDed and compared as a
  word, `moveq #7,D1; and.w (2,A1),D1; beq' (IO_$BUILD_DCTE_LIST, `(d^.length
  & 7) <> 0'); EXCS 0xE3E2CC `moveq #7,D1; ...; and.w (A3),D1; cmpi.w
  #7,D1'; FLP_$INT 0xE19FDC.  A mask `moveq' cannot load: the word
  loaded, then `andi.w' (EXCS 0xE3E33A `move.w (112,A5),D1; andi.w
  #216,D1'; bead domain-pascal-65o8l); assigned, the mask first
  (AST_$LOCATE_ASTE 0xE07062). }
module word_mask_unsigned;
type r = record a: integer; length: 0..65535; end; rp = ^r;
var k: integer; h: 0..65535;
procedure p(d: rp); options(val_param);
begin
  if (d^.length & 7) <> 0 then k := 1;
  if (d^.length & 7) = 6 then k := 2;
  if (d^.length & 16#D8) = 0 then k := 3;
  h := d^.length & 16#1FF;
end;
