{ Execution test: a held pointer read again in its own register under Rev
  8.89 (bead domain-pascal-nzt7b), where the pointer, the object or the
  register changes between the reads: the pointer stepped on from its own
  object, stored over between two reads, swapped with another, read again
  after a branch, and walked by a block copy while still needed.

  call: HPR_$TWICE -> l
  call: HPR_$STEP -> l
  call: HPR_$OVER -> l
  call: HPR_$SWAP -> l
  call: HPR_$BRANCH w:0 -> l
  call: HPR_$BRANCH w:1 -> l
  call: HPR_$COPY -> l
  call: HPR_$SUM w:3 -> l
  dpc: --compiler-revision=8.89
  expect:
    => 12
    => 123
    => 14
    => 3412
    => 12
    => 34
    => 1212
    => 9
}
module held_pointer_rev889;
type
  p_t = ^r_t;
  r_t = record a, b: integer32; next: p_t; end;
var
  g, h: p_t;
  r: array [1..3] of r_t;

procedure setup; internal;
begin
  r[1].a := 1; r[1].b := 2; r[1].next := addr(r[2]);
  r[2].a := 3; r[2].b := 4; r[2].next := addr(r[3]);
  r[3].a := 5; r[3].b := 6; r[3].next := nil;
  g := addr(r[1]); h := addr(r[2]);
end;

function join(x, y: integer32): integer32; options(val_param); internal;
begin
  join := lshft(x, 3) + lshft(x, 1) + y;
end;

procedure put(var q: p_t; p: p_t; x, y: integer32); options(val_param); internal;
begin
  q := p;
  q^.a := x;
  q^.b := y;
end;

{ 12: both fields through one load. }
function hpr_$twice: integer32; options(val_param);
begin
  setup;
  hpr_$twice := join(g^.a, g^.b);
end;

{ 1, 2, then 3 of the next: the pointer's last read loads itself. }
function hpr_$step: integer32; options(val_param);
var p: p_t; t: integer32;
begin
  setup;
  p := g;
  t := join(p^.a, p^.b);
  p := p^.next;
  hpr_$step := join(t, p^.a);
end;

{ 1 of the first, 4 of the second: the variable changes in between. }
function hpr_$over: integer32; options(val_param);
var t: integer32;
begin
  setup;
  t := g^.a;
  g := g^.next;
  hpr_$over := join(t, g^.b);
end;

{ 34 then 12. }
function hpr_$swap: integer32; options(val_param);
var t: p_t; x: integer32;
begin
  setup;
  t := g; g := h; h := t;
  x := join(g^.a, g^.b);
  hpr_$swap := join(join(x, h^.a), h^.b);
end;

{ The variable changes on one path. }
function hpr_$branch(n: integer): integer32; options(val_param);
var t: integer32;
begin
  setup;
  t := g^.a;
  if n <> 0 then begin g := h; t := g^.a; end;
  hpr_$branch := join(t, g^.b);
end;

{ The object copied by a block walk, its pointer read after; then stored
  through a `var` pointer. }
function hpr_$copy: integer32; options(val_param);
var s: r_t; t: integer32;
begin
  setup;
  s := g^;
  t := join(g^.a, s.b);
  put(h, addr(s), g^.a, g^.b);
  hpr_$copy := join(join(t, h^.a), s.b);
end;

{ 1 + 3 + 5 }
function hpr_$sum(n: integer): integer32; options(val_param);
var p: p_t; t: integer32;
begin
  setup;
  t := 0;
  p := g;
  while p <> nil do begin t := t + p^.a; p := p^.next; end;
  hpr_$sum := t;
end;
