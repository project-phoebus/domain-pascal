{ Golden: codegen-patterns 12.4 R7, "Element addresses" (bead
  domain-pascal-bsz0): a scaled index and an element's address that
  several statements share.
  - check: the product of a by-address parameter, through two tests
    (ACL_$CHECK_FAULT_RIGHTS 0xE48A60..0xE48ABE);
  - copy: the index a field of the record the stores go to (gprlib
    init_dn300_vdh 0x499BC..0x49A10; bead domain-pascal-rdd7);
  - clear: in one pass of a loop, the index a register-held local;
  - held: the address across a call (FM_$WRITE 0xE3A4B2..0xE3A54E, there
    parked in D7). }
module elem_reuse;

type
  idx_t = 0..63;
type
  ent_t = record a: integer; pad: array[1..75] of integer; b: integer32;
                 c: integer; d: integer; end;         { 0xA0 }
  ents_t = array[0..63] of ent_t;
  dst_t = record b: integer32; c: integer; unit: integer; end;
var
  ents: ents_t;

function look(k: integer): integer; options(val_param); extern;

procedure check(in p: integer; out same: boolean);
begin
  same := false;
  if (ents[p].b = 5) or else (ents[p].c = 7) then
    same := true;
end;

procedure copy(in out v: dst_t);
begin
  v.b := ents[v.unit].b;
  v.c := ents[v.unit].c;
end;

procedure clear(n: integer); options(val_param);
var i, k: idx_t;
begin
  k := n;
  for i := 1 to 8 do begin
    ents[k].b := 0;
    ents[k].c := 1;
    k := k + ents[k].d;
  end;
end;

procedure held(n: integer); options(val_param);
var k, m: idx_t;
begin
  k := look(n);
  ents[k].c := 1;
  m := look(k);
  ents[k].c := m;
end;
