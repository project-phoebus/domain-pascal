{ codegen-patterns 12.4 R10, "Two reads through one base": the second
  difference's load stays behind the first one's `sub' where both read
  through the same base register (SR10.2 /lib/gprlib 0x2B498..0x2B4A8
  `move.w (-136,A6),D2; sub.w (-144,A6),D2; move.w (-138,A6),D3; sub.w
  (-142,A6),D3; muls.w D3,D2'), and goes before it, in the first load's
  stall, where they read through two (0x48276 `move.w (A4),D5; move.w
  (2,A4),D4; sub.w (A3),D5; sub.w (2,A3),D4').  Bead domain-pascal-dqtn. }
module reads_in_order;

type
  point_t = record x: integer; y: integer; end;

define one_base, two_bases;

function one_base(a, b, c, d: integer): integer32; options(val_param);
begin
  one_base := integer(a - b) * integer(c - d);
end;

procedure two_bases(in p, q: point_t; out r: point_t);
var
  dx, dy: integer;
begin
  dx := q.x - p.x;
  dy := q.y - p.y;
  r.x := dx + dy;
  r.y := dx - dy;
end;
