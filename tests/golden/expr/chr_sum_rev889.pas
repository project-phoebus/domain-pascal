{ codegen-patterns 8, "`chr` of a sum is formed in the byte", as Rev 8.89
  does it: the same but for a sum with a `mod' or `div', which is a word's,
  cc.m68k 0x0734E6 `jsr M$OIS$WLW; addq.w #8,SP; addi.w #48,D0' (reported by
  domain-c; bead domain-pascal-3nqms). }
module chr_sum_rev889;

type
  name_t = array [1..32] of char;

var
  name: name_t;
  digit: char;

procedure put(c: char); options(val_param); extern;

procedure chs_$case(c: char; i: integer); options(val_param);
begin
  digit := chr(ord(c) - 32);
  name[i] := chr(ord(name[i]) + 32);
end;

procedure chs_$digits(v: integer32; base: integer; w: integer); options(val_param);
begin
  digit := chr(v mod base + ord('0'));
  put(chr(rshft(w, 4) + 48));
end;
