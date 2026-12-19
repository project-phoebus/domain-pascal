{ Execution test: a word sum, difference, product or negation given to a
  word type transfer and then widened.  Ref "Type Transfer Functions"
  (p. 4-198): `INTEGER16(x + y)' asks for the 16-bit operation and
  "ignores the possibility of integer overflow"; without it the operands
  are 32-bit integers (ref 4.3.1, p. 4-5).  The word value is widened by
  the sign of the transfer's type.  Bead domain-pascal-3rzu.
  call: TRANSFER_WIDENED_$MAIN w:32767 w:-1 l:100000
  expect:
    32768
    -32768
    -65536
    67232
    32766
    32767
    -32767
    1
    32768
    -32768
}
module transfer_widened;
%include 'exec.ins.pas';

type
  uword = 0..65535;

procedure transfer_widened_$main(a, b: integer; l: integer32);
  options(val_param);
var
  r: integer32;
  m: integer;
begin
  r := a - b;                     exec_$log_l(r);
  r := integer(a - b);            exec_$log_l(r);
  r := integer(a - b) * 2;        exec_$log_l(r);
  r := integer(a - b) + l;        exec_$log_l(r);
  r := integer(a + b);            exec_$log_l(r);
  r := integer(a * a) * a;        exec_$log_l(r);
  r := -integer(a);               exec_$log_l(r);
  r := integer(a * a);            exec_$log_l(r);
  r := uword(a - b);              exec_$log_l(r);
  m := -32768;
  r := integer(-m);               exec_$log_l(r);
end;
