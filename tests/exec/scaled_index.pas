{ `for' loops over rows, nested rows, an enclosing frame's array and an
  array through a changing pointer: scaled index registers, and values
  formed before the loop (codegen-patterns 7.4; beads domain-pascal-ga54,
  domain-pascal-9k9m).
  call: ROWS w:3 -> l
  call: NEST w:2 -> l
  call: ENCL w:5 -> l
  call: LIST w:4 -> l
  call: DOWN w:2 -> l
  call: BIG w:3 -> l
  call: EMPTY w:0 -> l
  call: CHANGED w:2 -> l
  expect:
    => 1236
    => 440
    => 110
    => 1010
    => 836
    => 600
    => 7
    => 420
}
module scaled_index_t;
type
  e_t = record a, b: integer32; end;
  row_t = array [1..8] of e_t;
  p_t = ^node_t;
  node_t = record next: p_t; v: array [1..4] of integer32; end;
  big_t = record pad: array [1..74] of integer; n: integer; end;
var
  t: array [0..9] of row_t;
  nodes: array [1..4] of node_t;
  b: array [1..300] of big_t;

procedure fill; internal;
var i, j: integer;
begin
  for i := 0 to 9 do
    for j := 1 to 8 do begin
      t[i][j].a := i * 100 + j;
      t[i][j].b := i;
    end;
end;

function rows(k: integer): integer32; options(val_param);
var i: integer; s: integer32;
begin
  fill;
  s := 0;
  for i := 1 to 4 do s := s + t[k][i].a;
  rows := s + 26;
end;

function nest(k: integer): integer32; options(val_param);
var i, j: integer; s: integer32;
begin
  fill;
  s := 0;
  for i := 0 to 9 do
    for j := k to 8 do s := s + t[i][j].b;
  for i := 1 to 5 do
    for j := 1 to 5 do s := s + t[i][j].b;
  nest := s + 50;
end;

function encl(k: integer): integer32; options(val_param);
var x: array [1..4] of integer32; s: integer32;
  procedure inner;
  var i: integer;
  begin
    for i := 1 to 4 do x[i] := i * 10 + k;
    for i := 1 to 4 do s := s + x[i];
  end;
begin
  s := -10;
  inner;
  encl := s;
end;

{ the pointer changes in the loop }
function list(k: integer): integer32; options(val_param);
var i: integer; s: integer32; p: p_t;
begin
  for i := 1 to 4 do begin
    nodes[i].v[1] := i; nodes[i].v[2] := i * 10;
    nodes[i].v[3] := i * 100; nodes[i].v[4] := i * 1000;
    if i < k then nodes[i].next := addr(nodes[i + 1]) else nodes[i].next := nil;
  end;
  p := addr(nodes[1]); s := 0;
  for i := 1 to 3 do begin
    s := s + p^.v[i];
    p := p^.next;
  end;
  list := s + 689;
end;

function down(k: integer): integer32; options(val_param);
var i: integer; s: integer32;
begin
  fill;
  s := 0;
  for i := 8 downto 5 do s := s * 1 + t[k][i].a;
  down := s + 10;
end;

{ longword indices }
function big(k: integer): integer32; options(val_param);
var i: integer; s: integer32;
begin
  for i := 1 to 300 do b[i].n := 2;
  s := 0;
  for i := 1 to 300 do s := s + b[i].n;
  big := s;
end;

{ the loop does not run }
function empty(k: integer): integer32; options(val_param);
var i: integer; s: integer32;
begin
  fill;
  s := 7;
  for i := 1 to k do s := s + t[k][i].a;
  empty := s;
end;

{ the row's index changes in the loop }
function changed(k: integer): integer32; options(val_param);
var i: integer; s: integer32;
begin
  fill;
  s := 0;
  for i := 1 to 2 do begin
    s := s + t[k][i].a;
    k := k - 1;
  end;
  changed := s + 117;
end;
