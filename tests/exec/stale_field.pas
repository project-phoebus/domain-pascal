{ Execution test (Reported by domain-fortran; bead domain-pascal-zw5go): a
  field read through a pointer is read again once the pointer is assigned,
  also when the pointer's home is in the frame and the register it was
  loaded into has been used for something else or a label lies between; and
  once the record the pointer is in is another one.

  call: STALE_FIELD_$RUN -> l
  call: STALE_FIELD_$WALK -> l
  call: STALE_FIELD_$STATIC -> l
  expect:
    => 1
    => 5
    => 5
}
module stale_field;

type
  ptr_t = ^node_t;
  node_t = record
    w: integer;
    kind: integer;
    sub: ptr_t;
    two: array[1..2] of ptr_t;
  end;

var
  n: array[1..6] of node_t;
  g: ptr_t;

function next(p: ptr_t): ptr_t; options(val_param);
begin
  next := addr(n[p^.kind mod 4 + 1]);
end;

procedure setup;
var i: integer;
begin
  for i := 1 to 6 do begin
    n[i].w := 0;
    n[i].kind := i;
    n[i].sub := addr(n[1]);
  end;
  n[1].two[1] := addr(n[3]);
  n[1].two[2] := addr(n[4]);
  n[1].sub := addr(n[2]);
  n[2].sub := addr(n[2]);
end;

function check(r: ptr_t; a: ptr_t): integer; options(val_param);
var
  o, p, q, s, t: ptr_t;
  k: integer;
begin
  check := 0;
  p := next(r); q := next(p); s := next(q); t := next(s);
  while p^.sub = q^.sub do begin
    p := next(q); q := next(s); s := next(t); t := next(p);
    p^.w := q^.w + s^.w + t^.w + r^.w + a^.w;
    q^.w := p^.w + s^.w + t^.w + r^.w + a^.w;
    s^.w := q^.w + p^.w + t^.w + r^.w + a^.w;
  end;
  o := r^.two[1];
  k := o^.kind;
  if (k = 3) or else (k = 2) then begin
    if o <> a then
      return;
    if k = 3 then
      if o^.sub^.kind <> 1 then
        return;
    o := r^.two[2];
    if o^.kind <> 4 then
      return;
    if p <> q then
      if s <> t then
        check := 1;
  end;
end;

function stale_field_$run: integer32;
begin
  setup;
  stale_field_$run := check(addr(n[1]), addr(n[3]));
end;

{ The pointer read through is a field of the record another one names. }
function walk(p: ptr_t): integer; options(val_param);
var a, b: integer;
begin
  walk := 0;
  if p^.w <> 0 then
    p^.w := next(p)^.w;
  a := p^.sub^.kind;
  if a = 2 then begin
    p := p^.two[1];
    b := p^.sub^.kind;
    if b = 1 then
      walk := 5 + next(p)^.w + p^.w;
  end;
end;

function stale_field_$walk: integer32;
begin
  setup;
  stale_field_$walk := walk(addr(n[1]));
end;

{ The pointer is a variable of the unit; its register is used again. }
function stat(q: ptr_t): integer; options(val_param);
var a, b: integer;
begin
  g := q^.sub;
  a := g^.kind;
  if q^.two[1]^.w = 0 then
    a := a * 2;
  g := q;
  b := g^.kind;
  stat := a + b;
end;

function stale_field_$static: integer32;
begin
  setup;
  stale_field_$static := stat(addr(n[1]));
end;
