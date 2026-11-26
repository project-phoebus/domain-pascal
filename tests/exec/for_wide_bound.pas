{ Execution test (codegen-patterns 7.4): a word index to a longword
  unsigned bound counts on the bound's low word with no empty test
  (Reported by ../source: SR10.2 /com/lst, `for nest := 0 to max_lev`,
  max_lev a `linteger`: its low word into the count, a word `dbf`); and
  an integer32 index from 1 to a run-time bound guards with `bmi` (lst's
  zero 0x822A `subq.l #1; bmi`), an empty range running no pass.

  call: FWB_$RUN l:3 l:4
  call: FWB_$RUN l:0 l:0
  call: FWB_$RUN l:5 l:-2
  expect:
    10
    4
    1
    0
    21
    0
}
module fwb;
%include 'exec.ins.pas';

type linteger = 0..2147483647;

procedure fwb_$run(m: linteger; n: integer32); options(val_param);
var i: integer; k: integer32; s: integer32;
begin
  s := 0;
  for i := 0 to m do s := s + i + 1;
  exec_$logv_l(s);
  s := 0;
  for k := 1 to n do s := s + 1;
  exec_$logv_l(s);
end;
