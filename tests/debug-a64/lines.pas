{ tests/debug-a64/lines.pas - DWARF line information on aarch64
  (dpc -g; docs/aarch64.md, "Debug information").  tools/debugtest_a64.py
  compiles it with -g, checks the line rows dwarfdump prints, and, when
  lldb runs, breaks at a line, steps and reads the backtrace. }
program lines;

var
  i: integer;
  total: integer32;

%include 'square.ins.pas';

function sum_to(n: integer): integer32;
var
  k: integer;
  s: integer32;

  procedure add(v: integer32);
  begin
    s := s + v;
  end;

begin
  s := 0;
  for k := 1 to n do
    add(square(k));
  sum_to := s;
end;

begin
  total := 0;
  for i := 1 to 3 do
    total := total + i;
  total := total + sum_to(4);
  writeln('total = ', total:1);
end.
