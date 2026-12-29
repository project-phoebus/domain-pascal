{ Execution test (bead domain-pascal-6ta6j): eof and eoln of a `text' file,
  a variable and a `var f: text' parameter ("Eof", p. 4-73; "Eoln", p.
  4-75).  The runner's file reads the test's input.  Best effort, no kernel
  site.

  input: ab\nxyz\n
  call: EOF_TEXT
  expect:
    2
    3
    2 lines
    [names] closed
}
program eof_text;

var
  f: text;
  n: integer;

function width(var t: text): integer;
var
  c: char;
  k: integer;
begin
  k := 0;
  while not eoln(t) do begin
    read(t, c);
    k := k + 1;
  end;
  readln(t);
  width := k;
end;

begin
  open(f, 'names', 'OLD');
  reset(f);
  n := 0;
  while not eof(f) do begin
    writeln(width(f):1);
    n := n + 1;
  end;
  writeln(n:1, ' lines');
  close(f);
end.
