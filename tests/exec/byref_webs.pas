{ Execution test: scalars passed by address and held in registers between
  the calls (codegen-patterns 12.5, "Locals passed by address"; bead
  domain-pascal-cjlr4): every call must see the value, and every read what
  the call left, with loops, branches, jumps, assigned parameters and a
  parameter a nested routine uses.

  call: T w:1 l:5
  call: T w:0 l:9
  call: T w:7 l:-3
  expect:
    106
    211
    428
    426
    528
    105
    726
    100
    200
    199
    299
    106
    11
    3
    6
    4
    1
    399
    5
    747
    97
    32
    97
    3
    106
    107
    207
    110
    219
    444
    442
    544
    109
    746
    100
    200
    199
    299
    106
    112
    3
    6
    3
    1
    5
    9
    779
    113
    40
    113
    3
    110
    111
    211
    98
    195
    396
    394
    496
    97
    686
    100
    200
    199
    299
    106
    213
    7
    8
    3
    1
    -5
    -6
    683
    65
    16
    65
    3
    98
    99
    199
}
module byref_webs;
type
  p = ^r;
  r = record a, b: integer32; next: p end;
procedure exec_$logv_w(in v: integer); val_param; extern;
procedure exec_$logv_l(in v: integer32); val_param; extern;
var
  cells: array[1..3] of r;

procedure bump(var x: integer32); internal;
  begin x := x + 100 end;
function bumpf(var x: integer32): integer32; internal;
  begin x := x * 2; bumpf := x + 1 end;
function swapw(var a, b: integer): boolean; internal;
  var t: integer;
  begin t := a; a := b; b := t; swapw := a > b end;
procedure getp(var q: p); internal;
  begin if q = nil then q := addr(cells[1]) else q := q^.next end;

procedure straight(n: integer32); val_param;
  var x, y: integer32;
  begin
    x := n; bump(x); exec_$logv_l(x + 1);
    x := bumpf(x); exec_$logv_l(x);
    y := x; y := 5 + bumpf(y); exec_$logv_l(y);
    x := bumpf(x) + 3; exec_$logv_l(x);
    x := x + 1; x := x + 1; bump(x); exec_$logv_l(x & 16#ffff);
    bump(n); exec_$logv_l(n); n := n - 7; bump(n); exec_$logv_l(n + x);
  end;

procedure flow(k: integer; n: integer32); val_param;
  var x, i, j: integer32; a, b: integer; f: boolean;
  begin
    x := 0; i := 0;
    while true do begin
      i := i + 1;
      if i > 6 then exit;
      if i = 2 then next;
      if odd(i) then bump(x) else x := x - 1;
      if x > 250 then begin bump(i); j := i end;
      exec_$logv_l(x);
    end;
    exec_$logv_l(i);
    if k = 1 then j := 11;
    if k = 0 then begin j := 12; bump(j) end;
    if k = 7 then j := bumpf(i);
    exec_$logv_l(j);
    a := k; b := 3;
    f := swapw(a, b);
    if f then exec_$logv_w(a) else exec_$logv_w(b);
    repeat
      f := swapw(a, b);
      a := a + 1;
    until a > 5;
    exec_$logv_w(a); exec_$logv_w(b); exec_$logv_w(ord(f));
    case k of
      0: x := 5;
      1: bump(x);
      otherwise x := bumpf(n)
    end;
    exec_$logv_l(x); exec_$logv_l(n);
  end;

procedure jumps(n: integer32); val_param;
  label 1;
  var x: integer32; c: integer;
  begin
    c := 0; x := n;
  1:
    x := bumpf(x);
    c := c + 1;
    bump(x);
    if c < 3 then goto 1;
    exec_$logv_l(x);
  end;

procedure chain(q: p); val_param;
  var h: p; s: integer32;
  begin
    h := nil; s := 0;
    getp(h);
    while h <> nil do begin
      s := s + h^.a; h^.b := s;
      getp(h);
      if h <> nil then s := s * 2 + h^.b;
    end;
    exec_$logv_l(s);
    q := q^.next; exec_$logv_l(q^.b);
    if s > 10 then q := q^.next;
    exec_$logv_l(q^.b); exec_$logv_l(q^.a);
  end;

procedure outer(n: integer32); val_param;
  procedure inner; begin exec_$logv_l(n); n := n + 1 end;
  begin
    bump(n); n := n + 1; inner; exec_$logv_l(n); bump(n); exec_$logv_l(n);
  end;

procedure t(k: integer; n: integer32); val_param;
  begin
    cells[1].a := n; cells[2].a := 2; cells[3].a := 3;
    cells[1].b := 0; cells[2].b := 20; cells[3].b := 30;
    cells[1].next := addr(cells[2]); cells[2].next := addr(cells[3]);
    cells[3].next := nil;
    straight(n); flow(k, n); jumps(n); chain(addr(cells[1])); outer(n);
  end;
