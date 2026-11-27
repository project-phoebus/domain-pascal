{ Golden: codegen-patterns 1.5, constants passed by address: an integer
  constant transferred to a 4-byte record (`status_$t(16#CC0001)') is a
  code-section cell, `pea (d,PC)' (Reported by ../source: SR10.2
  /com/ios_test, cmd_$parse's status constants; dpc formerly used a
  frame temporary). }
module record_const_arg;
type status_t = packed record case integer of
       1: (fail: boolean; subsys: 0..127; modc: 0..255; code: integer);
       2: (all: integer32);
     end;
procedure f(in s: status_t); extern;
procedure p;
begin
  f(status_t(16#CC0001));
end;
