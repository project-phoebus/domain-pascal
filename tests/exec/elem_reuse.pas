{ Execution test (codegen-patterns 12.4 R7; bead domain-pascal-bsz0):
  scaled indexes and element addresses that several statements share, and
  everything that must end the sharing: the index changed by an assignment,
  in a loop, by a call, through a pointer or by `goto'; the pointer to the
  array changed; a branch that skips the first use.

  call: ERX_$ASSIGN w:3
  call: ERX_$LOOP w:6
  call: ERX_$CALLS w:2
  call: ERX_$ALIAS w:4
  call: ERX_$CUR w:5
  call: ERX_$BRANCH w:1 w:0
  call: ERX_$BRANCH w:1 w:1
  call: ERX_$AGAIN w:2
  call: ERX_$NEST w:2 w:3
  call: ERX_$BLOCKS w:7
  call: ERX_$THROUGH w:1
  call: ERX_$CASES w:0
  call: ERX_$CASES w:1
  call: ERX_$CASES w:2
  call: ERX_$REPEAT w:3
  call: ERX_$FIELDS w:2
  expect:
    mark 0
    mark 6739
    mark 0
    mark 8054
    mark 0
    mark 3963
    mark 0
    mark 4811
    mark 0
    mark 4811
    mark 0
    mark 7833
    mark 1
    mark 820
    mark 1
    mark 8774
    mark 0
    mark 5949
    mark 3
    mark 1205
    mark 0
    mark 2717
    mark 0
    mark 2345
    mark 0
    mark 1512
    mark 0
    mark 492
    mark 0
    mark 3460
    mark 0
    mark 9944
    mark 0
    mark 3756
    mark 0
    mark 9076
    mark 0
    mark 5714
}
module elem_reuse;
%include 'exec.ins.pas';
type
  uid = record high, low: integer32; end;
  blk = array[1..10] of integer32;
  rec = record
    a: integer;
    b: integer;
    fill: array[1..40] of integer;
    u: uid;
    k: blk;
    c: integer32;
  end;
  tab = array[0..15] of rec;
  tabp = ^tab;
  intp = ^integer;
var
  t: tab;
  t2: tab;
  grid: array[0..4] of record
          pad: array[1..70] of integer;
          cell: array[0..6] of record p: array[1..80] of integer; v: integer; w: integer; end;
        end;
  cur: integer;

procedure mark(s: integer32); internal;
begin
  exec_$mark(s div 30000);
  exec_$mark(s mod 30000);
end;

procedure clear; internal;
var i: integer;
begin
  for i := 0 to 15 do begin
    t[i].a := i; t[i].b := 0; t[i].c := 0; t[i].u.high := 0; t[i].u.low := i * 3;
    t2[i].a := i; t2[i].b := 0; t2[i].c := 100; t2[i].u.high := 7; t2[i].u.low := i;
  end;
end;

{ the sum of every c and b, each weighted by its place }
function total: integer32; internal;
var i: integer; s: integer32;
begin
  s := 0;
  for i := 0 to 15 do
    s := s + t[i].c * (i + 1) + t[i].b * 1000 + t[i].u.high + t[i].u.low * 2
           + (t2[i].c - 100) * (i + 3) + t2[i].b;
  total := s;
end;

procedure bump(var k: integer); internal;
begin
  k := k + 1;
end;

function twice(k: integer): integer; internal;
begin
  twice := k * 2;
end;

procedure erx_$assign(i: integer); options(val_param);
var k: integer;
begin
  clear;
  k := i;
  t[k].c := 1;
  t[k].b := 2;
  k := k + 1;
  t[k].c := 3;
  t[k].b := t[k].b + 4;
  mark(total);
end;

procedure erx_$loop(n: integer); options(val_param);
var i, j: integer;
begin
  clear;
  j := 0;
  for i := 1 to n do begin
    t[j].c := t[j].c + i;
    if odd(i) then j := j + 1;
    t[j].c := t[j].c + 10;
    t[j].b := t[j].b + 1;
    if i = 4 then next;
    t[i].c := t[i].c + t[j].c;
  end;
  t[j].c := t[j].c + 5;
  mark(total);
end;

procedure erx_$calls(i: integer); options(val_param);
var j, k: integer;
begin
  clear;
  j := i;
  t[j].c := twice(j);
  t[j].c := t[j].c + twice(t[j].a) + t2[j].c;
  t2[j].c := t[j].c;
  k := i;
  t[k].c := 1;
  bump(k);
  t[k].c := t[k].c + 50;
  t[j].b := t[k].a;
  mark(total);
end;

{ `i' and `p^' may be one variable }
procedure alias(var i: integer; p: intp); internal;
begin
  t[i].c := 11;
  t[i].b := 1;
  p^ := 2;
  t[i].c := 12;
  t[i].b := 3;
end;

procedure erx_$alias(i: integer); options(val_param);
var k: integer;
begin
  clear;
  k := i;
  alias(k, addr(k));
  mark(total);
  clear;
  cur := i;
  alias(cur, addr(cur));
  mark(total);
end;

procedure erx_$cur(i: integer); options(val_param);
var p: intp;
begin
  clear;
  cur := i;
  p := addr(cur);
  t[cur].c := 1;
  t[cur].b := 2;
  cur := cur + 1;
  t[cur].c := 3;
  p^ := p^ + 1;
  t[cur].c := 4;
  t[cur].b := t[cur].b + 5;
  bump(cur);
  t[cur].c := 6;
  mark(total);
end;

procedure erx_$branch(i, x: integer); options(val_param);
var k: integer;
begin
  clear;
  k := i;
  if x = 1 then begin
    t[k].c := 7;
    t[k].b := 8;
  end
  else
    k := k + 3;
  t[k].c := t[k].c + 20;
  if (x = 1) and then (t[k].c = 27) then k := k + 1;
  t[k].b := t[k].b + 30;
  mark(total);
end;

procedure erx_$again(i: integer); options(val_param);
label 10;
var k: integer;
begin
  clear;
  k := i;
10:
  t[k].c := t[k].c + k;
  t[k].b := t[k].b + 1;
  k := k + 2;
  if k < 9 then goto 10;
  t[k].c := 99;
  mark(total);
end;

procedure erx_$nest(i, j: integer); options(val_param);
var m, n: integer; s: integer32;
begin
  for m := 0 to 4 do
    for n := 0 to 6 do begin
      grid[m].cell[n].v := 0;
      grid[m].cell[n].w := 1;
    end;
  m := i;
  n := j;
  grid[m].cell[n].v := 5;
  grid[m].cell[n].w := grid[m].cell[n].v + 1;
  n := n + 1;
  grid[m].cell[n].v := 7;
  m := m + 1;
  grid[m].cell[n].v := grid[m].cell[n].w + 8;
  grid[m].cell[n].w := 2;
  s := 0;
  for m := 0 to 4 do
    for n := 0 to 6 do
      s := s * 3 mod 100003 + grid[m].cell[n].v * 2 + grid[m].cell[n].w;
  mark(s);
end;

procedure erx_$blocks(i: integer); options(val_param);
var k, n: integer;
begin
  clear;
  k := i;
  for n := 1 to 10 do t2[k].k[n] := n * n;
  t[k].k := t2[k].k;
  t[k].u := t2[k].u;
  t[k].c := t[k].k[3] + t2[k].k[10];
  if t[k].u = t2[k].u then t[k].b := 1;
  if t[k].k = t2[k].k then t2[k].b := 2;
  t2[k].u := t[k - 1].u;
  t[k].c := t[k].c + t2[k].u.low;
  mark(total);
end;

procedure through(q: tabp; i: integer); internal;
var r: tabp;
begin
  r := q;
  r^[i].c := 1;
  r^[i].b := 2;
  r := addr(t2);
  r^[i].c := 3;
  r^[i].b := r^[i].a + 4;
  q^[i].c := q^[i].c + r^[i].c;
end;

procedure erx_$through(i: integer); options(val_param);
begin
  clear;
  through(addr(t), i);
  mark(total);
end;

procedure erx_$cases(x: integer); options(val_param);
var k: integer;
begin
  clear;
  k := x + 4;
  case x of
    0: begin t[k].c := 1; t[k].b := 1; end;
    1: begin k := k + 1; t[k].c := 2; end;
    otherwise t[k].b := 3;
  end;
  t[k].c := t[k].c + 40;
  t2[k].c := t[k].c;
  mark(total);
end;

procedure erx_$repeat(i: integer); options(val_param);
var k: integer;
begin
  clear;
  k := i;
  t[k].c := 1;
  repeat
    t[k].c := t[k].c + 2;
    if k = 7 then exit;
    k := k + 1;
    if k = 5 then next;
    t[k].b := t[k].b + 1;
  until t[k].c > 5;
  while t[k].c < 9 do begin
    t[k].c := t[k].c + 3;
    t[k].b := t[k].b + 2;
  end;
  t[k].c := t[k].c * 2;
  mark(total);
end;

{ the index is a field of the record that the stores go to, and then one
  of them changes it }
procedure fields(var v: rec; var w: rec); internal;
begin
  v.b := t[v.a].a;
  v.c := t[v.a].u.low;
  v.u := t2[v.a].u;
  t[v.a].c := 5;
  w.a := 9;
  t[v.a].c := t[v.a].c + 60;
  v.a := v.a + 1;
  t[v.a].c := 700;
end;

procedure erx_$fields(i: integer); options(val_param);
var r, q: rec;
begin
  clear;
  r.a := i;
  fields(r, q);
  mark(total + r.b + r.c * 3 + r.u.low * 7 + r.u.high);
  clear;
  r.a := i;
  fields(r, r);
  mark(total + r.b + r.c * 3 + r.u.low * 7 + r.u.high);
  clear;
  fields(t[i], t[i + 1]);
  mark(total);
end;
