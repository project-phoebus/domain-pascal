{ Golden: words that are never negative widened to a longword by `clr.l;
  move.w' (Reported by domain-c, its gaps 119 and 120; beads
  domain-pascal-53kzi, -z0mh0; codegen-patterns 8):

  - a variable of a subrange of `integer' from 0 on against a longword
    (cc.a88k 0x224FAA, 0x225710): the comparison signed against an
    `integer32', unsigned against `0..2147483647';
  - `ord' of an enumerated value assigned to a longword, or compared
    with one (cc.a88k 0x69D1A, cc.m68k 0x81772);
  - an `integer' stays `ext.l' (14 sites in both images; the kernel's
    PROC2_$LIST2 0xE40496 `ext.l D2; cmp.l (-32,A6),D2'). }
module never_negative_long;
type
  linteger = 0..2147483647;
  color_t = (red, green, blue);
  r_t = record n: 0..1023; c: color_t; i: integer; end;
  r_p = ^r_t;
var
  g: integer;

procedure nnl_$signed(r: r_p; k: integer32); options(val_param);
begin
  if r^.n > k then
    g := 1;
end;

procedure nnl_$unsigned(r: r_p; k: linteger); options(val_param);
begin
  if r^.n > k then
    g := 1;
end;

procedure nnl_$ord(r: r_p; var l: integer32); options(val_param);
begin
  l := ord(r^.c);
end;

procedure nnl_$ord_cmp(r: r_p; k: integer32); options(val_param);
begin
  if ord(r^.c) = k then
    g := 1;
end;

procedure nnl_$integer(r: r_p; k: integer32); options(val_param);
begin
  if r^.i > k then
    g := 1;
end;
