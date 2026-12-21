{ Execution test: `--size-class-layout`'s large statics (codegen-patterns
  2, "Size-class layout"; Reported by ../source: SR10.2 /com/pst, ctnode,
  fpat, lst).  The largest statics of a unit with too much data for A5
  (`rest` is there to make it so with `lists`) come after the size classes
  and the `--data-temps` bytes, in reverse declaration order, and are
  addressed absolutely: `lists` (16400 bytes) starts below 0x8000, `names`
  and `infos` beyond, `infos` 60000 bytes or more into the region (its
  base biased).  Each is written through elements, fields, a `with`, a
  `for` loop, an argument passed by address and a block copy, and read
  back; the small statics around them keep their values.

  dpc: --size-class-layout --data-temps=0x10
  call: LARGE_STATICS_$RUN @w:3 -> l
  call: LARGE_STATICS_$SUM @w:5 -> l
  expect:
    => 1234567
    => 650
}
module large_statics;
%include 'exec.ins.pas';

type
  list_t = record n: integer; pad: integer; l: array[1..2049] of integer32; end;
  name_t = array[1..80] of char;
  info_t = array[1..128] of integer32;

var
  infos: array[0..1, 1..100] of info_t;
  names: array[1..1024] of name_t;
  lists: array[0..1] of list_t;
  rest: array[1..12000] of char;
  small: array[1..4] of integer32;
  count: integer;
  flag: boolean;

procedure put(var x: integer32; in v: integer32);
begin
  x := v;
end;

function large_statics_$run(in i: integer): integer32;
var t: info_t;
begin
  flag := true;
  count := 7;
  small[2] := 5;
  lists[1].n := 3;
  rest[i] := 'r';
  lists[0].l[i] := 1000000;
  names[i][80] := 'z';
  infos[1, i][128] := 200000;
  put(infos[1, i + 1][1], 30000);
  with lists[1] do l[2049] := 4567;
  t := infos[1, i];
  infos[0, 50] := t;
  if flag and (count = 7) and (small[2] = 5) and (names[i][80] = 'z')
     and (lists[1].n = 3) and (rest[i] = 'r') then
    large_statics_$run := lists[0].l[i] + infos[0, 50][128]
                          + infos[1, i + 1][1] + lists[1].l[2049]
  else
    large_statics_$run := -1;
end;

function large_statics_$sum(in n: integer): integer32;
var k: integer; s: integer32;
begin
  for k := 1 to n do infos[1, k][1] := k * 10 + 100;
  s := 0;
  for k := 1 to n do s := s + infos[1, k][1];
  large_statics_$sum := s + small[2] * 10 - 50;
end;
