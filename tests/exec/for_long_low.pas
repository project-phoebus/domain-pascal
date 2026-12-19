{ Execution test: an `integer' index's longword bound is read as its low
  word on the m68k, as the original compiler reads it (DIR_$FIND_UID
  0xE4E46A `move.w (0x155a,A5),D0' for a longword at 0x1558;
  codegen-patterns 7.4, "A longword bound"): 65538 counts 2.  Other targets
  run the passes the bounds' values name (reference-clarifications 47, the
  owner's answer; exec-a64/for_exact), so the test is skipped there.

  call: FORLL_$UPTO l:3
  call: FORLL_$UPTO l:65538
  call: FORLL_$UPTO l:65536
  expect:
    3
    2
    0
}
module forll;
%include 'exec.ins.pas';

procedure forll_$upto(n: integer32); options(val_param);
var
  i: integer;
  c: integer32;
begin
  c := 0;
  for i := 1 to n do
    c := c + 1;
  exec_$log_l(c);
end;
