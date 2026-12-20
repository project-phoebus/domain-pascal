{ Rev 8.89 steps through a set of twelve bytes or more that it clears
  (cc.a88k need_copy_in_this_bb 0x262D36 `lea (-40,A6),A1; clr.l (A1)+` x3
  `clr.l (A1)`), and writes the complement `[0..31] - x` with no `and`
  (0x262D46 `move.l (A1),D1; not.l D1; move.l D1,(-24,A6)`); bead
  domain-pascal-seg75. }
module cleared_walk_rev889;
type s64 = set of 0..63; s128 = set of 0..127; s32 = set of 0..31;
  p128 = ^s128; r_t = record k: integer32; s: p128; end; r_p = ^r_t;
procedure use(var a: s128); options(val_param, extern);
procedure use2(var a: s64); options(val_param, extern);
procedure local; options(val_param);
var a: s128; c: s64;
begin
  a := [];
  c := [];
  use(a); use2(c);
end;
procedure loaded(r: r_p); options(val_param);
begin
  r^.s^ := [];
end;
procedure complement(var x, y: s32); options(val_param);
begin
  x := [0..31] - y;
end;
