{ Execution test: `[long]' on a small integer subrange (ref 3.15.5,
  p. 3-61: "the compiler uses all of the bits in the larger object"), a
  longword of that range.  Its index is its low word, scaled and used as
  a word (DOMAIN C 6.9, cc.a88k 0x209746 `addq.l #1,0x48110C', 0x20975E
  `move.w 0x48110E,D0; lsl.w #2,D0; move.l A0,(-4,A1,D0.w)').  A stack
  with such a depth, a signed one compared with 0, a record field and
  its size, value and by-address parameters, a loop index and a set
  member.

  call: LS_$RESET
  call: LS_$PUSH l:100
  call: LS_$PUSH l:200
  call: LS_$PUSH l:-300
  call: LS_$POP -> l
  call: LS_$POP -> l
  call: LS_$DEPTH -> l
  call: LS_$TOP_ODD -> w
  call: LS_$BELOW l:-1 -> w
  call: LS_$BELOW l:0 -> w
  call: LS_$FIELD l:3 -> l
  call: LS_$SIZES -> w
  call: LS_$BY_ADDR @l:2 -> w
  call: LS_$SUM l:16 -> w
  call: LS_$MEMBER l:5 -> w
  call: LS_$MEMBER l:6 -> w
  expect:
    => -300
    => 200
    => 1
    => 1
    => 1
    => 0
    => 103
    => 808
    => 2046
    => 152
    => 1
    => 0
}
module long_subrange;

type
  depth_t = [long] 0..16;
  sdepth_t = [long] -1..16;
  rec_t = record a: integer; d: depth_t; b: integer; end;
  r46 = record v: integer; pad: array[1..22] of integer; end;
var
  depth: depth_t;
  tab: array[1..16] of integer32;
  recs: array[0..16] of r46;

procedure ls_$reset;
var
  i: integer;
begin
  depth := 0;
  for i := 0 to 16 do
    recs[i].v := i + 1;
end;

procedure ls_$push(v: integer32); options(val_param);
begin
  depth := depth + 1;
  tab[depth] := v;
end;

function ls_$pop: integer32;
begin
  ls_$pop := tab[depth];
  depth := depth - 1;
end;

function ls_$depth: integer32;
begin
  ls_$depth := depth;
end;

function ls_$top_odd: integer;
begin
  if odd(depth) then
    ls_$top_odd := 1
  else
    ls_$top_odd := 0;
end;

function ls_$below(d: sdepth_t): integer; options(val_param);
begin
  if d < 0 then
    ls_$below := 1
  else
    ls_$below := 0;
end;

function ls_$field(d: depth_t): integer32; options(val_param);
var
  r: rec_t;
begin
  r.a := 100;
  r.d := d;
  r.b := 7;
  ls_$field := r.d + r.a;
end;

function ls_$sizes: integer;
begin
  ls_$sizes := sizeof(depth_t) * 200 + sizeof(rec_t);
end;

function ls_$by_addr(in d: depth_t): integer;
begin
  ls_$by_addr := recs[d].v + 2043;
end;

function ls_$sum(n: depth_t): integer; options(val_param);
var
  i: depth_t;
  s: integer;
begin
  s := 0;
  for i := 1 to n do
    s := s + recs[i].v;
  ls_$sum := s;
end;

function ls_$member(d: depth_t): integer; options(val_param);
begin
  if d in [1, 3, 5, 7] then
    ls_$member := 1
  else
    ls_$member := 0;
end;
