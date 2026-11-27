{ Golden: codegen-patterns 1.5, constants passed by address: a
  one-character literal for a character array formal is the string of
  that character padded with blanks, one cell with an equal longer
  literal (Reported by ../source: SR10.2 /com/prf, `' '` to a
  name_$pname_t, the image's 256-blank cell). }
module char_literal_array_arg;
type pname = array[1..256] of char;
procedure p(in s: pname; n: integer); extern;
procedure q;
begin
  p(' ', 0);
  p('  ', 0);
end;
