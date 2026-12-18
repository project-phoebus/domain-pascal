{ Execution test (/lib/gprlib gap 154, bead domain-pascal-oatr;
  codegen-patterns 8.9): a real subexpression used again is taken from the
  temporary it was kept in, unless something it is computed from may have
  changed: a store, also through another name for the same object, a
  routine called, a loop gone round.

  call: RVK_$STRAIGHT -> l
  call: RVK_$ALIAS -> l
  call: RVK_$CALLED -> l
  call: RVK_$NESTED -> l
  call: RVK_$LOOP -> l
  call: RVK_$ARMS w:0 -> l
  call: RVK_$ARMS w:1 -> l
  call: RVK_$ARMS w:2 -> l
  call: RVK_$ELEMENT w:2 -> l
  call: RVK_$WHOLE w:7 -> l
  expect:
    => 619
    => 634
    => 686
    => 620
    => 110
    => 1212
    => 1818
    => 1214
    => 1830
    => 714
}
module real_values_kept;
var
  s: real;

procedure both(var a, b, r: real); internal;
var
  t: real;
begin
  t := a * 2.0 + b;
  b := b + 1.0;
  r := t * 100.0 + a * 2.0 + b;
end;

procedure bump; internal;
begin
  s := s + 1.0;
end;

function rvk_$straight: integer32; val_param;
var
  a, b, x, y: real;
  n: integer;
begin
  a := 2.0;
  b := 3.0;
  n := 1;
  x := a * b * n;
  y := a * b + n;
  a := 4.0;
  rvk_$straight := trunc(x * 100.0 + y + a * b);
end;

{ a and b are the same variable }
function rvk_$alias: integer32; val_param;
var
  v, r: real;
begin
  v := 2.0;
  both(v, v, r);
  rvk_$alias := trunc(r + 25.0);
end;

function rvk_$called: integer32; val_param;
var
  x, y: real;
begin
  s := 2.0;
  x := s * 3.0 + 0.5;
  bump;
  y := s * 3.0 + 0.5;
  bump;
  rvk_$called := trunc(x * 100.0 + y * 2.0 + s * 3.0 + 5.0);
end;

function rvk_$nested: integer32; val_param;
var
  a, x, y: real;

  procedure up;
  begin
    a := a + 3.0;
  end;

begin
  a := 1.0;
  x := a * 5.0 + a * 1.0;
  up;
  y := a * 5.0;
  rvk_$nested := trunc(x * 100.0 + y);
end;

function rvk_$loop: integer32; val_param;
var
  a, x, t: real;
  i: integer;
begin
  a := 1.0;
  t := 0.0;
  x := a * 2.0 + 1.0;
  for i := 1 to 10 do begin
    t := t + (a * 2.0);
    a := a + 1.0;
  end;
  rvk_$loop := trunc(t);
end;

function rvk_$arms(k: integer): integer32; val_param;
var
  a, b, x, y: real;
begin
  a := 3.0;
  b := 4.0;
  x := a * b;
  if k = 1 then
    a := 4.5
  else if k = 2 then begin
    y := a * b + 2.0;
    rvk_$arms := trunc(x * 100.0 + y);
    return;
  end;
  y := a * b;
  if k = 1 then
    x := a * b;
  rvk_$arms := trunc(x * 100.0 + y);
end;

function rvk_$element(i: integer): integer32; val_param;
var
  m: array[1..4] of real;
  x: real;
  j: integer;
begin
  for j := 1 to 4 do
    m[j] := 9.0;
  j := i;
  x := m[2] * 2.0;
  m[i] := 15.0;
  rvk_$element := trunc(x * 100.0 + m[2] * 2.0);
end;

function rvk_$whole(n: integer): integer32; val_param;
var
  x, y, z: real;
begin
  x := n;
  y := n;
  n := n + 7;
  z := n;
  rvk_$whole := trunc((x + y) * 50.0 + z);
end;
