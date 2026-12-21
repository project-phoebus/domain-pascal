{ Execution test (bead domain-pascal-d172u; golden
  sets/constructor_const_long): a run-time constructor combined with a
  constant set of a longword, on either side.

  call: CCL_$RUN
  expect:
    0
    1
    0
    1
    1
    0
}
module ccl;
%include 'exec.ins.pas';
const
  keep_set = [3, 4, 16, 19];

function outside(i: integer): integer; internal;
begin
  if [i] - keep_set <> [] then outside := 1 else outside := 0;
end;

function apart(i: integer): integer; internal;
begin
  if [i - 1] * keep_set = [] then apart := 1 else apart := 0;
end;

function meets(i: integer): integer; internal;
begin
  if keep_set * [i] <> [] then meets := 1 else meets := 0;
end;

procedure ccl_$run;
begin
  exec_$log_w(outside(16));
  exec_$log_w(outside(5));
  exec_$log_w(apart(20));
  exec_$log_w(apart(19));
  exec_$log_w(meets(19));
  exec_$log_w(meets(31));
end;
