{ Execution test (bead domain-pascal-yooj): `x := x + e' and `x := x - e'
  with a computed e, added into x in memory (codegen-patterns 8): widened
  signed and unsigned words, a word into a one-byte integer (its low
  byte, wrapping), elements, an e that reads x itself, and an e that
  reads the element beside it.

  call: AC_$LONG w:-3 w:40000 -> l
  call: AC_$BYTE w:10 -> l
  call: AC_$BYTE w:300 -> l
  call: AC_$BYTE w:-1 -> l
  call: AC_$ELEM w:2 w:-7 -> l
  call: AC_$SELF w:5 -> l
  expect:
    => 40094
    => 11010
    => 14632
    => 9921
    => 1013
    => 46
}
module add_computed;
define ac_$long, ac_$byte, ac_$elem, ac_$self;
type r = record a: integer32; w: integer; u: 0..65535; k, m: [byte] 0..255; end;
  t = array[1..4] of integer32;
var x: r; z: t;

function ac_$long(i: integer; u: integer): integer32; options(val_param);
begin
  x.a := 100; x.u := u; x.w := i;
  x.a := x.a + i;
  x.a := x.a + x.u;
  x.a := x.a - x.w;
  x.a := x.a + (i * 2);
  ac_$long := x.a;
end;

function ac_$byte(i: integer): integer32; options(val_param);
begin
  x.k := 100; x.m := 20;
  x.k := x.k + i;
  x.m := x.m - i;
  ac_$byte := x.k * integer32(100) + x.m;
end;

function ac_$elem(i, j: integer): integer32; options(val_param);
begin
  z[1] := 10; z[2] := 1000; z[3] := 5;
  z[i] := z[i] + j;
  z[i] := z[i] + (z[i + 1] * 4);
  ac_$elem := z[2];
end;

function ac_$self(i: integer): integer32; options(val_param);
begin
  x.w := 12;
  x.w := x.w + (x.w - i);
  x.w := x.w + x.w + (i + 3);
  ac_$self := x.w;
end;
