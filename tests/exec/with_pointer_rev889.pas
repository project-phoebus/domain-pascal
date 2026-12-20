{ Execution test (register-model part C; bead domain-pascal-e5akw): under Rev
  8.89 the copy a `with p^ do' makes, the pointer assigned inside the body
  (the copy stays), and more pointers than address registers, the rest in
  data registers.

  call: WP_$INSIDE w:3 -> l
  call: WP_$CHAIN w:5 -> l
  call: WP_$MAKE w:1 l:7 -> l
  call: WP_$MAKE w:2 l:0 -> l
  dpc: --compiler-revision=8.89
  expect:
    => 1340
    => 910
    => 1016
    => 3998
}
module with_pointer_rev889;
%include 'exec.ins.pas';

type
  rec_p = ^rec_t;
  rec_t = record
    n: integer32;
    tag: integer;
    next: rec_p;
  end;

var
  pool: static array [1..8] of rec_t;

function get(k: integer): rec_p; options(val_param);
begin
  pool[k].n := 10 * k;
  pool[k].tag := k;
  pool[k].next := nil;
  get := addr(pool[k]);
end;

procedure touch(k: integer); options(val_param);
begin
  pool[k].tag := pool[k].tag + 1;
end;

{ p moves on inside the body: the fields stay the first record's. }
function wp_$inside(k: integer): integer32; options(val_param);
var
  p, q: rec_p;
begin
  q := get(k + 1);
  p := get(k);
  with p^ do begin
    next := q;
    p := q;
    n := n + 1000;
    touch(k);
    wp_$inside := n + p^.n * 7 + ord(tag = k + 1) * 30;
  end;
end;

function wp_$chain(k: integer): integer32; options(val_param);
var
  a, b, c, d, e, f: rec_p;
begin
  a := get(1);
  b := get(2);
  c := get(3);
  d := get(4);
  e := get(5);
  f := get(6);
  touch(k);
  a^.next := b;
  b^.next := c;
  c^.next := d;
  d^.next := e;
  e^.next := f;
  f^.next := a;
  touch(k);
  { 20 + 30 + 40 + 50 + 60 + 10, and 100 times the tag, touched twice. }
  wp_$chain := a^.next^.n + b^.next^.n + c^.next^.n + d^.next^.n +
               e^.next^.n + f^.next^.n + e^.tag * 100;
end;

function wp_$make(k: integer; v: integer32): integer32; options(val_param);
var
  r: rec_p;
begin
  if v = 0 then
    v := 1989;
  r := get(k);
  with r^ do begin
    n := n * 100 + v;
    tag := 8;
    next := nil;
  end;
  touch(k);
  if r^.next = nil then
    wp_$make := r^.n + r^.tag
  else
    wp_$make := -1;
end;
