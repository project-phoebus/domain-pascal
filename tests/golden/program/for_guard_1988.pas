{ Golden: codegen-patterns 7.4, "The guard by compiler date": under
  --compiler-date before 1988-08-16 a word `for' loop from 1 to a run-time
  bound tests the count after the `subq' (Reported by ../source: SR10.2
  /com/siotf convert 0x835C `subq.w #1,D1; tst.w D1; bmi.s', linked
  1988-04-07; ulkob 0x84EE, fst 0x828A); later builds and the kernel branch
  on the `subq' (lvolfs 0x8388, linked 1988-08-16). }
program for_guard_1988;

var n: integer;

procedure put(in k: integer); extern;

procedure each;
var i: integer;
begin
  for i := 1 to n do put(i);
end;

begin
  each;
end.
