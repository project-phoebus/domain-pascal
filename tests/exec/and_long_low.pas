{ Execution test (codegen-patterns 8, "`&'"; bead domain-pascal-0k7h): a
  longword ANDed with a constant of 16 bits that `moveq' cannot load: the
  longword loaded, then `andi.l' (/lib/gprlib gpr_dn600_clear 0x5F33A), a
  negative one `andi.w' of its low word (0xE06B56), -32768 `andi.l'
  (0xE445EA).
  - the high word kept by a negative constant, cleared by a positive one;
  - the result compared with 0 when only the high word is not 0: the
    flags of `andi.w' are the low word's;
  - the constants at the limits, and a computed value.

  call: AND_LONG_LOW_$RUN
  expect:
    305419264 632 120
    305397760 22136
    305419776 20480
    305419896 -2147483648
    1 1 0 1
    305420288
    1 0
}
module and_long_low;

var
  g: integer32;
  high: integer32;

procedure masks(x: integer32); options(val_param);
var
  y: integer32;
begin
  y := x;
  g := x;
  writeln((g & 16#FFFFFC00):1, ' ', (g & 16#3FF):1, ' ', (y & 255):1);
  writeln((g & 16#FFFF8000):1, ' ', (g & 16#FFFF):1);
  writeln((g & 16#FFFFFF00):1, ' ', (y & 16#F000):1);
  writeln((g & 16#FFFFFF7F):1, ' ', (high & 16#FFFF8001):1);
end;

function zero(var p: integer32): integer;
begin
  if (p & 16#FFFFFC00) = 0 then zero := 1 else zero := 0;
end;

procedure and_long_low_$run;
var
  a, b, c, d: integer;
  l, s: integer32;
begin
  high := 16#80000000;
  masks(16#12345678);
  l := 16#10000;
  a := 1 - zero(l);
  b := 0; if (high & 16#FFFFFC00) < 0 then b := 1;
  c := 0; if (l & 16#FFFF) <> 0 then c := 1;
  s := l & 16#FFFFF000;
  d := 0; if s <> 0 then d := 1;
  writeln(a:1, ' ', b:1, ' ', c:1, ' ', d:1);
  g := 16#12345678;
  writeln(((g + 16#3FF) & 16#FFFFFC00):1);
  l := 16#3FF;
  a := zero(l);
  l := 16#400;
  writeln(a:1, ' ', zero(l):1);
end;
