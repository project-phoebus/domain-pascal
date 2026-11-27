{ Execution test: a string constant indexed as the `array[1..n] of char'
  its code-section cell holds (Reported by ../source: SR10.2
  /com/send_alarm send_messages, `home[len + i] := user_mbx[i]', `lea
  (0x9edc,PC),A0; move.b (-1,A0,D1.w),...').  Not in the reference;
  best effort.
  call: INDEX_STRING_CONST
  warns: best effort (not byte-identical): indexing a string constant
  expect:
    mark 97
    mark 98
    mark 99
    mark 99
}
program index_string_const;
%include 'exec.ins.pas';

const s = 'abc';

var a: array[1..3] of char;
    i: integer;

begin
  for i := 1 to 3 do a[i] := s[i];
  for i := 1 to 3 do exec_$mark(ord(a[i]));
  exec_$mark(ord(s[3]));
end.
