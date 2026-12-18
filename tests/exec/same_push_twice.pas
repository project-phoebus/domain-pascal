{ Execution test (codegen-patterns 1.5, "The same push twice"; beads
  domain-pascal-m3vl, domain-pascal-g1g5): the second of two equal
  arguments copied from the stack.
  - addresses of a local, a field, an element, a module variable; the
    callee changes its first and reads its second, the same object;
  - longword and word values, three in a row;
  - equal pushes apart, and equal operands after a change between calls.

  call: SAME_PUSH_TWICE_$RUN
  expect:
    12 12
    24 24
    36 36
    48 48
    70007 70007 70007 -5 -5
    9 70007 9
    70008 70008 70008 -6 -6
}
module same_push_twice;

type
  r_t = record x: integer; l: integer32; w: integer; end;
  p_t = ^r_t;

var
  pad: integer32;
  g: integer32;
  rec: r_t;
  tab: array [1..4] of integer32;

procedure twice(var a: integer32; var b: integer32);
begin
  a := a + 2;
  b := b * 2;
  writeln(a:1, ' ', b:1);
end;

procedure vals(a, b, c: integer32; d, e: integer); options(val_param);
begin
  writeln(a:1, ' ', b:1, ' ', c:1, ' ', d:1, ' ', e:1);
end;

procedure three(a, b, c: integer32); options(val_param);
begin
  writeln(a:1, ' ', b:1, ' ', c:1);
end;

procedure calls(q: p_t; i: integer); options(val_param);
var
  l: integer32;
begin
  l := 4;
  twice(l, l);
  g := 10;
  twice(g, g);
  q^.l := 16;
  twice(q^.l, q^.l);
  tab[i] := 22;
  twice(tab[i], tab[i]);
  q^.l := 70007;
  q^.w := -5;
  vals(q^.l, q^.l, q^.l, q^.w, q^.w);
  g := 9;
  three(g, q^.l, g);
  q^.l := q^.l + 1;
  q^.w := q^.w - 1;
  vals(q^.l, q^.l, q^.l, q^.w, q^.w);
end;

procedure same_push_twice_$run;
begin
  calls(addr(rec), 3);
end;
