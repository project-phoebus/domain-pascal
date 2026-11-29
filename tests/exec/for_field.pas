{ Execution test: a record field as a `for' loop's index variable (ref
  "For", p. 4-88: "Any variable declared as an ordinal type"; Reported by
  ../source: db's dbcmds `for os_cmds_$data.asid := ...').
  call: FOR_FIELD
  expect:
    mark 55
    mark 6
}
program for_field;
%include 'exec.ins.pas';

var d: record asid: integer; n: integer; end;
    q: record x: record k: integer end; end;

begin
  d.n := 0;
  for d.asid := 1 to 10 do d.n := d.n + d.asid;
  exec_$mark(d.n);
  d.n := 0;
  for q.x.k := 9 downto 4 do d.n := d.n + 1;
  exec_$mark(d.n);
end.
