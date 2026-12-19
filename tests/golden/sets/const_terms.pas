{ Golden: constant members added to and taken from a longword set
  (codegen-patterns 5.1).
  - A set held in a register is changed in place: cc.m68k
    registers_consumed_by_tree_operator 0xEC76C `ori.l #0x1000000,D2'
    (bead domain-pascal-061i); SIO_$K_SET_PARAM 0xE68112 `andi.l #-33,D2'.
  - As a value, a longword set's members 7 to 15 alone are `ori.w', cc.m68k
    def_blk_skeleton 0x489C8 (bead domain-pascal-18um). }
module const_terms;

type
  attrs = set of 0..20;
  words = set of 0..15;

procedure ct_$next(k: integer); options(val_param); extern;

function ct_$held(k: integer): attrs; options(val_param);
var
  s: attrs;
begin
  s := [];
  while k > 0 do begin
    ct_$next(k);
    if k = 3 then
      s := s + [9]
    else if k = 4 then
      s := s - [9];
    k := k - 1;
  end;
  ct_$held := s;
end;

function ct_$held_word(k: integer): words; options(val_param);
var
  s: words;
begin
  s := [];
  while k > 0 do begin
    ct_$next(k);
    if k = 3 then
      s := s + [1];
    k := k - 1;
  end;
  ct_$held_word := s;
end;

procedure ct_$value(in s: attrs; out t: attrs);
begin
  t := s - [11] + [10];
end;
