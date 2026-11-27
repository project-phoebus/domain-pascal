{ Execution test: a character array compared with a shorter string
  constant, the constant padded with blanks to the array's length (ref p.
  4-26, as an assignment pads it; Reported by ../source: SR10.2 /com/siorf
  `if filename = 'stdout'' against the 256-byte cell 0xA234).

  call: STRING_PAD_COMPARE_$EQ @w:0 -> w
  call: STRING_PAD_COMPARE_$EQ @w:1 -> w
  call: STRING_PAD_COMPARE_$EQ @w:2 -> w
  call: STRING_PAD_COMPARE_$NE @w:0 -> w
  call: STRING_PAD_COMPARE_$NE @w:1 -> w
  expect:
    => 1
    => 0
    => 0
    => 0
    => 1
}
module string_pad_compare;
%include 'exec.ins.pas';

type
  name_t = array[1..12] of char;

var
  n: name_t;

function string_pad_compare_$eq(in k: integer): integer;
begin
  case k of
    0: n := 'stdout';
    1: n := 'stdoutx';
    otherwise n := 'stdout     x';
  end;
  if n = 'stdout' then string_pad_compare_$eq := 1
  else string_pad_compare_$eq := 0;
end;

function string_pad_compare_$ne(in k: integer): integer;
begin
  if k = 0 then n := 'ab' else n := 'abc';
  if 'ab' <> n then string_pad_compare_$ne := 1
  else string_pad_compare_$ne := 0;
end;
