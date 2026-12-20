{ Execution test (codegen-patterns 12.2; beads domain-pascal-xhhv9,
  domain-pascal-e5akw): pointers held in address registers under Rev 8.89:
  compared, assigned from a function inside a call's reach, called through,
  passed on, their bits combined.

  call: PR_$UNION w:1 w:2 -> l
  call: PR_$UNION w:3 w:3 -> l
  call: PR_$UNION w:2 w:3 -> l
  call: PR_$THRU w:0 w:5 -> w
  call: PR_$THRU w:1 w:5 -> w
  call: PR_$BITS w:1 w:2 -> b
  call: PR_$WALK w:1 -> w
  dpc: --compiler-revision=8.89
  expect:
    => 12
    => -1
    => 24
    => 10
    => 15
    => true
    => 4
}
module pointers_rev889;
%include 'exec.ins.pas';

type
  node_ptr_t = ^node_t;
  node_t = record
    root: node_ptr_t;
    next: node_ptr_t;
    size: integer32;
  end;
  fn_t = ^function(n: integer): integer; val_param;

var
  nodes: static array [1..4] of node_t;

procedure setup; internal;
var i: integer;
begin
  for i := 1 to 4 do begin
    nodes[i].root := nil;
    nodes[i].next := nil;
    nodes[i].size := 10 * i;
  end;
  nodes[1].next := addr(nodes[2]);
  nodes[2].next := addr(nodes[3]);
  nodes[3].next := addr(nodes[4]);
end;

function root_of(p: node_ptr_t): node_ptr_t; options(val_param); internal;
begin
  while p^.root <> nil do
    p := p^.root;
  root_of := p;
end;

procedure join(a, b: node_ptr_t; var size: integer32); options(val_param); internal;
begin
  if a <> b then begin
    a := root_of(a);
    b := root_of(b);
    if a <> b then begin
      a^.root := b;
      b^.size := b^.size + a^.size;
      size := b^.size;
    end;
  end;
end;

function pr_$union(i, j: integer): integer32; options(val_param);
var s: integer32;
begin
  setup;
  nodes[1].size := 2;
  nodes[2].size := 10;
  nodes[3].size := 14;
  s := -1;
  join(addr(nodes[i]), addr(nodes[j]), s);
  if root_of(addr(nodes[i])) <> root_of(addr(nodes[j])) then s := -2;
  pr_$union := s;
end;

function pr_$twice(n: integer): integer; options(val_param);
begin
  pr_$twice := n * 2;
end;

function pr_$thrice(n: integer): integer; options(val_param);
begin
  pr_$thrice := n * 3;
end;

function apply(f: fn_t; n: integer): integer; options(val_param); internal;
begin
  if f = nil then apply := -1
  else apply := f^(n);
end;

function pr_$thru(k, n: integer): integer; options(val_param);
var f: fn_t;
begin
  if k = 0 then f := addr(pr_$twice) else f := addr(pr_$thrice);
  pr_$thru := apply(f, n);
end;

function both_nil(a, b: node_ptr_t): boolean; options(val_param); internal;
begin
  both_nil := (a^.root = nil) and (b^.root = nil);
end;

function pr_$bits(i, j: integer): boolean; options(val_param);
begin
  setup;
  pr_$bits := both_nil(addr(nodes[i]), addr(nodes[j]));
end;

function pr_$walk(i: integer): integer; options(val_param);
var p, q: node_ptr_t; n: integer;
begin
  setup;
  n := 0;
  p := addr(nodes[i]);
  while p <> nil do begin
    q := p^.next;
    p^.next := nil;
    n := n + 1;
    p := q;
  end;
  pr_$walk := n;
end;
