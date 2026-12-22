{ Golden: codegen-patterns 7: under a given compiler revision the pass
  counter of a `for' over a longword has a word in the frame when both
  bounds are constants (/lib/pmlib copy_page_nz
  0x296D0 `link #-24': 16 of locals, 2 for `0 to 255'; bead
  domain-pascal-veh9d). }
module long_count_rev8_7_127;
procedure use(in out a, b: integer32); extern;
procedure constant;
var
  s, d, i: integer32;
begin
  for i := 0 to 255 do
    use(s, d);
end;
