{ Execution test (codegen-patterns 7.1; bead domain-pascal-y19y3): a
  function's result compared in a condition with a variable and a pointer
  result compared with nil, Rev 8.7(127): `cmp; s<cc> Dn; tst.b Dn' and the
  branch on the sign (SR10.2 /lib/streams 0xD378 `cmp.w (80,A4),D0; sne D2;
  tst.b D2; bpl', /lib/awslib 0x2798 `cmpa.w #0,A0; sne D2; tst.b D2; bpl').

  dpc: --compiler-revision=8.7.127
  call: CCF_$RUN -> l
  expect:
    => 1111111
}
module call_compare_forms;

type
  int_ptr_t = ^integer;

var
  cell: integer := 7;
  bound: integer := 7;
  lbound: integer32 := 100000;

function word_of(n: integer): integer; options(val_param);
begin
  word_of := cell + n;
end;

function long_of(n: integer): integer32; options(val_param);
begin
  long_of := 100000 + n;
end;

function ptr_of(n: integer): int_ptr_t; options(val_param);
begin
  if n = 0 then ptr_of := nil else ptr_of := addr(cell);
end;

function word_cases(in out r: integer32; limit: integer): integer;
  options(val_param);
var
  i: integer;
begin
  if word_of(0) = bound then r := r + 1;
  if word_of(1) <= limit then r := r + 5 else r := r + 10;
  i := 0;
  while word_of(i) < limit + 3 do i := i + 1;
  if i = 3 then r := r + 100;
  if limit > word_of(0) then r := r + 5000 else r := r + 1000;
  word_cases := i;
end;

function ccf_$run: integer32;
var
  r: integer32;
  k: integer;
begin
  r := 0;
  k := word_cases(r, 7);
  if long_of(-1) >= lbound then r := r + 50000 else r := r + 10000;
  if ptr_of(0) = nil then r := r + 100000;
  if ptr_of(1) <> nil then r := r + 1000000;
  if (k = 3) and then (ptr_of(1) = nil) then r := r + 7;
  ccf_$run := r;
end;
