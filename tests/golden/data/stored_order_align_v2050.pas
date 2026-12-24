{ Statics in the source's own order: 4 to 7 bytes at multiples of 4
  (codegen-patterns 2, "Static data"; bead domain-pascal-p2wdt;
  /etc/netmain get_data's flags +0x694, +0x69C, +0x6A4, box_pick's
  raw_regions +0x2F50); under `v2050` initialised arrays too, but for a string
  (/etc/netmain log_helps +0x14EC, screens +0x1528, what_string +0x14FE). }
module stored_order_align_v2050;
var
  n: integer;
  used: array[1..5] of boolean;
  at_end: array[1..5] of boolean;
  last: integer;
  regions: set of 0..31;
  k: integer;
  tag: array[1..4] of char := ['a', 'b', 'c', 'd'];
  t: record a, b, c: integer end;
  words: array[1..3] of integer := [1, 2, 3];
  m: integer;
  rows: array[1..2] of record p, q: integer32 end := [[1, 2], [3, 4]];

procedure touch;
begin
  n := 1;
  used[1] := true;
  at_end[1] := true;
  last := 2;
  regions := [];
  k := 3;
  tag[1] := 'x';
  t.a := 4;
  words[1] := 5;
  m := 6;
  rows[2].q := 700000;
end;
