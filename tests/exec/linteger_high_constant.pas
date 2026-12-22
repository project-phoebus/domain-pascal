{ Execution test (bead domain-pascal-j4ywi): a `linteger' compared with a
  constant whose sign bit is set is compared unsigned, /lib/awslib 0xCC62
  `cmpi.l #-16,(-24,A6); bcc' for `t.high < 16#FFFFFFF0' (codegen-patterns,
  "Link-test long tail").  An integer32 stays signed: the constant is a
  negative number (ref 3.4 NOTE, p. 3-10).  A constant written negative,
  `t > -1', is signed too: always true (ref p. 9-32).
  call: LHC_$LT l:5 l:5
  call: LHC_$LT l:0x7fffffff l:-1
  call: LHC_$LT l:-16 l:-16
  call: LHC_$LT l:-20 l:-20
  warns: best effort (not byte-identical): comparing with a constant outside the other operand's type
  expect:
    mark 1
    mark 3
    mark 5
    mark 8
    mark 9
    mark 1
    mark 3
    mark 5
    mark 6
    mark 8
    mark 9
    mark 2
    mark 3
    mark 9
    mark 1
    mark 3
    mark 5
    mark 7
    mark 9
}
module lhc;
%include 'exec.ins.pas';
type linteger = 0..2147483647;

procedure lhc_$lt(t: linteger; i: integer32); options(val_param);
const top = 16#FFFFFFF0;
begin
  if t < 16#FFFFFFF0 then exec_$mark(1);
  if t >= top then exec_$mark(2);
  if t <= 16#FFFFFFF0 then exec_$mark(3);
  if t > 16#FFFFFFF0 then exec_$mark(4);
  if t < top then exec_$mark(5);
  if (i > 16#FFFFFFF0) and (i < 0) then exec_$mark(6);
  if i < 16#FFFFFFF0 then exec_$mark(7);
  if t > -1 then exec_$mark(8);
  exec_$mark(9);
end;
