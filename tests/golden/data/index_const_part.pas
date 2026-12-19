{ A constant part in an index, and constants multiplied into a register
  (codegen-patterns 5.2, "The form of a scaled index"; 8,
  "Multiplication by a constant").

  - shift_down: `a[j] := a[j + 1]' by an integer: the source's computed
    index is the word form, the destination's variable the longword one
    (ACL_$DELETE_PROJ 0xE47FD2..0xE47FEA, SMD_$ALLOC_HDM 0xE6D9F2..
    0xE6DA00).
  - by_280: x280 (odd part 35), `mulu.w' (SMD_$REL_DISPLAY, SAU7
    0x3C481EBC).
  - masked: a masked longword times 84, the constant in the register first
    (HINT_$GET_HINTS 0xE4998E..0xE4999A `moveq #63,D3; moveq #84,D5;
    and.w D0,D3; ...; muls.w D3,D5', `.l').
  - by_7680: 15 x 512, a multiply (SAU7 0x3C495A06). }
module index_const_part;
type
  pinteger = 0..65535;
  small = 0..15;
  r84 = record a: array[1..42] of integer; end;
  r280 = record a: array[1..140] of integer; end;
var
  longs: array[1..8] of integer32;
  cs: array[0..63] of r84;
  us: array[0..15] of r280;

procedure shift_down(j: integer); options(val_param);
begin
  longs[j] := longs[j + 1];
end;

function by_280(u: small): integer; options(val_param);
begin
  by_280 := us[u].a[2];
end;

function masked(k: integer32): integer; options(val_param);
begin
  masked := cs[k & 63].a[1];
end;

function by_7680(w: integer): integer; options(val_param);
begin
  by_7680 := w * 7680;
end;
