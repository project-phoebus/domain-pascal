{ Execution test (bead domain-pascal-qca0i): reset, read and readln of a
  `text' file variable ("Read, Readln", ref p. 4-155), in the
  form of SR10.2 /etc/netmain help 0x18E82..0x18EC2: pas_$reset(f, -1),
  pas_$read(3, f, line, 80), pas_$readln(f), pas_$close(f); then from the
  standard input beside it, and through a `var f: text' parameter.  The
  runner's file reads the test's input.  Best effort, no kernel site.

  input: Zonker\n12 Harris\n-7\n
  call: TEXT_READ
  expect:
    Zonker    |
    12| Harris   |
    -7
    [names] closed
}
program text_read;

var
  f: text;
  line: array[1..10] of char;
  n: integer;

procedure number(var t: text; out k: integer);
begin
  read(t, k);
end;

begin
  open(f, 'names', 'OLD');
  reset(f);
  readln(f, line);
  writeln(line, '|');
  number(f, n);
  write(n:1, '|');
  readln(f, line);
  writeln(line, '|');
  readln(n);
  writeln(n:1);
  close(f);
end.
