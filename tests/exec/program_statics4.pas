{ Execution test (beads domain-pascal-46wh, -2w9l): a program body with
  a label and a `goto` holds its variables in registers too (/com/lvolfs,
  the failure branch jumping to the outer loop's step: free D3, total D2,
  j D4); and an M$ARITH division by a word constant of a computed operand
  that holds an M$ARITH call (lvolfs 0x8794..0x87BA: `addq.l #5,D0; subq.l
  #2,SP; move.w #10,-(SP); move.l D0,-(SP)`).

  link: program_statics4.mod.pas
  call: PROGRAM_STATICS4
  call: PS4_$SUM -> l
  expect:
    => 22261
}
program program_statics4;

label 1;

var j, free, total, pct: integer32;

function ps4_$get(in k: integer32): integer32; extern;
procedure ps4_$put(in x: integer32); extern;

begin
  for j := 1 to 3 do begin
    free := ps4_$get(j);
    total := ps4_$get(j + 10);
    if free = 0 then goto 1;
    pct := (free * 1000 div total + 5) div 10;
    ps4_$put(pct);
    ps4_$put(free);
  1:
  end;
end.
