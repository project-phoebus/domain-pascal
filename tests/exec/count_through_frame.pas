{ Execution test (bead domain-pascal-0hax9; golden
  loops/count_through_frame): `for` counts that go through the frame, one
  loop after another and one in another, none run for a bound of 0, the
  bound changed in the body, word and longword.

  call: CTF_$RUN w:3 -> l
  call: CTF_$RUN w:0 -> l
  call: CTF_$RUN w:-2 -> l
  dpc: --compiler-revision=8.89
  warns: best effort
  expect:
    => 1836
    => 0
    => 0
}
module ctf;
var
  n: static integer := 0;
  m: static integer32 := 0;
  a: static array[1..2] of integer := [0, 0];

function ctf_$run(k: integer): integer32; options(val_param);
var
  i, j: integer;
  l, t: integer32;
begin
  n := k; m := k; a[2] := k;
  t := 0;
  for i := 1 to n do begin
    t := t + i;                         { 6 }
    for j := 1 to n do t := t + 10;     { 90 }
  end;
  for i := 1 to n do begin
    n := 1;                             { 3 passes: the bound is read once }
    t := t + 100;                       { 300 }
  end;
  for l := 1 to m do
    for i := 1 to a[2] do
      t := t + 160;                     { 9 * 160 = 1440 }
  ctf_$run := t;
end;
