{ Execution test (bead domain-pascal-sr0t, domain-c's gap 21): a nested
  routine passed as a routine parameter leaves its caller by a non-local
  `goto' into the routine that passed it.

  call: NESTED_PARAM_GOTO_$RUN w:3
  expect:
    33
    3
}
module nested_param_goto;
%include 'exec.ins.pas';

procedure walk(procedure p(n: integer32); options(val_param); k: integer); options(val_param);
var
  i: integer;
begin
  for i := 1 to k do
    p(i);
end;

procedure nested_param_goto_$run(count: integer); options(val_param);
label
  9;
var
  sum, calls: integer32;

  procedure leave(n: integer32); options(val_param);
  begin
    calls := calls + 1;
    if n = count then begin
      sum := 33;
      goto 9;
    end;
  end;

begin
  calls := 0;
  walk(leave, 5);
  sum := 0;
9:
  exec_$log_l(sum);
  exec_$log_l(calls);
end;
