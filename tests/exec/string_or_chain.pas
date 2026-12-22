{ Execution test (bead domain-pascal-tpvnc): plain `or' and `and' chains of
  string comparisons in program forms are jumping code, the last one written
  first (SR10.2 /usr/apollo/bin/dial_server_request get_port
  0x84CE..0x8502): each member alone decides, none does, and beside a
  compared integer and under `not'.

  dpc: --program-forms --compiler-revision=8.6.12
  call: STRING_OR_CHAIN_$RUN
  expect:
    1
    1
    1
    0
    10
    20
    30
    0
}
module string_or_chain;
%include 'exec.ins.pas';

type
  name_t = array [1..80] of char;
var
  a, b, c, d: name_t;

function any(in s: name_t): integer;
begin
  if (a = s) or (b = s) or (c = s) then any := 1
  else any := 0;
end;

function mixed(in s, t: name_t; n: integer): integer;
begin
  mixed := 0;
  if (a = s) and (b = t) and (n = 3) then mixed := 10
  else if not ((a = s) or (c <> t)) then mixed := 20
  else if (n = 5) or (a <> s) and (b = t) then mixed := 30;
end;

procedure string_or_chain_$run;
begin
  a := 'one';
  b := 'two';
  c := 'three';
  d := 'four';
  exec_$logv_w(any(a));
  exec_$logv_w(any(b));
  exec_$logv_w(any(c));
  exec_$logv_w(any(d));
  exec_$logv_w(mixed(a, b, 3));
  exec_$logv_w(mixed(b, c, 0));
  exec_$logv_w(mixed(d, b, 0));
  exec_$logv_w(mixed(a, b, 4));
end;
