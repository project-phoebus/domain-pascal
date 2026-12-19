{ Execution test: `for' indices that nothing reads, which have no place of
  their own in the frame (NETBUF_$DEL_PAGES 0xE0EB26 `link #-16'; bead
  domain-pascal-dg46), indices with a constant part (`a[j] := a[j + 1]',
  ACL_$DELETE_PROJ 0xE47FD2; bead domain-pascal-an2n) and multiplications
  by constants of three-bit odd parts and by 7680 (SAU7 0x3C481EBC `mulu.w
  #280', 0x3C495A06 `mulu.w #7680'; bead domain-pascal-irb4).  Such
  indices nested, stepping loops at two depths, stepped by a nested
  routine, with run-time bounds and with a call in the loop.  A row
  stepped by a longword index and by a word one in the same loop
  (DISK_$GROW_QBLK_POOL 0xE3BDC4 `moveq #64,D1', `.l', and 0xE3BDC8
  `moveq #64,D0', `.w'; bead domain-pascal-ikj8), upwards and downwards.

  call: IF_$NEST w:3 w:4 -> w
  call: IF_$TWO_DEPTHS w:3 w:4 w:2 -> w
  call: IF_$UPLEVEL w:3 w:5 -> w
  call: IF_$SHIFT w:2 -> w
  call: IF_$SHIFT_NEG w:-3 -> w
  call: IF_$FACTORS w:3 -> l
  call: IF_$FACTORS w:-2 -> l
  call: IF_$ELEMS w:5 -> w
  call: IF_$LINK w:2 -> w
  call: IF_$DOWN w:3 -> w
  expect:
    => 12
    => 20
    => 18
    => 3456
    => 5
    => 1809
    => -1206
    => 555
    => 1234
    => 321
}
module index_forms;

type
  r70 = record v: integer; pad: array[1..34] of integer; end;
  r76 = record v: integer; pad: array[1..37] of integer; end;
  r276 = record v: integer; pad: array[1..137] of integer; end;
  bp = ^blk;
  blk = record next: bp; v: integer32; pad: array[1..28] of integer; end;
  small4 = 1..4;
var
  pool: array[1..3] of array[1..5] of blk;
  total: integer;
  small: array[1..7] of integer32;
  low: array[-4..4] of integer;
  a70: array[0..7] of r70;
  a76: array[0..7] of r76;
  a276: array[0..7] of r276;

procedure bump; internal;
begin
  total := total + 1;
end;

function if_$nest(n, m: integer): integer; options(val_param);
var
  i, j: integer;
begin
  total := 0;
  for i := 1 to n do
    for j := 1 to m do
      bump;
  if_$nest := total;
end;

function if_$two_depths(n, m, k: integer): integer; options(val_param);
var
  i, j: integer;
begin
  total := 0;
  for i := 1 to n do
    for j := 1 to m do
      bump;
  for j := 1 to k do
    for i := 1 to m do
      bump;
  if_$two_depths := total;
end;

function if_$uplevel(n, m: integer): integer; options(val_param);
var
  i, j: integer;

  procedure inner;
  begin
    for i := 1 to m do
      bump;
  end;

begin
  total := 0;
  for j := 1 to n do begin
    bump;
    inner;
  end;
  if_$uplevel := total;
end;

function if_$shift(from: integer): integer; options(val_param);
var
  i, r: integer;
begin
  for i := 1 to 7 do
    small[i] := i;
  for i := from to 6 do
    small[i] := small[i + 1];
  r := 0;
  for i := 2 to 5 do
    r := r * 10 + small[i];
  if_$shift := r;
end;

function if_$shift_neg(j: integer): integer; options(val_param);
var
  i: integer;
begin
  for i := -4 to 4 do
    low[i] := i + 7;
  low[j] := low[j + 1];
  if_$shift_neg := low[j];
end;

function if_$factors(w: integer): integer32; options(val_param);
var
  a, b, c: integer;
begin
  a := (w + 1) * 38 - 38;
  b := w * 280 + (w - 1) * 276 + 276;
  c := (w * 7680) div 7680;
  if_$factors := a + b + c * 8 + (w & 7) * 0 + c;
end;

function if_$elems(k: integer): integer; options(val_param);
var
  i: integer;
begin
  for i := 0 to 7 do begin
    a70[i].v := i;
    a76[i].v := i * 10;
    a276[i].v := i * 100;
  end;
  if_$elems := a70[k].v + a76[k & 7].v + a276[k].v;
end;

function if_$link(page: integer): integer; options(val_param);
var
  k, r: integer;
  p: bp;
begin
  for k := 1 to 4 do begin
    pool[page][k].next := addr(pool[page][k + 1]);
    pool[page][k].v := k;
  end;
  pool[page][5].next := nil;
  pool[page][5].v := 0;
  p := addr(pool[page][1]);
  r := 0;
  while p^.next <> nil do begin
    r := r * 10 + p^.v;
    p := p^.next;
  end;
  if_$link := r;
end;

function if_$down(page: integer): integer; options(val_param);
var
  k: small4;
  r: integer;
begin
  r := 0;
  for k := 3 downto 1 do begin
    pool[page][k].v := k;
    bump;
    r := r * 10 + pool[page][k].v;
  end;
  if_$down := r;
end;
