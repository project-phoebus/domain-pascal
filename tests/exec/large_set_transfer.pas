{ Execution test (codegen-patterns 5.1; gprlib gap 128, bead
  domain-pascal-lbdu): the type transfer of a 32-byte set to another set
  type of the same size (ref p. 4-197): assigned, from a variable and from
  a union, tested, compared and joined (/lib/gprlib set_event_mask 0x1B83C
  `moveq #7,D1; move.l (A2)+,(A3)+; dbf D1').

  call: LARGE_SET_TRANSFER_$RUN
  expect:
    3 4 1 2
    11101
}
module large_set_transfer;

type
  keys_t = set of char;
  levels_t = set of 0..255;
  key_t = record hdr: integer32; levels: levels_t; end;

var
  key: key_t;

function size_of(in s: levels_t): integer;
var
  i, n: integer;
begin
  n := 0;
  for i := 0 to 255 do
    if i in s then n := n + 1;
  size_of := n;
end;

procedure route(in keys: keys_t);
var
  c: char;
  l: levels_t;
begin
  key.hdr := 0;
  key.levels := levels_t(keys);
  write(size_of(key.levels):1);
  key.levels := levels_t(keys + ['z']);
  write(' ', size_of(key.levels):1);
  l := key.levels - levels_t(keys);
  write(' ', size_of(l):1);
  l := levels_t(keys) * [0..100];
  writeln(' ', size_of(l):1);
  c := 'a';
  write(ord(c in keys) & 1:1);
  write(ord(97 in key.levels) & 1:1);
  write(ord(122 in key.levels) & 1:1);
  write(ord(levels_t(keys) = key.levels) & 1:1);
  key.levels := levels_t(keys);
  writeln(ord(levels_t(keys) = key.levels) & 1:1);
end;

procedure large_set_transfer_$run;
begin
  route(['A', 'a', chr(200)]);
end;
