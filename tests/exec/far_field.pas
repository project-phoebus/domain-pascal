{ A field more than 32767 bytes from its pointer (bead
  domain-pascal-z64c): the displacement is added to an address register,
  and the pointer's own value is still good for what follows.
  call: RUN l:5 l:70000 -> l
  expect:
  => 70018
}
module far_field;
type
  big = record
    head: integer32;
    gap: array [0..34999] of integer;
    word_a: integer;
    word_b: integer;
    long_c: integer32;
  end;
  big_ptr = ^big;
var
  store: big;

function sum(p: big_ptr; x: integer32): integer32;
options(val_param);
begin
  p^.word_a := 3;
  p^.head := x;
  p^.word_b := p^.word_a + 1;
  p^.long_c := p^.head;
  p^.word_a := p^.word_a + p^.word_b;
  sum := p^.long_c + p^.word_a + p^.word_b;
end;

function run(a: integer32; b: integer32): integer32;
options(val_param);
var
  q: big_ptr;
  r: integer32;
begin
  q := addr(store);
  r := sum(q, b) + a;
  if q^.word_a <> 7 then r := 0;
  if q^.word_b = 4 then r := r + 2;
  run := r;
end;
