{ codegen-patterns 3, "Pointer results": a function with d0_return (ref
  5.5.10, p. 5-20) leaves its pointer in A0 and in D0 under Rev 8.89
  (bead domain-pascal-wdaxo).  The copy stands before the restores, as in
  PDS_$MAKE_FILE_ENTRY (cc.a88k 0x6C374), or after the first one when A0
  was loaded just before, as in PDS_$MAKE_ARG (0x6BFCA).  A caller reads
  D0. }
module d0_return_rev889;
type
  r_t = record id: integer32; name: univ_ptr; end;
  r_p = ^r_t;
  p_t = record first, second: univ_ptr; end;
  p_p = ^p_t;
function alloc(n: integer32): univ_ptr; options(val_param); extern;

function entry(name_p: univ_ptr; id: integer32): univ_ptr; options(val_param, d0_return);
var e: r_p;
begin
  e := alloc(8);
  e^.id := id;
  e^.name := name_p;
  entry := e;
end;

function moved(p, q: univ_ptr): univ_ptr; options(val_param, d0_return);
var e: p_p;
begin
  e := alloc(8);
  with e^ do begin
    first := p;
    second := q;
  end;
  moved := e;
end;

function caller(id: integer32): univ_ptr; options(val_param);
var e: r_p;
begin
  e := entry(nil, id);
  e^.id := id;
  caller := e;
end;
