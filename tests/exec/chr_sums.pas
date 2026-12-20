{ Execution test (bead domain-pascal-3nqms): `chr' of a sum, formed in the
  byte: chars, words, longwords, a `mod', a shift and a masked char as
  operands, sums past 255 and below 0 cut to the byte (ref "Chr", p. 4-39:
  "number & 16#FF"), an element and a local changed by themselves.

  call: CHRS_$RUN
  expect:
    65
    97
    44
    251
    55
    102
    52
    66
    90
    200
    3
}
module chr_sums;
%include 'exec.ins.pas';
type
  name_t = array [1..8] of char;
var
  name: name_t;

procedure show(c: char); options(val_param); internal;
begin
  exec_$logv_l(ord(c));
end;

procedure sums(c: char; w: integer; l: integer32); options(val_param); internal;
var
  d: char;
begin
  d := chr(ord(c) - 32);
  show(d);
  show(chr(ord(d) + 32));
  show(chr(w + 44));
  show(chr(l - 5));
  show(chr((l + 1007) mod 10 + ord('0')));
  show(chr((ord(c) & 16#F) + 101));
  show(chr(rshft(w, 6) + 48));
end;

procedure chrs_$run;
var
  i: integer;
begin
  sums('a', 256, 0);
  name[3] := 'b';
  i := 3;
  name[i] := chr(ord(name[i]) - 32);
  show(name[3]);
  name[i + 1] := chr(58);
  name[i + 1] := chr(ord(name[i + 1]) + 32);
  show(name[4]);
  name[8] := chr(201);
  name[8] := chr(ord(name[8]) - 1);
  show(name[8]);
  i := 259;
  show(chr(i));
end;
