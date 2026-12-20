{ codegen-patterns 5.2, "Rev 8.89, few members": `in' of a constant
  constructor of up to four members is a chain of compares, ascending with
  the last two exchanged (reported by domain-c; bead domain-pascal-7ocwt):

  - three: do_coerce, DOMAIN C 6.9's cc.a88k 0x04C1F8 `cmpi.w #80; beq;
    cmpi.w #82; beq; cmpi.w #81; bne';
  - value: cc.a88k 0x2810EC, the result stored. }
module few_members_rev889;

type
  kind_t = 0..255;
  node_t = record
    kind: kind_t;
    flag: boolean;
  end;
  node_ptr_t = ^node_t;

var
  g: integer;

procedure three(p: node_ptr_t); options(val_param);
begin
  if p^.kind in [80..82] then
    g := 1;
end;

procedure four(k: kind_t); options(val_param);
begin
  if not (k in [131, 127, 130, 234]) then
    g := 1;
end;

procedure value(p: node_ptr_t); options(val_param);
begin
  p^.flag := p^.kind in [75, 144, 161];
end;
