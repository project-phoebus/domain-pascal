{ Golden: codegen-patterns 5.2, "The form is chosen per index expression",
  with --signed-index-products=SP_$SET,SP_$BOTH (bead domain-pascal-7c6g).
  - set: an `integer' index is scaled with `muls.w' and used `.l' though the
    offsets fit: PROC2_$SET_SERVER 0xE414A0..0xE414B2 `move.w D0,D3; muls.w
    #228,D3; movea.l #sym,A0; lea (0,A0,D3.l),A1; andi.b #-3,(-186,A1)';
  - both: a `0..65535' index stays `mulu.w' and `.w' (PROC2_$SIGNAL
    0xE3EFF8, and 0xE3F00A of the other kind), and one scaled by shifts
    stays `.w';
  - plain, not listed: `mulu.w' and `.w'. }
module signed_products;
type
  pinteger = 0..65535;
  ent_t = record a, b: integer; pad: array[1..110] of integer; c: integer32; end; { 228 }
var
  ents: array[1..70] of ent_t;
  map: array[0..64] of pinteger;

procedure sp_$set(i: integer); options(val_param);
begin
  ents[i].b := 1000;
end;

procedure sp_$both(i: integer; var r: integer32); options(val_param);
begin
  r := ents[map[i]].c + ents[i].c;
end;

procedure sp_$plain(i: integer); options(val_param);
begin
  ents[i].b := 1000;
end;
