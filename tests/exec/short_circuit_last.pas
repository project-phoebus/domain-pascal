{ Execution test: `and then` and `or else` as values, the last operand's
  value stored (bead domain-pascal-vgz0k).  Each routine returns its 16
  results as bits, the first combination the highest.

  call: SCL_$AND_OR -> l
  call: SCL_$OR_AND -> l
  call: SCL_$NOTS -> l
  call: SCL_$CALLS -> l
  expect:
    => 13107
    => 1799
    => 63736
    => 1799
}
module short_circuit_last;
var
  order: integer32;

function bit(i, n: integer): boolean; options(val_param); internal;
begin
  bit := (rshft(i, n) & 1) <> 0;
end;

function asked(v: boolean): boolean; options(val_param); internal;
begin
  order := order + 1;
  asked := v;
end;

function scl_$and_or: integer32;
var
  i: integer;
  n: integer32;
  a, b, c, v: boolean;
begin
  n := 0;
  for i := 0 to 15 do begin
    a := bit(i, 3);
    b := bit(i, 2);
    c := bit(i, 1);
    v := (a and then b and then (i < 0)) or else c;
    n := n * 2;
    if v then
      n := n + 1;
  end;
  scl_$and_or := n;
end;

function scl_$or_and: integer32;
var
  i: integer;
  n: integer32;
  v: boolean;
begin
  n := 0;
  for i := 0 to 15 do begin
    v := (bit(i, 2) or else (i = 99)) and then ((i & 3) <> 0);
    n := n * 2;
    if v then
      n := n + 1;
  end;
  scl_$or_and := n;
end;

function scl_$nots: integer32;
var
  i: integer;
  n: integer32;
  a, b, v: boolean;
begin
  n := 0;
  for i := 0 to 15 do begin
    a := i > 4;
    b := (i & 7) > 4;
    v := not a or else not (b or else (i < 8));
    n := n * 2;
    if v then
      n := n + 1;
  end;
  scl_$nots := n;
end;

function scl_$calls: integer32;
var
  i: integer;
  n: integer32;
  v: boolean;
begin
  n := 0;
  order := 0;
  for i := 0 to 15 do begin
    v := asked(bit(i, 2)) and then (asked((i & 3) = 1) or else asked((i & 3) > 1));
    n := n * 2;
    if v then
      n := n + 1;
  end;
  if order <> 30 then
    n := -order;
  scl_$calls := n;
end;
