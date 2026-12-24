{ Arrays of char and of bytes (codegen-patterns 5.2): two one-byte
  elements other than char copied as one word, both sides even, from a
  device register too (win_$ecc_correct, SAU5 0xE19898 `move.w
  (0x28,An),(d,A6)`; bead domain-pascal-cpae9). }
module byte_pair_copy;
type
  b2 = packed array[1..2] of 0..255;
  dev = [device] record w: array[0..19] of integer; p: b2 end;
  dp = ^dev;
procedure use(in a: b2); extern;
procedure ecc_copy(in d: dp); options(val_param);
var pattern: b2;
begin
  pattern := d^.p;
  use(pattern);
end;
