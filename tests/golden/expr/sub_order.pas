{ A difference whose right operand is computed evaluates that one first
  (codegen-patterns 8, "Differences"; bead domain-pascal-y8pe):
  - 0xE6EDB6 (SMD_$BLT) `move.w (16,A2),D0; move.w (24,A2),D1; lsr.w
    #4,D0; lsr.w #4,D1; sub.w D0,D1`, `x div 16 - y div 16`;
  - SR10.2 /lib/gprlib tri_decomp 0x70B30, two `muls.w` products;
  - 0xE02BFE..0xE02C04 `move.w D2,D1; move.w D3,D0; addq.w #1,D1; sub.w D1,D0`, a
    variable on the left;
  - a sum keeps its left operand first (/lib/gprlib 0x482AC). }
module sub_order;
type
  uword = 0..65535;
define shifts, products, variable, sum;
function shifts(a: uword; b: uword): uword; options(val_param);
begin
  shifts := rshft(b, 4) - rshft(a, 4);
end;
function products(a: integer; c: integer; b: integer; d: integer): integer32;
  options(val_param);
begin
  products := a * c - b * d;
end;
function variable(a: integer; b: integer): integer; options(val_param);
begin
  variable := a - (b + 1);
end;
function sum(a: integer; c: integer; b: integer; d: integer): integer32;
  options(val_param);
begin
  sum := a * c + b * d;
end;
