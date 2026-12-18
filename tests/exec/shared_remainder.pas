{ Execution test (/lib/gprlib gap 174, bead domain-pascal-6urx;
  codegen-patterns 8): a longword's remainder by a word compared with
  constants, as a word, shared by the operands of an `and' or `or', under
  `not', in a `while' and as a value; negative remainders, constants no
  remainder equals, and a divisor in a variable.

  call: SR_$RUN
  warns: best effort (not byte-identical)
  expect:
    2
    3
    1
    4
    2
    4
    2
}
module shared_remainder;
%include 'exec.ins.pas';

function count_or(in lo, hi: integer32): integer; options(val_param);
var
  i: integer32;
  n: integer;
begin
  n := 0;
  for i := lo to hi do
    if (i mod 4 = 1) or (i mod 4 = 2) then n := n + 1;
  count_or := n;
end;

function count_and(in lo, hi: integer32): integer; options(val_param);
var
  i: integer32;
  n: integer;
begin
  n := 0;
  for i := lo to hi do
    if (i mod 5 > -3) and (i mod 5 < 1) and (i mod 5 <> -1) then n := n + 1;
  count_and := n;
end;

function count_not(in lo, hi: integer32; in d: integer): integer; options(val_param);
var
  i: integer32;
  n: integer;
  b: boolean;
begin
  n := 0;
  for i := lo to hi do begin
    b := (i mod d = 1) or (i mod d = 2);
    if not ((i mod d = 1) or (i mod d = 2)) then n := n + 1;
    if b and ((i mod d = 3) or (i mod d = 4)) then n := 100;
  end;
  count_not := n;
end;

procedure sr_$run;
var
  k: integer32;
begin
  exec_$log_l(count_or(100001, 100004));
  exec_$log_l(count_or(100001, 100005));
  exec_$log_l(count_and(-100004, -100001));
  exec_$log_l(count_and(-5, 5));
  exec_$log_l(count_not(70000, 70003, 4));
  exec_$log_l(count_not(0, 5, 3) + 2);
  k := 70003;
  while (k mod 7 <> 1) and (k mod 7 <> 5) do k := k - 1;
  exec_$log_l(k - 69999);
end;
