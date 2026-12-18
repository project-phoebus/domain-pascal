{ Execution test (/lib/gprlib gap 122, bead domain-pascal-uz5e;
  codegen-patterns 8.9): a double compared with 0.0 by `stest` and its
  `abs` by `sabs`, the single's words on the accumulator the double is in,
  for each sign and 0.0, and a single's after a double's.

  call: DT_$RUN
  warns: best effort (not byte-identical)
  expect:
    1
    0
    -1
    5
    true
    false
    true
    -1
}
module double_tests;
%include 'exec.ins.pas';

procedure sign(in d: double);
begin
  if d = 0.0 then
    exec_$log_l(0)
  else if d < 0.0 then
    exec_$log_l(-1)
  else
    exec_$log_l(1);
end;

procedure dt_$run;
var
  a, b, d: double;
  s: real;
begin
  a := 2.5;
  b := 0.0;
  sign(a);
  sign(b);
  d := b - a;
  sign(d);
  exec_$log_l(trunc(abs(d) * 2.0));
  exec_$log_bool(abs(d) >= 2.5);
  exec_$log_bool(abs(d) > 2.5);
  { a single's after a double's }
  s := d;
  exec_$log_bool(abs(s) = 2.5);
  if s < 0.0 then
    exec_$log_l(-1);
end;
