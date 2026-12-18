{ Execution test (/lib/gprlib gap 162, bead domain-pascal-6b7p;
  codegen-patterns 8): the quotient and the remainder of a word
  expression computed in 32 bits, used as a longword, are the longword
  ones (gpr_$$clip_trap_list 0x57B2C M$DIS$LLW): `divs.w` leaves the
  dividend where the quotient does not fit a word.

  call: WSQ_$DIV w:30000 w:30000 w:1
  call: WSQ_$DIV w:-30000 w:30000 w:3
  call: WSQ_$DIV w:7 w:5 w:4
  call: WSQ_$MOD w:30000 w:30000 w:7 -> l
  call: WSQ_$MOD w:30000 w:30000 w:1 -> l
  call: WSQ_$MOD w:30000 w:30000 w:32000 -> l
  call: WSQ_$MOD w:-30000 w:30000 w:31999 -> l
  call: WSQ_$MODC w:30000 w:30000 -> l
  call: WSQ_$NEST w:30000 w:30000 w:1 -> l
  call: WSQ_$CUT l:900000001 w:1 -> l
  call: WSQ_$CUT l:40000 w:1 -> l
  expect:
    900000001
    -299999999
    9
    => 4
    => 0
    => 0
    => -28125
    => 2
    => 900000001
    => -5887
    => -25536
}
module word_sum_quotient;
%include 'exec.ins.pas';

procedure wsq_$div(a, b, c: integer); val_param;
var
  x: integer32;
begin
  x := (a * b + c) div c;
  exec_$log_l(x);
end;

function wsq_$mod(a, b, c: integer): integer32; val_param;
begin
  wsq_$mod := (a * b) mod c;
end;

{ the division inside a longword sum }
function wsq_$nest(a, b, c: integer): integer32; val_param;
begin
  wsq_$nest := (a * b) div c + 1;
end;

{ a transfer to the shorter type keeps the low-order part }
function wsq_$cut(l: integer32; c: integer): integer32; val_param;
begin
  wsq_$cut := integer(l div c);
end;

{ a remainder by a constant, in a longword product }
function wsq_$modc(a, b: integer): integer32; val_param;
begin
  wsq_$modc := (a * b) mod 12 * 153 + 2;
end;
