{ Execution test (bead domain-pascal-m8q6a): Rev 8.89's routines without a
  frame read their parameters at (4,SP) up: words, bytes, longwords and
  pointers by value, by address, an array by value indexed, a parameter
  assigned to, a loop; called from a routine with a frame.

  call: LEAF_$RUN
  dpc: --compiler-revision=8.89
  expect:
    7
    -3
    70000
    33
    1
    0
    15
    120
}
module leaf_rev889;
%include 'exec.ins.pas';
type
  node_ptr_t = ^node_t;
  node_t = record
    next: node_ptr_t;
    kind: integer;
  end;
  quad_t = array[1..4] of integer;

function sum(a: integer; b: integer32; c: integer): integer32; options(val_param); internal;
begin
  sum := a + b + c;
end;

function pick(q: quad_t; i: integer): integer; options(val_param); internal;
begin
  pick := q[i];
end;

function is_kind(p: node_ptr_t; k: integer; inverted: boolean): boolean; options(val_param); internal;
begin
  is_kind := (p^.kind = k) <> inverted;
end;

function last_of(p: node_ptr_t): node_ptr_t; options(val_param); internal;
begin
  while p^.next <> nil do
    p := p^.next;
  last_of := p;
end;

procedure add(in a: integer; in b: integer; out r: integer); internal;
begin
  r := a + b;
end;

function fact(n: integer): integer32; options(val_param); internal;
var
  r: integer32;
begin
  r := 1;
  while n > 1 do begin
    r := r * n;
    n := n - 1;
  end;
  fact := r;
end;

procedure leaf_$run;
var
  a, b: node_t;
  q: quad_t;
  r: integer;
  p: node_ptr_t;
begin
  a.next := addr(b);
  a.kind := 5;
  b.next := nil;
  b.kind := 7;
  p := last_of(addr(a));
  exec_$logv_w(p^.kind);
  exec_$logv_l(sum(-5, 1, 1));
  exec_$logv_l(sum(-5, 70000, 5));
  q[1] := 11; q[2] := 22; q[3] := 33; q[4] := 44;
  exec_$logv_w(pick(q, 3));
  exec_$logv_w(ord(is_kind(p, 7, false)));
  exec_$logv_w(ord(is_kind(p, 7, true)));
  add(7, 8, r);
  exec_$logv_w(r);
  exec_$logv_l(fact(5));
end;
