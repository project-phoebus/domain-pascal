{ Golden: codegen-patterns 12 "An array index of boolean type" (bead
  domain-pascal-6zsaq): `ord' of a boolean is its top bit, `lsr.b #7',
  then the byte moved into a cleared register (SIO2681_$SET_LINE
  0xE1D2F0..0xE1D2FC; cc.a88k 0xB46B6, a longword). }
module ord_boolean;

function as_long(b: boolean; n: integer32): integer32; options(val_param);
begin
  as_long := n + ord(b);
end;

function as_word(a, b: integer): integer; options(val_param);
begin
  as_word := a + ord(b > 3);
end;
