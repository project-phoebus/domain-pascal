{ Rev 8.89 builds a one-member set in the frame, empty when the member is
  beyond its bits (bead domain-pascal-p7au5): 33 is no member of a set of
  32, -1 neither; a member within the set by its type or a word's mask is
  set in a register.  Two such sets in one statement, and one taken away.
  dpc: --compiler-revision=8.89

  call: BOTH w:3 w:5 -> l
  call: BOTH w:33 w:31 -> l
  call: BOTH w:-1 w:0 -> l
  call: LESS w:3 -> l
  call: LESS w:35 -> l
  call: WORDS w:15 -> l
  call: WORDS w:17 -> l
  call: MASKED l:37 -> l
  call: BOUNDED w:4 -> l
  call: POSITIVE l:70 -> l
  expect:
    => 40
    => -2147483648
    => 1
    => -9
    => -1
    => 32768
    => 0
    => 32
    => 16
    => 64
}
module set_built_rev889;
type
  s32 = set of 0..31;
  s16 = set of 0..15;
  s_t = 0..20;
  long_t = 0..16#7FFFFFFF;

function both(a, b: integer): integer32; options(val_param);
var
  s: s32;
begin
  s := [];
  s := s + [a] + [b];
  both := integer32(s);
end;

function less(a: integer): integer32; options(val_param);
var
  s: s32;
begin
  s := [0..31];
  s := s - [a];
  less := integer32(s);
end;

function words(a: integer): integer32; options(val_param);
var
  s: s16;
begin
  s := [a];
  words := integer32(integer(s)) & 16#FFFF;
end;

function masked(a: integer32): integer32; options(val_param);
var
  s: s32;
begin
  s := [a & 31];
  masked := integer32(s);
end;

function bounded(a: s_t): integer32; options(val_param);
var
  s: s32;
begin
  s := [a];
  bounded := integer32(s);
end;

function positive(a: long_t): integer32; options(val_param);
var
  s: s32;
begin
  s := [];
  s := s + [a & 31];
  positive := integer32(s);
end;
