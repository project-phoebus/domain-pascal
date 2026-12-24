{ Execution test: Rev 8.89 holds a pointer variable in a data register
  where the address registers run out; passed by address, it is stored to
  its slot before the call (reported by domain-c: c_syntax enum__type;
  this is the shape of its iv_$walk_basic_blocks_in_order; bead
  domain-pascal-qyxnm).

  dpc: --compiler-revision=8.89
  call: HELD_BY_ADDRESS
  expect:
    101
    201
    102
    202
    104
    204
    304
    302
    203
    301
}
module held_by_address_rev889;
type
  np = ^node;
  node = record next, kid: np; v: integer32; entry: boolean end;
  visit_t = ^procedure(in p: np);
var
  pool: array[1..4] of node;
procedure exec_$logv_l(in v: integer32); options(val_param); extern;
procedure before(in p: np); begin exec_$logv_l(100 + p^.v) end;
procedure during(in p: np); begin exec_$logv_l(200 + p^.v) end;
procedure after(in p: np); begin exec_$logv_l(300 + p^.v) end;
procedure walk(in top: np; in pre, each, post: visit_t);
var
  c: np;
  p3, p2, p1: visit_t;
  b: np;
begin
  p1 := pre;
  b := top;
  p2 := each;
  p3 := post;
  if p1 <> nil then p1^(b);
  if p2 <> nil then p2^(b);
  c := b^.kid;
  while c <> nil do begin
    if c^.entry then
      walk(c, p1, p2, p3)
    else if p2 <> nil then
      p2^(c);
    c := c^.next;
  end;
  if p3 <> nil then p3^(b);
end;
procedure held_by_address;
var
  i: integer;
begin
  for i := 1 to 4 do begin
    pool[i].v := i; pool[i].next := nil; pool[i].kid := nil;
    pool[i].entry := i <> 3;
  end;
  pool[1].kid := addr(pool[2]);
  pool[2].next := addr(pool[3]);
  pool[2].kid := addr(pool[4]);
  walk(addr(pool[1]), addr(before), addr(during), addr(after));
end;
