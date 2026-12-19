{ codegen-patterns 8 ("Added in place"): `x := x + e' with a computed e
  adds it to x in memory, no load and store of x (bead domain-pascal-yooj):
  - a widened word: 0xE031E4 `add.l D5,(1112,A5)', 0xE02F24 to an element;
  - a word into a one-byte integer: its low byte, 0xE034D0 `add.b
    D2,(16,A0)', 0xE039CE `add.b D5,(-4,A0,D0.l)'. }
module addmem;

type
  idx_t = 0..63;
type r = record a, b: integer32; w: integer; u: 0..65535; k: [byte] 0..255; end;
  t = array[1..9] of integer32;
var g: integer32; z: t;
procedure widened(var x: r; i: integer); options(val_param);
begin
  x.a := x.a + i;
  x.b := x.b + x.u;
  g := g + x.w;
end;
procedure bytes(var x: r; i: integer); options(val_param);
begin
  x.k := x.k + i;
end;
procedure element(i, j: idx_t); options(val_param);
begin
  z[i] := z[i] + j;
end;
