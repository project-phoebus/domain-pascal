{ Execution test: `--redundant-zero-test' (a per-unit build setting):
  the load of a chain of comparisons of one variable is tested with a
  `tst' before its comparison with 0, `move.l x,D0; tst.l D0; beq;
  cmpi.l #16,D0' (Reported by ../source: 8.7(10) /com/ppri do_it 0x825C;
  evidence/com/orcalls-tst-survey.txt).  The values are unchanged.

  dpc: --redundant-zero-test
  call: REDUNDANT_ZERO_TEST
  expect:
    mark 1
    mark 2
    mark 1
}
program redundant_zero_test;
%include 'exec.ins.pas';

var lo: integer32;

procedure check;
begin
  if (lo = 0) or (lo > 16) then exec_$mark(1) else exec_$mark(2);
end;

begin
  lo := 0;
  check;
  lo := 5;
  check;
  lo := 17;
  check;
end.
