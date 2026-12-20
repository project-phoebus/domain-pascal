{ Execution test: a pointer read again while its register holds it (Rev
  8.89, bead domain-pascal-aviui), and after what may change it: a write
  through another pointer, through `var` parameters, a call, a branch that
  joins; and two branches on one compare (bead domain-pascal-w1o09).

  call: KPT_$ALIAS -> l
  call: KPT_$SELF -> l
  call: KPT_$CALLED -> l
  call: KPT_$JOIN w:0 -> l
  call: KPT_$JOIN w:1 -> l
  call: KPT_$CHAIN -> l
  call: KPT_$ORDER l:1 -> l
  call: KPT_$ORDER l:5 -> l
  call: KPT_$ORDER l:9 -> l
  call: KPT_$ORDER l:-5 -> l
  dpc: --compiler-revision=8.89
  expect:
    => 21
    => 21
    => 21
    => 11
    => 21
    => 1220
    => 100
    => 50
    => 900
    => 100
}
module kept_pointers;
type
  p_t = ^r_t;
  r_t = record
    a: integer32;
    next: p_t;
  end;
  pp_t = ^p_t;
var
  cur: p_t;
  lim: integer32;
  one: r_t;
  two: r_t;

procedure setup; internal;
begin
  one.a := 1;
  one.next := addr(two);
  two.a := 2;
  two.next := addr(one);
  cur := addr(one);
  lim := 5;
end;

procedure move_on; internal;
begin
  cur := cur^.next;
end;

{ cur is changed through q between two reads. }
function kpt_$alias: integer32;
var
  q: pp_t;
  n: integer32;
begin
  setup;
  q := addr(cur);
  n := cur^.a;
  q^ := addr(two);
  if cur^.a <> 0 then
    n := n + cur^.a * 10;
  kpt_$alias := n;
end;

{ A write through the pointer changes the pointer that is read next. }
function kpt_$self: integer32;
var
  n: integer32;
  p: p_t;
begin
  setup;
  p := addr(one);
  n := p^.next^.a * 10;
  p^.next := addr(one);
  if n > 0 then
    n := n + p^.next^.a;
  kpt_$self := n;
end;

function kpt_$called: integer32;
var
  n: integer32;
begin
  setup;
  n := cur^.a;
  if n = 1 then
    move_on;
  n := n + cur^.a * 10;
  kpt_$called := n;
end;

{ One way into the join changes cur. }
function kpt_$join(w: integer): integer32; options(val_param);
var
  n: integer32;
begin
  setup;
  n := cur^.a;
  if w <> 0 then
    cur := addr(two);
  kpt_$join := n + cur^.a * 10;
end;

{ Kept along a chain of tests, then stored through. }
function kpt_$chain: integer32;
begin
  setup;
  if (cur^.a = 1) and then (cur^.next <> nil) and then (cur^.next^.a = 2) then begin
    cur^.a := 12;
    cur^.next^.a := 20;
  end;
  kpt_$chain := one.a * 100 + two.a;
end;

{ Less, equal and greater from one compare with a static. }
function kpt_$order(v: integer32): integer32; options(val_param);
var
  x: integer32;
begin
  setup;
  x := v;
  if x <= lim then begin
    if x = lim then
      kpt_$order := x * 10
    else
      kpt_$order := 100;
  end
  else
    kpt_$order := x * 100;
end;
