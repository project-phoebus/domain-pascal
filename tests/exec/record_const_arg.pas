{ Execution test: an integer constant transferred to a 4-byte record
  (`status_$t(16#CC0001)') is a constant of the record's type, passed by
  address from a code-section cell (codegen-patterns 1.5; Reported by
  ../source: SR10.2 /com/ios_test, cmd_$parse's status constants as
  cells, where dpc used a frame temporary).
  call: RECORD_CONST_ARG
  The routine here is internal (by value); golden
  expr/record_const_arg pins the cell of an extern call.
  expect:
    mark 1
    mark 3
}
program record_const_arg;
%include 'exec.ins.pas';

type st = packed record case integer of
       1: (fail: boolean; subsys: 0..127; modc: 0..255; code: integer);
       2: (all: integer32);
     end;

procedure show(in s: st);
begin
  if s.all = 16#CC0001 then exec_$mark(1)
  else if s.all = 0 then exec_$mark(3)
  else exec_$mark(2);
end;

begin
  show(st(16#CC0001));
  show(st(0));
end.
