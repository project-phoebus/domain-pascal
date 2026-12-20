{ Rev 8.89 reads a pointer its register still holds in that register, with
  no copy `movea.l %a0,%a1` (cc.a88k: 2,666 reads after a load, 2,092
  after a store of the register; bead domain-pascal-nzt7b). }
module held_pointer_rev889;
type r_t = record a, b: integer32; next: ^r_t; end;
  r_p = ^r_t;
var g: r_p;
procedure v(x, y: integer32); options(val_param, extern);
procedure twice;
begin
  v(g^.a, g^.b);
end;
procedure stored(p: r_p; var q: r_p; x, y: integer32); options(val_param);
begin
  q := p;
  q^.a := x;
  q^.b := y;
end;
