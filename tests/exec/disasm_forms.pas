{ Execution test (Reported by ../source: db's disasm library): a
  computed set of more than a longword compared with [] (`s * [0..15] <>
  []', format_register_list), and a signed byte `case' selector (a
  packed -128..127 field, `case w0.disp of 0: ... -1:').
  call: DISASM_FORMS
  warns: best effort (not byte-identical): comparing a computed set of more than a longword
  expect:
    mark 1
    mark 0
    mark 1
    mark 2
    mark 3
}
program disasm_forms;
%include 'exec.ins.pas';

type w_t = packed record disp: -128..127; x: 0..255; end;
var s: set of 0..47; w0: w_t;

function sel: integer;
begin
  case w0.disp of
    0: sel := 1;
    -1: sel := 2;
    otherwise sel := 3;
  end;
end;

begin
  s := [3, 40];
  exec_$mark(ord(s * [0..15] <> []));
  s := [20, 40];
  exec_$mark(ord(s * [0..15] <> []));
  w0.disp := 0;
  exec_$mark(sel);
  w0.disp := -1;
  exec_$mark(sel);
  w0.disp := 5;
  exec_$mark(sel);
end.
