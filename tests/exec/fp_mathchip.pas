{ Real arithmetic as MC68881 instructions (`-cpu mathchip`; bead
  domain-pascal-ruojw): values held in FP2 up over statements and loops,
  in extended precision.

  digits: 0.5 has the digit 4 with 64 bits, 5 when y is stored as a double
  (../source evidence/lib/syslib.881/repro/ext_digits.pas).

  dpc: -cpu mathchip
  call: DIGITS
  call: ARITH
  call: LOOPS
  call: COMPARES
  call: SINGLES
  call: UNSIGNED
  call: TAKEN
  call: SEVERAL
  call: FALLBACK
  expect:
    4
    14
    35
    285714
    -5
    1
    45
    180
    9820
    10183
    -7
    85
    141421356
    702
    55
    3628800
    7
    1000000
    3659
    150
    312
    1
    0
    150
    1
    0
    10
    65535
    131071
    50
    12
    186
    1316
    2
    3375
    6
}
module fp_mathchip;
define digits, arith, loops, compares, singles, unsigned, taken, several, fallback;
%include 'exec.ins.pas';

type
  word_t = 0..65535;

function digit(in value: double; in scale: double): integer32;
var
  y: double;
begin
  y := abs(value);
  y := scale * y * 1.0E20;
  digit := trunc(y);
end;

procedure digits;
var
  t: double;
begin
  t := 1.0E-19;
  exec_$log_l(digit(0.5, t));
  t := 1.0;
  exec_$log_l(digit(1.5E-19, t));
end;

procedure arith;
var
  a, b, c: double;
begin
  a := 7.0;
  b := 2.0;
  c := a / b;
  exec_$log_l(trunc(c * 10.0));
  c := b / a;
  exec_$log_l(trunc(c * 1000000.0));
  c := b - a;
  exec_$log_l(trunc(c));
  c := a - b * 3.0;
  exec_$log_l(trunc(c));
  c := (a + b) * (a - b);
  exec_$log_l(trunc(c));
  c := (a + b) / (a - b);
  exec_$log_l(trunc(c * 100.0));
  c := 100.0 - c;
  exec_$log_l(trunc(c * 100.0));
  c := 1.0 / c;
  exec_$log_l(trunc(c * 1.0E6));
  c := -a;
  exec_$log_l(trunc(c));
  c := abs(c) + sqrt(2.25);
  exec_$log_l(trunc(c * 10.0));
  c := sqrt(b);
  exec_$log_l(trunc(c * 1.0E8));
  exec_$log_l(trunc(a) * 100 + trunc(b));
end;

{ A sum and a product over a loop, integers of both sizes. }
procedure loops;
var
  s, p: double;
  i: integer;
  l: integer32;
begin
  s := 0.0;
  p := 1.0;
  for i := 1 to 10 do begin
    s := s + i;
    p := p * i;
  end;
  exec_$log_l(trunc(s));
  exec_$log_l(trunc(p));
  l := 0;
  while p > 1.0 do begin
    p := p / 10.0;
    l := l + 1;
  end;
  exec_$log_l(l);
  l := 1000000;
  s := l;
  s := s * l;
  exec_$log_l(trunc(s / 1.0E6));
end;

procedure test(in x, y: double);
var
  z: double;
  n: integer32;
begin
  z := x - y;
  n := 0;
  if z < 0.0 then n := n + 1;
  if z <= 0.0 then n := n + 2;
  if z = 0.0 then n := n + 4;
  if z <> 0.0 then n := n + 8;
  if z >= 0.0 then n := n + 16;
  if z > 0.0 then n := n + 32;
  if x < y then n := n + 64;
  if x = y then n := n + 128;
  if (x > y) or (z = 1.0) then n := n + 256;
  if not (x >= y) then n := n + 512;
  { A plain `and` with the comparison on its right. }
  if (n > 0) and (x < y) then n := n + 1024;
  if (n > 0) and (0.0 > z) then n := n + 2048;
  exec_$log_l(n);
end;

procedure compares;
var
  b: boolean;
  x: double;
begin
  test(1.0, 2.0);
  test(2.0, 2.0);
  test(3.0, 2.0);
  x := 2.0;
  x := x * 1.5;
  b := x > 2.5;
  exec_$log_l(ord(b));
  b := x < 2.5;
  exec_$log_l(ord(b));
end;

procedure singles;
var
  a, b: real;
  d: double;
  i: integer;
begin
  i := 3;
  a := i;
  b := a / 2.0;
  exec_$log_l(trunc(b * 100.0));
  a := 1.0E-8;
  b := 1.0 + a;
  if b = 1.0 then exec_$log_l(1) else exec_$log_l(0);
  d := 1.0E-8;
  d := 1.0 + d;
  if d = 1.0 then exec_$log_l(1) else exec_$log_l(0);
  b := d;
  exec_$log_l(trunc(b * 10.0));
end;

procedure unsigned;
var
  w: word_t;
  d: double;
begin
  w := 65535;
  d := w;
  exec_$log_l(trunc(d));
  d := d + 0.5;
  d := d * 2.0;
  exec_$log_l(trunc(d));
end;

procedure bump(in out x: double);
begin
  x := x + 1.0;
end;

{ A variable held whose address a call takes. }
procedure taken;
var
  x, y: double;
begin
  x := 2.0;
  x := x * x;
  y := x * 3.0;
  bump(x);
  x := x * 10.0;
  exec_$log_l(trunc(x));
  exec_$log_l(trunc(y));
end;

{ More of them than registers. }
procedure several;
var
  a, b, c, d, e, f, g, h: double;
  i: integer;
begin
  i := 1;
  a := i;
  b := a + 1.0;
  c := b + a;
  d := c + a;
  e := d + a;
  f := e + a;
  g := f + a;
  h := g + a;
  a := (a + b) * (c + d) + (e + f) * (g + h);
  exec_$log_l(trunc(a));
  h := ((a + b) * (c + d)) / ((e - f) * (g - h));
  exec_$log_l(trunc(h));
end;

{ `round` and `**` stay the interpreter's, with a variable held. }
procedure fallback;
var
  x, y: double;
begin
  x := 3.0;
  x := x * 0.5;
  y := x * x;
  exec_$log_l(round(x));
  x := x ** 3.0;
  exec_$log_l(trunc(x * 1000.0));
  exec_$log_l(round(y + x));
end;
