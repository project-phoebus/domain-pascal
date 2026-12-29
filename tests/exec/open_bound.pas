{ Execution test (Reported by ../source): `*' as an array's upper bound,
  taken from the initial value (ref 3.11.1.5, p. 3-42: the bounds 18, 22 and
  4 of its example), from a string with a character code behind it (ref
  2.1.5) and from lists with counts and keys; and nil for a `univ' parameter
  of one byte, the address of four bytes of zeros.

  call: OPEN_BOUND_$SIZES
  call: OPEN_BOUND_$NIL -> l
  expect:
    18
    22
    4
    12
    0
    5
    7
    9
    35
    6
    => 0
}
module open_bound;
%include 'exec.ins.pas';

const
  msg5 = 'And this is message 5.';

type
  x_string = packed array[0..0] of char;

var
  init4: array[1..*] of char := 'This is message 4.';
  init5: array[1..*] of char := msg5;
  init6: array[1..*] of integer16 := [1, -17, 35, 46];
  hello: array[0..*] of char := 'Hello, world'(0);
  fill: array[1..*] of integer := [2 of 3, 9, 4 of 1];
  keyed: array[1..*] of integer := [4 := 7, 8, 2 := 5, 9 := 6];
  two: array[1..*, 1..3] of char := ['abc', 'def'];

procedure open_bound_$sizes;
begin
  exec_$log_l(lastof(init4));
  exec_$log_l(lastof(init5));
  exec_$log_l(lastof(init6));
  exec_$log_l(lastof(hello));
  exec_$log_l(ord(hello[12]));
  exec_$log_l(keyed[2]);
  exec_$log_l(lastof(fill));
  exec_$log_l(lastof(keyed));
  exec_$log_l(init6[3]);
  exec_$log_l(sizeof(two));
end;

function first(in s: univ x_string): integer32;
begin
  first := ord(s[0]);
end;

function open_bound_$nil: integer32;
begin
  open_bound_$nil := first(nil);
end;
