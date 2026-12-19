{ codegen-patterns 8: a word difference, sum or product given to a word
  type transfer is the word operation, also where the value is widened
  (ref "Type Transfer Functions", p. 4-198: `INTEGER16(x + y)' "ignores
  the possibility of integer overflow").  `sub.w; muls.w' for the product
  of a word difference and a word is SR10.2 /lib/gprlib GDM_$$CLIP_I2's
  (0x48298..0x482AE). }
module transfer_widened;

function difference(a, b: integer): integer32; options(val_param);
begin
  difference := integer(a - b);
end;

function product(a, b, c: integer): integer32; options(val_param);
begin
  product := integer(a - b) * c;
end;

function sum(a, b: integer; l: integer32): integer32; options(val_param);
begin
  sum := integer(a + b) + l;
end;
