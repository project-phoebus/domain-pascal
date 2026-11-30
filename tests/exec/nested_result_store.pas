{ Execution test: a nested procedure assigning its enclosing function's
  result (Reported by ../source: db's fp, bad_spec's `get_fp_input :=
  false' as `clr.b (-0x1B0,A2)' through the static link); the function
  keeps its result in its frame slot and loads it at its exits.
  call: NESTED_RESULT_STORE
  warns: best effort (not byte-identical): assigning an enclosing function's result from a nested routine
  expect:
    mark 1
    mark 0
    mark 0
}
program nested_result_store;
%include 'exec.ins.pas';

function get_input(k: integer): boolean;
var x: integer;

  procedure bad_spec;
  begin
    get_input := false;
  end;

begin
  get_input := true;
  x := k;
  if x < 0 then begin
    bad_spec;
    return;
  end;
  if x > 10 then bad_spec;
end;

begin
  exec_$mark(ord(get_input(5)));
  exec_$mark(ord(get_input(-1)));
  exec_$mark(ord(get_input(20)));
end.
