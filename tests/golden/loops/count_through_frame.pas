{ codegen-patterns 7.4: under Rev 8.89 a `for` count up to a bound in the
  unit's data goes through the frame, `subq.w #1,D0; move.w D0,(-n,A6);
  bmi; move.w (-n,A6),Dc` (cc.a88k 0x5A412, 0x9C004), one slot for the
  loops of a routine; up to another unit's word (0x5AD4C) or through a
  pointer (0x2A512A) in a register.  The longword form is best effort:
  tests/exec/count_through_frame.pas. }
module count_through_frame;

type
  r_t = record a, n: integer; end;
var
  n: static integer := 3;
  p: static ^r_t;
  x: extern integer;

procedure g(i: integer); options(val_param); extern;

procedure words;
var
  i: integer;
begin
  for i := 1 to n do
    g(i);
  for i := 1 to n do
    g(5);
end;

procedure registers;
var
  i: integer;
begin
  for i := 1 to x do
    g(i);
  for i := 1 to p^.n do
    g(i);
end;
