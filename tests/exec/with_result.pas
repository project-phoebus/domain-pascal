{ Execution test: `with f do' over a function's own record result inside
  it, and `with g(...) do' over a call's record result (Reported by
  ../source: db's eval find_add_symbol, asm's `with find_add_symbol(...)
  do').
  call: WITH_RESULT
  warns: best effort (not byte-identical): `with` over a call's record result
  expect:
    mark 1
    mark 7
    mark 0
}
program with_result;
%include 'exec.ins.pas';

type sym_t = record found: boolean; val: integer32; pad: array[1..10] of integer; end;

function find(k: integer): sym_t;
begin
  with find do begin
    found := k > 0;
    val := k;
  end;
end;

function use(k: integer): integer;
begin
  use := 0;
  with find(k) do
    if found then use := val;
end;

begin
  exec_$mark(use(1));
  exec_$mark(use(7));
  exec_$mark(use(-2));
end.
