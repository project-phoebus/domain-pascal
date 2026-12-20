{ Golden: register-model part C; codegen-patterns 5.2, `with': under Rev
  8.89 `with p^ do' copies the pointer, and the allocator counts the copy:
  - the record's pointer in A1, its copy in A0, each store two more address
    registers: one left, src_loc's; name and typ in D2 and D3 (cc.a88k
    PDS_$MAKE_POINTER_REC 0x6B9C2);
  - without the `with' one register for the pointer, and two parameters in
    address registers (as PDS_$MAKE_SHORT_FIELD 0x6D1F0);
  - a pointer local in a data register where the address registers run
    out. }
module with_pointer_rev889;
type
  rec_p = ^rec_t;
  rec_t = record
    kind: array [1..8] of integer32;
    name: univ_ptr;
    src_loc: univ_ptr;
    typ: univ_ptr;
    next: rec_p;
  end;

function make_src_loc(a: integer32; b: integer): univ_ptr; options(val_param); extern;
function alloc_rec(k, size: integer): univ_ptr; options(val_param); extern;
procedure bug(n: integer32); options(val_param); extern;
procedure link_all(a, b, c, d: rec_p); options(val_param); extern;

function make_with(name_p, src_loc_p, type_p: univ_ptr): univ_ptr; options(val_param);
var
  r: rec_p;
begin
  if type_p = nil then
    bug(1);
  if src_loc_p = nil then
    src_loc_p := make_src_loc(0, 0);
  r := alloc_rec(0, 44);
  with r^ do begin
    name := name_p;
    src_loc := src_loc_p;
    typ := type_p;
  end;
  make_with := r;
end;

function make_plain(name_p, type_p: univ_ptr; n: integer32): univ_ptr; options(val_param);
var
  r: rec_p;
begin
  if name_p = nil then
    bug(1);
  if type_p = nil then
    bug(2);
  r := alloc_rec(0, 44);
  r^.name := name_p;
  r^.typ := type_p;
  r^.kind[1] := n;
  make_plain := r;
end;

procedure chain(n: integer);
var
  a, b, c, d: rec_p;
begin
  a := alloc_rec(1, n);
  b := alloc_rec(2, n);
  c := alloc_rec(3, n);
  d := alloc_rec(4, n);
  bug(1);
  a^.next := b;
  b^.next := c;
  c^.next := d;
  d^.next := a;
  link_all(a, b, c, d);
end;
