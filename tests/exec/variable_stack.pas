{ Execution test (bead domain-pascal-55fre; ref 5.5.5, p. 5-17): a `variable'
  routine with more parameters than the native targets pass in registers.  A
  call that stops short of them leaves the caller's own variables as they
  were; a full call reads and changes its own copies, of every size, also
  from a nested routine.

  call: VSTK_$SHORT -> l
  call: VSTK_$FULL -> l
  call: VSTK_$NESTED -> l
  expect:
    => 101245
    => 129
    => 78
}
module vstk;

procedure msg(in a, b, c, d, e, f, g, h, i, j, k, l: univ integer32);
  options(variable);
begin
end;

procedure msgv(a, b, c, d, e, f, g, h, i, j, k, l: integer32);
  options(val_param, variable);
begin
end;

procedure keep(a, b, c, d: integer32; out r: integer32); options(val_param);
var
  v: array[1..4] of integer32;
begin
  v[1] := a; v[2] := b; v[3] := c; v[4] := d;
  msg(a, b);
  msgv(a);
  msg(v[1]);
  r := v[1] + v[2] + v[3] + v[4];
end;

function kept(a, b: integer32): integer32; options(val_param);
begin
  msg(a, b);
  kept := a + b;
end;

function vstk_$short: integer32;
var
  r: integer32;
  i: integer32;
  t: array[1..4] of integer32;
begin
  { What the caller holds in saved registers over the calls. }
  for i := 1 to 4 do
    t[i] := i * 10000 + kept(i, 10) + (i * 7 + kept(1, i));
  keep(1, 10, 100, 1000, r);
  vstk_$short := r + t[1] + t[2] + t[3] + t[4];
end;

function mixed(a, b, c, d, e, f, g, h: integer32; i: char; j: integer;
               k: boolean; l: integer32; m: char): integer32;
  options(val_param);
begin
  j := j + 1;
  l := l * 2;
  if k then
    mixed := a + h + ord(i) + j + l + ord(m)
  else
    mixed := 0;
end;

function vstk_$full: integer32;
begin
  vstk_$full := mixed(1, 2, 3, 4, 5, 6, 7, 8, chr(9), 10, true, 20, chr(60));
end;

function outer(in a, b, c, d, e, f, g, h, i, j, k, l: integer32): integer32;
  options(variable);
var s: integer32;

  procedure add;
  begin
    s := s + i + j + k + l;
  end;

begin
  s := a + b + c + d + e + f + g + h;
  add;
  outer := s;
end;

function vstk_$nested: integer32;
begin
  vstk_$nested := outer(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12);
end;
