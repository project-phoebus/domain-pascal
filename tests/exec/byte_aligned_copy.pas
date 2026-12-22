{ Execution test (codegen-patterns 5.2; bead domain-pascal-9f1vc): a record
  or array of byte alignment (ref 3.15.6.3, p. 3-69) reached through a
  pointer is copied byte by byte (SR10.2 /sys/ns/ns_helper 0x99A6 `lea; lea;
  moveq #17,D1; move.b (A3)+,(A4)+; dbf'): it may lie at an odd address,
  where a word or longword access traps.

  call: BAC_$RUN -> l
  expect:
    => 1111
}
module byte_aligned_copy;

type
  change_t = [aligned(0)] packed record
    a: array[1..9] of integer;
  end;
  change_ptr_t = ^change_t;
  words_t = [aligned(0)] array[1..6] of integer;
  words_ptr_t = ^words_t;

var
  buf: array[0..63] of char;

procedure copy_change(in p, q: change_ptr_t); options(val_param);
begin
  q^ := p^;
end;

procedure copy_words(in p, q: words_ptr_t); options(val_param);
begin
  q^ := p^;
end;

procedure fill;
var
  i: integer;
begin
  for i := 0 to 63 do
    buf[i] := chr(i);
end;

{ Whether n bytes from `from' stand at `to', and those beside are as filled. }
function moved(from_at, to_at, n: integer): boolean; options(val_param);
var
  i: integer;
begin
  moved := (ord(buf[to_at - 1]) = to_at - 1) and then
           (ord(buf[to_at + n]) = to_at + n);
  for i := 0 to n - 1 do
    if ord(buf[to_at + i]) <> from_at + i then
      moved := false;
end;

function bac_$run: integer32;
var
  r: integer32;
begin
  r := 0;
  fill;
  copy_change(change_ptr_t(addr(buf[3])), change_ptr_t(addr(buf[31])));
  if moved(3, 31, 18) then r := r + 1;
  fill;
  copy_change(change_ptr_t(addr(buf[2])), change_ptr_t(addr(buf[33])));
  if moved(2, 33, 18) then r := r + 10;
  fill;
  copy_words(words_ptr_t(addr(buf[5])), words_ptr_t(addr(buf[40])));
  if moved(5, 40, 12) then r := r + 100;
  fill;
  copy_words(words_ptr_t(addr(buf[4])), words_ptr_t(addr(buf[20])));
  if moved(4, 20, 12) then r := r + 1000;
  bac_$run := r;
end;
