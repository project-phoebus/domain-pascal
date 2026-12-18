{ Execution test (bead domain-pascal-xbb1): a set of a word or a longword
  as a larger set's value ("Set Operations", pp. 4-173..4-176; ref 3.9.3:
  member k is member k whatever the sizes): assigned, combined, compared
  and passed by address.  On a little-endian target the small set is a
  native integer, the larger one a big-endian byte string.
  Best effort, no kernel site.

  call: SET_WIDEN_$RUN w:13
  expect:
    1: 2 13
    2: 2 13 100
    3: 13
    4: 100
    5: 2 20 31
    6: 2 13 20 31
    7: 20
    8: yes no
    9: 2 5 13
    10: 2 9 47
}
module set_widen;
%include 'exec.ins.pas';

type
  s_t = set of 0..111;
  word_t = set of 0..15;
  long_t = set of 0..31;
var
  s, f: s_t;
  t: set of 0..47;
  w: word_t;
  l: long_t;

procedure show(in n: integer; in s: s_t);
var
  k: integer;
begin
  write(n:1, ':');
  for k := 0 to 111 do
    if k in s then write(' ', k:1);
  writeln;
end;

procedure set_widen_$run(n: integer); options(val_param);
begin
  w := [2, n];
  l := [2, 20, 31];
  f := [100];
  s := w;
  show(1, s);
  s := f + w;
  show(2, s);
  s := [13, 100];
  f := s * w;
  show(3, f);
  f := s - w;
  show(4, f);
  t := l;
  s := t;
  show(5, s);
  t := t + w;
  s := t;
  show(6, s);
  t := l - w - [31];
  s := t;
  show(7, s);
  s := [0..111];
  write('8:');
  if s >= f + w then write(' yes') else write(' no');
  if f >= s * w then writeln(' yes') else writeln(' no');
  show(9, w + [5]);
  t := [9, 47];
  show(10, t + (l * [2]));
end;
