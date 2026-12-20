{ Golden: codegen-patterns 12.4, "Rev 8.89, a pointer copied" (bead
  domain-pascal-e5akw): a pointer function's result stays in A0 for the
  local it is assigned to, the other addresses in A1 and A2
  (make_tree_node, cc.a88k 0x21CC6C); and a pointer in memory compared with
  one held in an address register, `cmpa.l M,An' (add_predecessor,
  0x2A8D1A). }
module result_in_a0_rev889;
type
  p_t = ^r_t;
  a3_t = array [1..3] of integer32;
  r_t = record
    kind: integer;
    op: integer;
    val: a3_t;
    next: p_t;
  end;
var
  proto: a3_t;

function alloc(n: integer): p_t; options(val_param); extern;

function make(v: integer): p_t; options(val_param);
var
  p: p_t;
begin
  p := alloc(20);
  p^.kind := v;
  p^.val := proto;
  p^.op := 2;
  make := p;
end;

function follows(a, b: p_t): boolean; options(val_param);
begin
  follows := false;
  if a^.next = b then
    if b^.next <> a then
      follows := true;
end;
