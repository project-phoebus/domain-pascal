{ Golden: codegen-patterns 8, a word's AND tested against a constant
  (bead domain-pascal-0hthz): an unsigned word (`0..65535') ANDed with a
  small constant and compared with a constant is ANDed and compared as a
  word, `moveq #7,D1; and.w (2,A1),D1; beq' (IO_$BUILD_DCTE_LIST, `(d^.length
  & 7) <> 0'); EXCS 0xE3E2CC `moveq #7,D1; ...; and.w (A3),D1; cmpi.w
  #7,D1'; FLP_$INT 0xE19FDC. }
module word_mask_unsigned;
type r = record a: integer; length: 0..65535; end; rp = ^r;
var k: integer;
procedure p(d: rp); options(val_param);
begin
  if (d^.length & 7) <> 0 then k := 1;
  if (d^.length & 7) = 6 then k := 2;
end;
