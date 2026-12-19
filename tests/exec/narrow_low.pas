{ Exec: a longword expression used as a word, computed in words from its
  variables' low words (codegen-patterns 8, "Narrowing a computed value";
  bead domain-pascal-1uj8): sums, differences, products, left shifts (by 16
  and by a variable too), masks, `-' and `~', as an argument, a function
  result and an assignment, of values beyond a word; with a right shift,
  a division or a wide mask the high bits still count.

  call: NL_$RUN w:1 l:70000 l:-100003 -> w
  call: NL_$RUN w:2 l:70000 l:-100003 -> w
  call: NL_$RUN w:3 l:70000 l:-100003 -> w
  call: NL_$RUN w:4 l:70000 l:-100003 -> w
  call: NL_$RUN w:5 l:70000 l:-100003 -> w
  call: NL_$RUN w:6 l:70000 l:-100003 -> w
  call: NL_$RUN w:7 l:70000 l:-100003 -> w
  call: NL_$RUN w:8 l:70000 l:-100003 -> w
  call: NL_$RUN w:9 l:70000 l:-100003 -> w
  call: NL_$RUN w:10 l:70000 l:-100003 -> w
  call: NL_$RUN w:11 l:70000 l:-100003 -> w
  call: NL_$RUN w:12 l:70000 l:-100003 -> w
  expect:
    => 17856
    => 5824
    => 8432
    => 11780
    => -4435
    => -31102
    => -3856
    => 5
    => -30536
    => -24467
    => -13277
    => 16611
}
module narrow_low;
var
  g, h: integer32;

function same(w: integer): integer; options(val_param, internal);
begin
  same := w;
end;

function nl_$run(what: integer; a, b: integer32): integer;
  options(val_param);
var
  w, k: integer;
  l: integer32;
begin
  g := a; h := b; k := 5; l := a - b;
  case what of
    1: w := g * 4;
    2: w := same(g * h * 4);
    3: w := same((l + 1) * 12);
    4: w := what + g * 32;
    5: w := -g + (h & 31);
    6: w := ~(g ! h);
    7: w := lshft(l, k) - g;
    8: w := lshft(g, 16) + k;
    9: w := rshft(g, 3) * 4;
    10: w := g div 7 + h;
    11: w := (g & 16#1FFFF) * 3 - xor(h, g);
    12: w := same(l - g * k);
  end;
  nl_$run := w;
end;
