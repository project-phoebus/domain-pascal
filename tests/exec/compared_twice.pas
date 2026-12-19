{ A variable compared with a constant and again by the next term of a short
  circuit condition is loaded once (MMAP_$SET_WS_INDEX 0xE0D222, DISK_$READ
  0xE3CF64; bead domain-pascal-9kqn): every path gives the same answer, a
  later term that reads it again after other compares too.

  call: CT_$RUN
  expect:
    110000001
    1101100
    11101010
    1010
}
module ct;
%include 'exec.ins.pas';

var
  n: static integer := 7;
  s: static integer := 7;
  out: static array[1..4] of integer32 := [4 of 0];

procedure put(k: integer; b: boolean); options(val_param); internal;
begin
  out[k] := out[k] * 10;
  if b then
    out[k] := out[k] + 1;
end;

function outside(in f: integer): boolean;
begin
  if (f < 2) or else (f > n) then
    outside := true
  else
    outside := false;
end;

function chain(in f, g: integer): boolean;
begin
  if (g = 1) or else (f < 2) or else (f > n) or else (g > 8) then
    chain := true
  else
    chain := false;
end;

function nested(in f: integer; in g: integer): boolean;
begin
  if (f <> 3) and then ((f <> 1) or else (g <> s) or else (f = n - 6)) then
    nested := true
  else
    nested := false;
end;

function unsigned(in f: integer; in g: integer): boolean;
begin
  if (f > 3) and then (f <= g) and then (f <> 5) then
    unsigned := true
  else
    unsigned := false;
end;

procedure ct_$run;
var
  i: integer;
begin
  for i := 0 to 8 do
    put(1, outside(i));
  put(2, chain(5, 1)); put(2, chain(1, 5)); put(2, chain(5, 5));
  put(2, chain(8, 5)); put(2, chain(5, 9)); put(2, chain(2, 8));
  put(2, chain(7, 2));
  for i := 0 to 4 do
    put(3, nested(i, 7));
  n := 9;
  put(3, nested(1, 7)); put(3, nested(1, 6)); put(3, nested(3, 6));
  for i := 3 to 7 do
    put(4, unsigned(i, 6));
  for i := 1 to 4 do
    exec_$log_l(out[i]);
end;
