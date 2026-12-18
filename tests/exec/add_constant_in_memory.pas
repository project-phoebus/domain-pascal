{ Execution test (codegen-patterns 8, "Adding a constant in memory"; beads
  domain-pascal-jpbl, domain-pascal-ws0h): `x := x + k' of objects in
  memory with the constant in a register, kept for the updates that follow
  (PACCT_$LOG 0xE5ACFE, AS_$INIT 0xE3154A), loaded again at another width
  (0xE59610).
  - words, longwords and bytes, both signs, carries past the low word and
    byte;
  - a variable held in a register between them;
  - a branch, a loop and a call between two updates with the constant,
    the first inside an `if' not taken;
  - a word and a constant whose low byte is 0, added to its high byte
    (/lib/gprlib 0x53796, 0x5FD98; bead domain-pascal-0m6i), with a carry
    out of the word.

  call: ADD_CONSTANT_IN_MEMORY_$RUN
  expect:
    65636 -100 116 -84
    1088 -1088 66560
    300 -1 97 4
    90 5120 5120
    0 30 7 1027
    -1023 -32767 32513 5
}
module add_constant_in_memory;

type
  box_t = record a, b: integer32; c, d: integer; ch: char; end;

var
  g: box_t;

procedure bump(var x: box_t);
begin
  x.a := x.a + 1024;
end;

procedure add_constant_in_memory_$run;
var
  b: box_t;
  i, n: integer;
  t: integer32;
begin
  b.a := 65536; b.b := 0; b.c := 16; b.d := 16;
  b.a := b.a + 100;
  b.b := b.b - 100;
  b.c := b.c + 100;
  b.d := b.d - 100;
  writeln(b.a:1, ' ', b.b:1, ' ', b.c:1, ' ', b.d:1);

  g.a := 64; g.b := -64; t := 65536;
  g.a := g.a + 1024;
  g.b := g.b - 1024;
  t := t + 1024;
  writeln(g.a:1, ' ', g.b:1, ' ', t:1);

  g.c := 200; g.d := 99; g.ch := 'A'; n := 1;
  g.c := g.c + 100;
  g.d := g.d - 100;
  g.ch := chr(ord(g.ch) + 32);
  n := n + 3;
  writeln(g.c:1, ' ', g.d:1, ' ', ord(g.ch):1, ' ', n:1);

  g.a := 0; g.b := 0; b.c := 0;
  for i := 1 to 5 do begin
    g.a := g.a + 1024;
    if i > 2 then b.c := b.c + 30;
    g.b := g.b + 1024;
    if i = 5 then begin
      g.a := g.a - 1024;
      bump(g);
    end;
  end;
  writeln(b.c:1, ' ', g.a:1, ' ', g.b:1);

  g.a := 0; g.b := 0; g.c := 7; g.d := 3;
  if n = 1 then g.a := g.a + 30;
  g.b := g.b + 30;
  if n = 1 then begin g.c := g.c + 1024; g.c := g.c + 1024; end;
  g.d := g.d + 1024;
  writeln(g.a:1, ' ', g.b:1, ' ', g.c:1, ' ', g.d:1);

  g.a := 5; g.c := 1; g.d := 1; b.c := -32767; b.d := 5;
  g.c := g.c - 1024;
  if n <> 0 then g.d := g.d + 16#8000;
  if n <> 0 then b.c := b.c - 256;
  writeln(g.c:1, ' ', g.d:1, ' ', b.c:1, ' ', b.d:1);
end;
