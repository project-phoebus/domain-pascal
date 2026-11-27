{ Execution test: a field of a function's record result that is the
  whole result, a packed status record's `all' (Reported by ../source:
  SR10.2 /com/send_alarm's send.pas, `pfm_$cleanup(crec).all <>
  pfm_$cleanup_set'): the result's register read as the field.  Best
  effort.
  call: CALL_RESULT_FIELD
  warns: best effort (not byte-identical): a field of a function's record result
  expect:
    mark 1
    mark 2
}
program call_result_field;
%include 'exec.ins.pas';

type st = packed record case integer of
       1: (fail: boolean; subsys: 0..127; modc: 0..255; code: integer);
       2: (all: integer32);
     end;

var n: integer32;

function f(v: integer32): st;
var r: st;
begin
  r.all := v;
  f := r;
end;

begin
  n := 0;
  if f(n).all = 0 then exec_$mark(1);
  n := 16#00010002;
  if f(n).all <> 0 then exec_$mark(2);
end.
