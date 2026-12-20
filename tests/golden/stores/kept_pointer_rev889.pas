{ Golden: codegen-patterns 12.4 R8, "Rev 8.89 keeps the pointer too" (bead
  domain-pascal-aviui, reported by domain-c): a static pointer loaded once
  for a chain of tests and the store after them (jmp_br_setup, cc.m68k
  0x0BA8C4..0x0BA8D8); loaded again after a call. }
module kept_pointer_rev889;
type
  p_t = ^r_t;
  r_t = record
    next: p_t;
    last: p_t;
    op: integer;
    w10: integer;
    kind: integer;
  end;
var
  cur: p_t;

procedure step; extern;

procedure setup;
begin
  if (cur^.op = 16#22) and then (cur^.kind = 16#d0) then
    cur^.w10 := 0;
  step;
  cur^.op := 1;
end;
