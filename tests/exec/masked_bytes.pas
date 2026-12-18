{ Execution test (gprlib gap 160, bead domain-pascal-h104;
  codegen-patterns 7.1, "A masked byte"): a byte masked and tested
  against 0 is widened first (FLP_FORMAT_TRACK 0xE3DCE8 `clr.w D0; move.b
  (16,A0),D0; andi.w #31,D0`), the high byte of the register cleared, as
  an integer and as a one-byte set.

  call: MB_$TEST w:224 w:48 w:5 w:7 -> w
  call: MB_$TEST w:31 w:207 w:4 w:0 -> w
  call: MB_$TEST w:0 w:0 w:7 w:4 -> w
  expect:
    => 21
    => 10
    => 0
}
module masked_bytes;
define mb_$test;
type
  b_t = [byte] 0..255;
  s_t = [byte] set of 0..7;
var
  r: record a, b: b_t; c, d: s_t; end;

function mb_$test(a, b, c, d: integer): integer; val_param;
var
  n: integer;
begin
  r.a := a;
  r.b := b;
  r.c := [c];
  r.d := [d];
  n := 0;
  if (r.b & 48) <> 0 then
    n := n + 1;
  if (r.a & 31) <> 0 then
    n := n + 2;
  if r.c * [5, 6] <> [] then
    n := n + 4;
  if r.d * [0..3] <> [] then
    n := n + 8;
  if (r.a & 224) = 224 then
    n := n + 16;
  mb_$test := n;
end;
