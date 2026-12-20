{ Golden: codegen-patterns 8 under Pascal Rev 8.89: the low word of a
  longword into another register `clr.l; move.w` (cc.a88k 0x24426E; bead
  domain-pascal-zdh2a); a byte times a constant formed in words, then
  widened (0x26CA02; bead domain-pascal-kwgn4); a longword times any
  constant as shifts and adds (cc.m68k 0x099E60; bead
  domain-pascal-sahm1); signed bytes compared as words (cc.a88k 0x90766;
  bead domain-pascal-94zpm). }
module zero_extend_rev889;
type
  rec_t = record
    a: integer32;
    lev: [byte] -128..127;
    num: [byte] 0..255;
  end;
  ptr_t = ^rec_t;
procedure sink(x: integer32); options(val_param); extern;
procedure low(p: ptr_t; y: integer32); options(val_param);
begin
  if p^.a & 16#FFFF <> 0 then sink(y & 16#FFFF);
  sink(y);
end;
procedure sum(p: ptr_t; y: integer32); options(val_param);
begin
  sink(y - 32 - p^.num * 12);
end;
procedure product(x: integer32); options(val_param);
begin
  sink((x - 1) * 163808);
  sink(x * 26);
end;
procedure below(p, q: ptr_t); options(val_param);
begin
  if p^.lev < q^.lev then sink(1);
  if p^.lev > 0 then sink(2);
end;
