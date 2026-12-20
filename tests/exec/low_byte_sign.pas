{ Execution test: a boolean in bit 7 of a [device] word, as a value and as
  a condition: the sign of the low byte loaded, not the word's (bead
  domain-pascal-vekkg).

  call: LOW_BYTE_SIGN_$RUN l:128 -> l
  call: LOW_BYTE_SIGN_$RUN l:32768 -> l
  call: LOW_BYTE_SIGN_$RUN l:64 -> l
  call: LOW_BYTE_SIGN_$RUN l:65471 -> l
  expect:
    => 7
    => 0
    => 8
    => 7
}
module low_byte_sign;
type
  reg_t = [device] packed record
      high: 0..255;
      b7: boolean;
      b6: boolean;
      low: 0..63;
    end;
  reg_p = ^reg_t;

function low_byte_sign_$run(x: integer32): integer32; options(val_param);
var
  c: reg_t;
  p: reg_p;
  n: integer32;
  b: boolean;
begin
  p := addr(c);
  p^.high := rshft(x, 8) & 255;
  p^.b7 := (x & 128) <> 0;
  p^.b6 := (x & 64) <> 0;
  p^.low := x & 63;
  n := 0;
  b := p^.b7;
  if b then
    n := n + 1;
  if p^.b7 then
    n := n + 2;
  if p^.b7 and not p^.b6 or p^.b7 and p^.b6 then
    n := n + 4;
  if p^.b6 then
    n := n + 8;
  low_byte_sign_$run := n;
end;
