{ Execution test (bead domain-pascal-4ijak): a plain `and'/`or' of a
  boolean variable held in a register and a boolean function's own result
  (codegen-patterns 7.1; /etc/netmain 0x9318 `and.b D2,D0'): the variable
  must outlive the call, with few and with many others held beside it,
  and as a parameter.

  call: AND_OR_HELD_$RUN w:1
  call: AND_OR_HELD_$RUN w:3
  expect:
    4
    0
    6
    0
    7
    3
    13
    2
}
module and_or_held;
%include 'exec.ins.pas';

{ whether n is odd; uses every scratch register it can }
function isodd(n: integer): boolean; options(val_param);
var
  a, b, c, d: integer;
begin
  a := n * 3;
  b := a + n;
  c := b * a - n;
  d := c + b * 7;
  isodd := (n & 1) <> 0;
  if a + b + c + d = 12345 then isodd := false;
end;

function small(k: integer): integer; internal;
var
  a: boolean;
  r: integer;
begin
  r := 0;
  a := k > 2;
  if a and isodd(k) then r := r + 1;
  if a or not isodd(k) then r := r + 2;
  if not a then r := r + 4;
  if a and not isodd(k + 1) then r := r + 4;
  small := r;
end;

function param(a: boolean; k: integer): integer; internal;
var
  r: integer;
begin
  r := 0;
  if a and isodd(k) then r := r + 1;
  if a or isodd(k + 1) then r := r + 2;
  param := r;
end;

function many(k: integer): integer; internal;
var
  a, b, c, d, e, f, g, h: boolean;
  r: integer;
begin
  r := 0;
  a := k > 2;
  b := k > 0;
  c := k > 1;
  d := k < 2;
  e := k = 3;
  f := k <> 3;
  g := k >= 1;
  h := k <= 1;
  if a and isodd(k) then r := r + 1;
  if b and isodd(k) then r := r + 2;
  if c and not isodd(k) then r := r + 100;
  if d and isodd(k) then r := r + 4;
  if e and isodd(k) then r := r + 8;
  if f and isodd(k + 1) then r := r + 100;
  if g and h then r := r + 0;
  if a and b and c and e and isodd(k) then r := r + 2;
  if d and f and h and isodd(k) then r := r + 0;
  many := r;
end;

function loop(k: integer): integer; internal;
var
  more: boolean;
  n: integer;
begin
  n := 0;
  more := k > 1;
  while more and isodd(k) do begin
    n := n + 1;
    more := n < 2;
  end;
  loop := n;
end;

procedure and_or_held_$run(k: integer); options(val_param);
begin
  exec_$log_w(small(k));
  exec_$log_w(param(k > 2, k));
  exec_$log_w(many(k));
  exec_$log_w(loop(k));
end;
