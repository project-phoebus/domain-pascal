{ Execution test (codegen-patterns 8, "One bit inverted in memory"; bead
  domain-pascal-7di7): `x := xor(x, bit)' and `r.b := not r.b' done in
  memory (DIR_$MAP_PAGE 0xE4B37C `bchg #0,(31,A0)', /lib/gprlib 0x646DE
  `bchg #5,(-79,A6)', 0x21C58 `eori.l').
  - words and longwords through a pointer, in the frame and in the unit's
    data, bits of both bytes, twice back to the first value;
  - a constant of more than one bit;
  - a local held in a register;
  - booleans of a packed record, their neighbours kept, and one copied
    inverted into another.

  call: FLIP_ONE_BIT_$RUN
  expect:
    4 261 5 -32763
    65541 5 -2147483643
    250 6 5
    1 0 1 37
    0 1 1 37
    1 1 0 37
}
module flip_one_bit;

type
  box_t = record a: integer; b: integer; l: integer32; end;
  box_ptr_t = ^box_t;
  ctl_t = packed record
    hi: 0..1023;
    x: boolean;
    y: boolean;
    z: boolean;
    lo: 0..7;
  end;

var
  g: box_t;
  gc: ctl_t;

procedure show(in c: ctl_t);
begin
  writeln(ord(c.x):1, ' ', ord(c.y):1, ' ', ord(c.z):1, ' ', c.hi + c.lo:1);
end;

procedure words(p: box_ptr_t); options(val_param);
var
  b: box_t;
  n: integer;
begin
  b.a := 5; b.b := 5; n := 5; g.a := 5;
  p^.b := 5;
  p^.b := xor(p^.b, 1);
  write(p^.b:1, ' ');
  b.a := xor(b.a, 256);
  g.a := xor(g.a, 16);
  g.a := xor(g.a, 16);
  n := xor(n, 16#8000);
  writeln(b.a:1, ' ', g.a:1, ' ', n:1);
  p^.l := 5; b.l := 5; g.l := 5;
  p^.l := xor(p^.l, 16#10000);
  g.l := xor(g.l, 2);
  g.l := xor(g.l, 2);
  b.l := xor(b.l, 16#80000000);
  writeln(p^.l:1, ' ', g.l:1, ' ', b.l:1);
  p^.b := xor(b.b, 255);
  g.b := xor(b.b, 3);
  writeln(p^.b:1, ' ', g.b:1, ' ', b.b:1);
end;

procedure flip_one_bit_$run;
var
  b: box_t;
  c: ctl_t;
begin
  words(addr(b));
  c.hi := 32; c.lo := 5; c.x := false; c.y := false; c.z := true;
  c.x := not c.x;
  show(c);
  gc := c;
  gc.x := not gc.x;
  gc.y := not gc.y;
  show(gc);
  c.y := not gc.x;
  c.z := not c.z;
  show(c);
end;
