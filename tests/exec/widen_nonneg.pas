{ Words of non-negative subranges of `integer' widened with zeros, in an
  argument, an assignment, sums and products (codegen-patterns 8).
  call: WIDE w:32767 -> l
  call: WIDE w:0 -> l
  call: SUM w:32767 -> l
  call: PROD w:300 -> l
  call: DIFF w:5 -> l
  call: HALF w:32767 -> l
  call: HALF w:9 -> l
  expect:
    => 32767
    => 0
    => 65536
    => 90000
    => -5
    => 36863
    => 11
}
module widen_nonneg_t;
type n_t = 0..32767;
var g: n_t;

function wide(n: integer): integer32; options(val_param);
begin
  g := n;
  wide := g;
end;

function sum(n: integer): integer32; options(val_param);
var t: integer32;
begin
  g := n;
  t := g + g;
  sum := t + 2;
end;

function prod(n: integer): integer32; options(val_param);
begin
  g := n;
  prod := g * g;
end;

function half(n: integer): integer32; options(val_param);
begin
  g := n;
  half := (g + 1) div 2 + g div 2 + (g + 7) div 8;
end;

function diff(n: integer): integer32; options(val_param);
var z: n_t;
begin
  g := n;
  z := 0;
  diff := z - g;
end;
