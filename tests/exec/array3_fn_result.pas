{ Execution test: a function returning a 3-byte array of char, through
  the hidden address (Reported by ../source: db's dst, `yes_or_no(b):
  string3_t', the caller's temporary at (8,A6), the callee writing the
  three bytes through it).
  call: ARRAY3_FN_RESULT
  warns: best effort (not byte-identical): a string constant assigned to an array function result
  expect:
    mark 121
    mark 115
    mark 110
    mark 111
}
program array3_fn_result;
%include 'exec.ins.pas';

type string3_t = array[1..3] of char;
var s: string3_t;

function yes_or_no(b: integer32): string3_t;
begin
  if b <> 0 then yes_or_no := 'yes' else yes_or_no := 'no ';
end;

begin
  s := yes_or_no(1);
  exec_$mark(ord(s[1]));
  exec_$mark(ord(s[3]));
  s := yes_or_no(0);
  exec_$mark(ord(s[1]));
  exec_$mark(ord(s[2]));
end.
