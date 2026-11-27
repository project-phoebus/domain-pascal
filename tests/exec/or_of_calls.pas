{ Execution test: in a program, an `if' on a plain `or' of boolean
  function calls is computed as a value, each result but the last kept
  in a frame temporary and combined from there (codegen-patterns 7.1;
  Reported by ../source: /com/dlf delete_file 0x8284 `move.b D0,(-2,A6);
  ...; or.b (-2,A6),D0', acl dolist_subs (-280,A6) reused).  Every call
  runs, in written order.
  call: OR_OF_CALLS
  expect:
    mark 1
    mark 2
    mark 3
    mark 100
    mark 1
    mark 2
    mark 3
    mark 200
}
program or_of_calls;
%include 'exec.ins.pas';

var hit: integer;

function g(n: integer): boolean;
begin
  exec_$mark(n);
  g := n = hit;
end;

begin
  hit := 2;
  if g(1) or g(2) or g(3) then exec_$mark(100) else exec_$mark(101);
  hit := 0;
  if not (g(1) or g(2) or g(3)) then exec_$mark(200) else exec_$mark(201);
end.
