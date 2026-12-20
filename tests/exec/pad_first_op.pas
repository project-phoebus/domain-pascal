{ Execution test (codegen-patterns 8, M$ARITH pads; bead
  domain-pascal-cn3ny): a word-divisor M$ARITH call whose dividend is
  computed after calls of its own takes its pad before the first operator
  after the last call (SR10.2 /sys/boot_shell clock_seconds 0x803148
  `move.l (A1),D2; subq.l #2,SP; sub.l D0,D2; lsl.l #8,D2; lsl.l #4,D2;
  move.w #15625,-(SP)'); the results check the stack.

  call: PFO_$T w:1
  warns: 2
  expect:
    262144
    323634
    131
    524287
}
module pfo;
%include 'exec.ins.pas';

function f(in c: integer32): integer32;
var
  q: integer32;
begin
  q := c div 250000;
  f := lshft(q, 16) + lshft(c - q * 250000, 12) div 15625;
end;

procedure pfo_$t(x: integer); options(val_param);
var v: integer32;
begin
  v := f(1000000);
  exec_$log_l(v);
  v := f(1234567);
  exec_$log_l(v);
  v := f(500);
  exec_$log_l(v);
  v := f(1999999);
  exec_$log_l(v);
end;
