{ Execution test (bead domain-pascal-k7c4g): `div' and `mod' of a word
  widened by `integer32' used as a longword, by a word and by a constant.

  call: WIDENED_DIV_$RUN w:-32768 w:-1
  call: WIDENED_DIV_$RUN w:32767 w:10
  call: WIDENED_DIV_$RUN w:-1234 w:7
  call: WIDENED_DIV_$RUN w:1234 w:-7
  expect:
    32768
    0
    32768
    -3276
    -8
    -4096
    0
    8
    -8
    1
    3276
    7
    3276
    3276
    7
    4095
    7
    6
    7
    1
    -176
    -2
    -176
    -123
    -4
    -154
    -2
    -6
    -4
    -176
    2
    -176
    123
    4
    154
    2
    -6
    4
}
module widened_div;
%include 'exec.ins.pas';

procedure widened_div_$run(w, d: integer); options(val_param);
var
  l: integer32;
  s: integer;
begin
  l := integer32(w) div d; exec_$log_l(l);
  l := integer32(w) mod d; exec_$log_l(l);
  l := integer32(w) div integer32(d); exec_$log_l(l);
  l := integer32(w) div 10; exec_$log_l(l);
  l := integer32(w) mod 10; exec_$log_l(l);
  l := integer32(w) div 8; exec_$log_l(l);
  l := integer32(w) mod 8; exec_$log_l(l);
  l := integer32(w) div d mod 10; exec_$log_l(l);
  s := integer32(w) mod 10; exec_$log_l(s);
  if integer32(w) div d > 100 then exec_$log_l(1);
end;
