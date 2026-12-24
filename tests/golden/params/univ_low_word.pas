{ A longword constant for a 2-byte `univ` parameter (codegen-patterns 1.5):
  the address of a word cell holding its low half (SR10.2 /com/db
  vol_$validate_lvl 0x22930, cell 0x229A0 `A987` for FEDCA987; bead
  domain-pascal-x9srt). }
module univ_low_word;
const
  cookie = -16#01235679;
procedure show(in a: univ integer); extern;
procedure p;
begin
  show(cookie);
end;
