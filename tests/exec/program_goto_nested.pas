{ Execution test (codegen-patterns 6, "A `goto` to the program body"): a
  routine nested in a program's routine calls a routine that leaves with a
  `goto' to the program body's label, the body's frame reaching the nested
  caller through its enclosing routine's link slot (../source: Apollo's
  SR10.2 /com/siorf, processfile's nested create_file).  The first run
  leaves from inner, the second runs through.  Best effort.
  call: PROGRAM_GOTO_NESTED
  call: PROGRAM_GOTO_NESTED
  warns: best effort (not byte-identical): a non-local `goto`
  expect:
    mark 7
    mark 1000
    mark 7
    mark 8
    mark 2002
}
program program_goto_nested;
%include 'exec.ins.pas';

label leave;

var round: integer := 0;
    n: integer;

procedure w(k: integer);
begin
  exec_$mark(k);
  if round = 1 then goto leave;
  n := n + 1;
end;

procedure outer;
  procedure inner;
  begin
    w(7);
    exec_$mark(8);
  end;
begin
  inner;
end;

begin
  round := round + 1;
  n := 0;
  outer;
  n := n + 1;
leave:
  exec_$mark(round * 1000 + n);
end.
