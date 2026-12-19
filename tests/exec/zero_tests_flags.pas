{ Execution test (codegen-patterns 7.1, "A computed value against 0"; beads
  domain-pascal-3a6j, domain-pascal-4r33): values tested against 0 on the
  flags of the operation that formed them, `>' and `<=' too, and a
  remainder by a word tested as the word it is.

  call: ZT_$SHIFT l:-9 w:-9 -> w
  call: ZT_$SHIFT l:3 w:7 -> w
  call: ZT_$SHIFT l:8 w:8 -> w
  call: ZT_$SHIFT l:-3 w:-7 -> w
  call: ZT_$AND w:-32768 w:-1 -> w
  call: ZT_$AND w:5 w:2 -> w
  call: ZT_$AND w:5 w:4 -> w
  call: ZT_$REM l:100000 w:1000 -> w
  call: ZT_$REM l:100001 w:1000 -> w
  call: ZT_$REM l:-100001 w:1000 -> w
  call: ZT_$REM l:65536 w:-32768 -> w
  call: ZT_$REM l:98303 w:-32768 -> w
  expect:
    => 0
    => 0
    => 17
    => 0
    => 16
    => 1
    => 34
    => 1
    => 34
    => 16
    => 1
    => 34
}
module zero_tests_flags;

define zt_$shift, zt_$and, zt_$rem;

function zt_$shift(in l: integer32; in w: integer): integer; options(val_param);
var q: integer32; c, r: integer;
begin
  r := 0;
  q := l div 4;
  if q > 0 then r := r + 1;
  c := w div 8;
  if c > 0 then r := r + 16;
  zt_$shift := r;
end;

function zt_$and(in a: integer; in b: integer): integer; options(val_param);
var r: integer;
begin
  r := 0;
  if (a & b) = 0 then r := r + 1;
  if (a & b) > 0 then r := r + 2;
  if (a & b) < 0 then r := r + 16;
  if not ((a & b) <= 0) then r := r + 32;
  zt_$and := r;
end;

function zt_$rem(in l: integer32; in w: integer): integer; options(val_param);
var r: integer;
begin
  r := 0;
  if l mod w = 0 then r := r + 1;
  if l mod w > 0 then r := r + 2;
  if l mod w < 0 then r := r + 16;
  if not (l mod w <= 0) then r := r + 32;
  zt_$rem := r;
end;
