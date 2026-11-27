{ Execution test (codegen-patterns 6, "A `goto` to the program body"): a
  routine nested in a program routine leaves with a `goto' to the program
  body's label (Reported by ../source: /usr/apollo/bin/emt, Apollo's
  emt.pas line 1436, term_timeout nested in process_terminator, `goto
  LOCAL_MODE').  The first run leaves from inner, the second runs
  through.  Best effort.
  call: PROGRAM_GOTO_DEEP
  call: PROGRAM_GOTO_DEEP
  warns: best effort (not byte-identical): a non-local `goto`
  expect:
    mark 7
    mark 1000
    mark 7
    mark 8
    mark 9
    mark 2001
}
program program_goto_deep;
%include 'exec.ins.pas';

label leave;

var round: integer := 0;
    n: integer;

procedure outer;
  procedure inner;
  begin
    exec_$mark(7);
    if round = 1 then goto leave;
    exec_$mark(8);
  end;
begin
  inner;
  exec_$mark(9);
  n := n + 1;
end;

begin
  round := round + 1;
  n := 0;
  outer;
leave:
  exec_$mark(round * 1000 + n);
end.
