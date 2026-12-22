{ Golden: codegen-patterns 8.8b: under Rev 8.7.127 the sum of two words as
  an index is added as words, a `.w' index (/sys/hardcopy/prsvr 0x85F4;
  bead domain-pascal-hp2xk). }
module word_sum_index_rev8_7_127;
var
  buf: array[1..2048] of char;
function get(i, left: integer): char; options(val_param);
begin
  get := buf[i + left];
end;
