{ Golden: codegen-patterns 8.8b: under Rev 8.7.271 the sum of two words as
  an index is computed in 32 bits, a `.l' index (/lib/ftnlib 0x12E8E; bead
  domain-pascal-hp2xk). }
module word_sum_index_rev8_7_271;
var
  buf: array[1..2048] of char;
function get(i, left: integer): char; options(val_param);
begin
  get := buf[i + left];
end;
