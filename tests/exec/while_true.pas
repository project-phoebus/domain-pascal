{ Execution test: `while true' compiled as `repeat ... until false', a
  loop with no test (codegen-patterns 7.2; Reported by ../source:
  /com/ios_test's source rewritten for it).  Best effort.
  call: WHILE_TRUE
  warns: best effort (not byte-identical): `while true`
  expect:
    mark 6
}
program while_true;
%include 'exec.ins.pas';

var i: integer;

begin
  i := 0;
  while true do begin
    i := i + 1;
    if i > 5 then exit;
  end;
  exec_$mark(i);
end.
