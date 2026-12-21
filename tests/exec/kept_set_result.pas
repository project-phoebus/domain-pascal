{ Execution test (bead domain-pascal-4kg78; golden calls/kept_set_result):
  set operations on the results of two and three calls, in one statement
  and in a condition.

  call: KSR_$RUN
  expect:
    18
    2
    16
    22
    1
}
module ksr;
%include 'exec.ins.pas';
type
  s_t = set of 0..31;

function g(k: integer): s_t; options(val_param);
begin
  if k = 0 then g := [1]
  else if k = 1 then g := [1, 4]
  else g := [2];
end;

procedure ksr_$run;
var
  r: s_t;
begin
  r := g(0) + g(1);
  exec_$log_l(integer32(r));
  r := g(0) * g(1);
  exec_$log_l(integer32(r));
  r := g(1) - g(0);
  exec_$log_l(integer32(r));
  r := g(0) + g(1) + g(2);
  exec_$log_l(integer32(r));
  if g(0) * g(2) = [] then
    exec_$log_l(1)
  else
    exec_$log_l(0);
end;
