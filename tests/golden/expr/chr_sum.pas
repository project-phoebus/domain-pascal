{ codegen-patterns 8, "`chr` of a sum is formed in the byte": a char plus a
  constant, 0xE4E126 `addi.b #32,D0' and 0xE1B422 `moveq #64,D0; add.b
  D2,D0'; a shifted word, 0xE54012 `addi.b #48,D0'; a `mod', 0xE6A8C4 `jsr
  M$OIU$WLW; addq.w #8,SP; addi.b #48,D0'; an element changed by itself,
  NAME_$INIT 0xE3184E `moveq #32,D5; add.b D5,(-1,A5,D0.w)'.  (Bead
  domain-pascal-3nqms.) }
module chr_sum;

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
