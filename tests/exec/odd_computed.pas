{ Execution test (codegen-patterns 8, "odd"; bead domain-pascal-du5c):
  `odd' of a value computed for the test, its bit 0 shifted into the carry
  (/com/db 0x439C0, /lib/gprlib 0x19874): shifts of words of both kinds and
  of a longword, a sum, a function's result, an array's element; as a
  condition, negated, and stored as a boolean; the operand read again after
  the test.

  call: ODD_COMPUTED_$RUN
  expect:
    1 1 8 -32767 32769 65537
    0 0 0 2 4 65536
    1
    3 1 4 1
    2 2 2
}
module odd_computed;

type
  pinteger = 0..65535;
  words_t = array[0..3] of integer;
  bytes_t = array[1..4] of char;

function next(x: integer): integer; options(val_param);
begin
  next := x + 1;
end;

procedure try(x: integer; u: pinteger; l: integer32; n: integer);
  options(val_param);
var
  a, b, c: integer;
begin
  a := 0; b := 0; c := 0;
  if odd(rshft(x, n)) then a := 1;
  if odd(rshft(u, n)) then b := 1;
  if not odd(rshft(l, n)) then c := 0 else c := 8;
  writeln(a:1, ' ', b:1, ' ', c:1, ' ', x:1, ' ', u:1, ' ', l:1);
end;

{ A byte in memory, tested there; one held in a register or just changed. }
procedure bytes(var s: univ bytes_t; c: char); options(val_param);
var
  i, n, m, k: integer;
  d: char;
begin
  n := 0; m := 0; k := 0;
  for i := 1 to 4 do begin
    if odd(ord(s[i])) then n := n + 1;
    d := s[i];
    if not odd(ord(d)) then m := m + 1;
    if d = 'c' then d := 'd';
    c := d;
    if odd(ord(c)) then k := k + 1 else k := k + 10 * 0;
    if c = 'd' then k := k + 1;
  end;
  writeln(n:1, ' ', m:1, ' ', k:1);
end;

procedure odd_computed_$run;
var
  w: words_t;
  t: bytes_t;
  i, n, m: integer;
  f, g: boolean;
begin
  try(-32767, 32769, 65537, 0);
  try(2, 4, 65536, 0);
  w[0] := 4; w[1] := 7; w[2] := -1; w[3] := 1;
  n := 0; m := 0;
  for i := 0 to 3 do begin
    if odd(w[i]) then n := n + 1;
    f := odd(w[i] + i);
    g := odd(next(i));
    if f and g then m := m + 1;
  end;
  writeln(m:1);
  i := 0;
  for m := 0 to 15 do
    if odd(rshft(w[2], m)) and odd(rshft(16#8421, m)) then i := i + 1;
  m := 0;
  if odd(next(n)) then m := 9 else m := 1;
  writeln(n:1, ' ', ord(odd(next(n - 1))):1, ' ', i:1, ' ', m:1);
  t := 'abch';
  bytes(t, 'x');
end;
