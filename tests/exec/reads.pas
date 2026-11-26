{ Execution test (bead domain-pascal-54tf; owner 2026-11-26): read and
  readln from the standard input ("Read, Readln", p. 4-155), calls of
  the run time's PAS_$READ (the format word, the file, the item's
  address, and `max` for a character array or varying string, the
  pushes stopping there as the image's do: SR10.2 /com/help `subq.l
  #2,SP; pea ch; move.l (-8,A5),-(SP); move.w #$0102,-(SP)`) and
  PAS_$READLN; in a program the file comes from its cell below the data
  base.  A char, an integer and an integer32 on one line, a character
  array (padded with blanks) and a varying string on the next lines.
  Best effort, no kernel site.

  input: y 12 -70000 rest\n Zonker\nHarris\n
  call: READS
  expect:
    y|  12|-70000
    Zonker    |
    Harris|6
}
program reads;

var ch: char;
    n: integer;
    l: integer32;
    a: array[1..10] of char;
    v: varying[20] of char;

begin
  read(ch, n, l);
  readln;
  read(input, ch);
  readln(a);
  readln(v);
  writeln('y|', n:4, '|', l:1);
  writeln(a, '|');
  writeln(v, '|', v.length:1);
end.
