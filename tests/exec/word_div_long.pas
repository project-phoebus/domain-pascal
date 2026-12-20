{ Execution test (codegen-patterns 8, "A word constant divided by a
  longword"; bead domain-pascal-92eiy): a word constant divided by an
  unsigned longword compares the two, then divides by the divisor's low
  word (`moveq #1,D1; cmp.l x,D1; bcc.s; clr.l D1; divu.w x+2,D1'), the
  quotient used as a word and as a longword; divisors below, at and above
  the dividend, and one above 65535 (a divisor whose low word is 0 traps in
  the original too, so none is used).

  call: WDL_$T w:1
  expect:
    1
    0
    0
    1024
    341
    1
    0
    0
}
module wdl;
%include 'exec.ins.pas';

type
  linteger = 0..2147483647;

var
  q: linteger;

function one_by(n: linteger): integer; options(val_param, internal);
begin
  one_by := 1 div n;
end;

procedure t(n: linteger); options(val_param, internal);
begin
  q := 1024 div n;
  exec_$log_l(q);
end;

procedure wdl_$t(x: integer); options(val_param);
var v: integer32;
begin
  v := one_by(1);
  exec_$log_l(v);
  v := one_by(2);
  exec_$log_l(v);
  v := one_by(70000);
  exec_$log_l(v);
  t(1);
  t(3);
  t(1024);
  t(1025);
  t(70000);
end;
