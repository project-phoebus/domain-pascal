{ An operator on two calls' results keeps the first in a frame temporary
  (codegen-patterns 1.1, "Two calls in one statement"; bead
  domain-pascal-r9sq):
  - blocked: AST_$REMOVE_CORRUPTED_PAGE 0xE072AA `move.b D0,(-18,A6);
    ...; or.b (-18,A6),D0`;
  - valid: SMD_$BLT_U 0xE6FB2A `and.b (-4,A6),D0`;
  - area: SR10.2 /lib/gprlib signed_area 0x6FF8A, the right product
    first, `sub.l (-12,A6),D0`;
  - dist: /lib/gprlib 0x20368..0x2038C, one slot used twice. }
module kept_result;
define blocked, valid, area, dist;
function tst(n: integer): boolean; extern; options(val_param);
function ok(p: univ_ptr): boolean; extern; options(val_param);
function blocked: boolean;
begin
  blocked := tst(18) or tst(20);
end;
function valid(p: univ_ptr; q: univ_ptr): boolean; options(val_param);
begin
  valid := ok(p) and ok(q);
end;
function area(a: integer32; b: integer32; c: integer32; d: integer32): integer32;
  options(val_param);
begin
  area := a * d - b * c;
end;
function dist(a: integer32; b: integer32; c: integer32): integer32;
  options(val_param);
begin
  dist := a * a + b * b + c * c;
end;
