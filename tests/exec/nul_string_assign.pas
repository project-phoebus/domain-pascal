{ Execution test: a string constant ending in a NUL (`'text'(0)`)
  assigned to a longer array of char: the text, its NUL one of its
  characters, then blanks to the array's end (ref p. 4-204), as for any
  text (codegen-patterns 5.2, "String constants").  Reported, not the
  kernel: SR10.2 /com/dmtvol copies a 16-byte cell by four `move.l` and
  fills the other 252 longwords with blanks.  An even-length text (its
  cell needs no pad) and an odd one (its cell padded with a 0), in the
  data (by longwords) and in the frame.

  call: NUL_STRING_ASSIGN_$RUN
  expect:
    mem 61 62 63 00 20 20 20 20
    mem 61 62 00 20 20 20 20 20
    mem 55 6e 61 62 6c 65 00 20 20 20 20 20
}
module nul_string_assign;
%include 'exec.ins.pas';
var g: array[1..8] of char;
    big: array[1..1024] of char;

procedure nul_string_assign_$run;
var f: array[1..8] of char;
begin
  g := 'abc'(0);
  exec_$log_mem(g, 8);
  f := 'ab'(0);
  exec_$log_mem(f, 8);
  big := 'Unable'(0);
  exec_$log_mem(big, 12);
end;
