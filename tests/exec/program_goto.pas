{ Execution test (codegen-patterns 6, "A `goto` to the program body";
  ../source evidence/com/siotf, wait_ack's `goto LEAVE'): a non-local
  `goto' (ref "Goto", p. 4-97) from a program's routine to a label of the
  program body, the routines on the call paths to it nested in the body
  for their static links: wait_ack and say_hello, called by a sibling,
  take the body's frame in A1, rcv and eot, called only by the body, read
  their saved frame pointer; other is left alone.  Each run of the body
  leaves from another depth: from say_hello called by the body, from
  say_hello called by rcv inside its `for', from eot, then not at all.
  After the label the unit's data reads as it was before the call.  Best
  effort.
  call: PROGRAM_GOTO
  call: PROGRAM_GOTO
  call: PROGRAM_GOTO
  call: PROGRAM_GOTO
  warns: best effort (not byte-identical): a non-local `goto`
  expect:
    mark 1
    mark 1000
    mark 1
    mark 2
    mark 3
    mark 2003
    mark 1
    mark 2
    mark 3
    mark 4
    mark 99
    mark 5
    mark 3010
    mark 1
    mark 2
    mark 3
    mark 4
    mark 99
    mark 5
    mark 110
    mark 4110
}
program program_goto;
%include 'exec.ins.pas';

label leave;

var round: integer := 0;
    stop, n: integer;

function wait_ack(k: integer): boolean;
begin
  exec_$mark(k);
  if k = stop then goto leave;
  wait_ack := true;
end;

procedure say_hello(k: integer);
begin
  if wait_ack(k) then n := n + k;
end;

procedure rcv;
var j: integer;
begin
  for j := 1 to 2 do say_hello(j + 2);
  exec_$mark(99);
end;

procedure eot;
begin
  if wait_ack(5) then n := n + 100;
end;

procedure other(k: integer);
begin
  exec_$mark(k);
end;

begin
  round := round + 1;
  stop := 2 * round - 1;
  n := 0;
  say_hello(1);
  say_hello(2);
  rcv;
  eot;
  other(n);
leave:
  other(round * 1000 + n);
end.
