{ Execution test (Reported by ../source; bead domain-pascal-6ta6j): eof and
  eoln of the standard input, without an argument and with `input' ("Eof",
  p. 4-73; "Eoln", p. 4-75).  The heading's file list has no effect (ref
  2.2.1).  Best effort, no kernel site.

  input: ab\n\nxyz\n
  call: EOF_INPUT
  expect:
    [ab]
    []
    [xyz]
    3 5
}
program eof_input(input, output);

var
  c: char;
  lines, chars: integer;
  done: boolean;

begin
  lines := 0;
  chars := 0;
  while not eof do begin
    write('[');
    while not eoln(input) do begin
      read(input, c);
      write(output, c);
      chars := chars + 1;
    end;
    if eoln then
      writeln(output, ']');
    readln(input);
    lines := lines + 1;
  end;
  done := eof(input);
  if done then
    writeln(lines:1, ' ', chars:1);
end.
