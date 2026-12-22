{ Execution test (codegen-patterns 7.1, "Plain `and'/`or' under Rev
  8.7.127"; bead domain-pascal-tpvnc): conditions of plain `and'/`or' as
  the whole condition, under `not', of booleans alone, with calls and as
  members of `and then'/`or else' chains, each over every combination of
  three inputs: the same truth whichever operands are tested first.

  dpc: --compiler-revision=8.7.127

  call: AND_OR_REV8_7_127_$RUN
  expect:
    1036
    5134
    22
    5078
    134
    486
    2690
    3043
}
module and_or_rev8_7_127;

%include 'exec.ins.pas';

var
  n: integer;

function is_one(k: integer): boolean;
begin
  is_one := k = 1;
end;

function same(k: integer): integer;
begin
  same := k;
end;

procedure bit(k: integer); options(val_param);
begin
  n := n + lshft(1, k);
end;

procedure try(a, b, c: integer); options(val_param);
var
  x, y, z: boolean;
begin
  x := a = 1;
  y := b = 1;
  z := c = 1;
  n := 0;
  if (a = 1) and (b = 1) and (c = 1) then bit(0);
  if (a = 1) or (b = 1) or (c = 1) then bit(1);
  if not ((a = 1) and (b = 1)) then bit(2);
  if not ((same(a) = 1) or (b = 1)) then bit(3);
  if not x and y then bit(4);
  if is_one(a) and z then bit(5);
  if ((a = 1) or y) and then (c = 1) then bit(6);
  if (a = 1) or else ((b = 1) and z) or else (c = 5) then bit(7);
  if (c = 1) and then ((a = 1) or (b = 1)) then bit(8);
  if ((a = 1) and (b = 1)) or ((b = 1) and (c = 1)) then bit(9);
  if not (x or y) and then not ((c = 1) and (same(b) = 1)) then bit(10);
  if (same(a) = 1) and (b = 1) then bit(11);
  while not ((a = 1) or not z) do begin
    a := 1;
    bit(12);
    end;
  exec_$logv_w(n);
end;

procedure and_or_rev8_7_127_$run;
begin
  try(0, 0, 0);
  try(0, 0, 1);
  try(0, 1, 0);
  try(0, 1, 1);
  try(1, 0, 0);
  try(1, 0, 1);
  try(1, 1, 0);
  try(1, 1, 1);
end;
