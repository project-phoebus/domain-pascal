{ Golden: codegen-patterns 2 "Rev 8.89: no frame in a leaf" (bead
  domain-pascal-m8q6a): a routine that calls nothing, saves no register,
  and keeps no local in memory has no
  `link'/`unlk' and reads its parameters off SP (cc.m68k
  end_of_text_chain 0x59C84, push_current_state 0x409C0).  A call, a
  saved register (A5 too: an exported routine loads it whether it uses it
  or not) or the link read at `(A6)' (a nested routine only its parent
  calls: `up') keeps the frame; a link passed in A1 does not (cpbyte
  0xD3BAC: `put', called by its sibling; bead domain-pascal-eefmb). }
module leaf_rev889;
type
  node_ptr_t = ^node_t;
  node_t = record
    next: node_ptr_t;
    kind: integer;
  end;
var
  depth: integer;

function is_leaf(p: node_ptr_t): boolean; options(val_param); internal;
begin
  is_leaf := p^.kind = 7;
end;

procedure set_kind(p: node_ptr_t; k: integer); options(val_param); internal;
begin
  p^.kind := k;
  p^.next := nil;
end;

procedure deeper(in n: integer);
begin
  depth := depth + n;
end;

function kind_of(p: node_ptr_t): integer; options(val_param);
begin
  kind_of := p^.kind;
end;

procedure outer(p: node_ptr_t; k: integer); options(val_param);
var
  n: integer;

  procedure up;
  begin
    n := n + 1;
  end;

  procedure put(c: integer); options(val_param);
  begin
    n := n + c;
  end;

  procedure put2(c: integer); options(val_param);
  begin
    put(c);
    put(c);
  end;

begin
  n := k;
  up;
  put(k);
  put2(k);
  if not is_leaf(p) then
  set_kind(p, n);
end;
