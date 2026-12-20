{ Golden: codegen-patterns 3 "Rev 8.89: no slot for a pointer result" (bead
  domain-pascal-c4z5h): loaded into A0 (lnktbl_first_name cc.m68k
  0x4552C), on each path; an integer variable under a transfer goes
  through the slot (gspace_$mark 0x7D64E, byte-identical). }
module pointer_rev889;
type
  node_ptr_t = ^node_t;
  node_t = record
    next: node_ptr_t;
    alt: node_ptr_t;
    kind: integer;
  end;
var
  head: node_ptr_t;
  next_free: integer32;

function first: node_ptr_t; options(val_param); internal;
begin
  if head = nil then
    first := nil
  else
    first := head^.next;
end;

function second(p: node_ptr_t): node_ptr_t; options(val_param); internal;
begin
  second := p^.next^.alt;
end;

function mark: univ_ptr;
begin
  mark := univ_ptr(next_free);
end;

procedure run(var p: node_ptr_t);
begin
  p := first;
  p := second(p);
end;
