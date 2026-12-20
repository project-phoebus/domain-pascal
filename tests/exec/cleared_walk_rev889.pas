{ Execution test: large sets cleared by a walk and complements without a
  mask under Rev 8.89 (bead domain-pascal-seg75): the bytes beside the set
  are kept, the pointer used is still good after, and a complement has
  every member of its type and no more.

  call: CWR_$LOCAL -> l
  call: CWR_$POINTER -> l
  call: CWR_$COMPLEMENT -> l
  call: CWR_$PART -> l
  dpc: --compiler-revision=8.89
  warns: best effort
  expect:
    => 110
    => 707
    => 10
    => 20
}
module cleared_walk_rev889;
type
  s96 = set of 0..95;
  s128 = set of 0..127;
  s32 = set of 0..31;
  r_t = record
    before: integer32;
    s: s96;
    after: integer32;
  end;
  r_p = ^r_t;
var
  r: r_t;

function cwr_$local: integer32; options(val_param);
var a, b: s128; k: integer; n: integer32;
begin
  a := [0..127];
  a := [];
  b := [3, 64, 127];
  b := [0..127] - b;
  n := 0;
  for k := 0 to 127 do begin
    if k in a then n := n + 1000;
    if k in b then n := n + 1;
  end;
  cwr_$local := n - 15;
end;

procedure clear(p: r_p); options(val_param); internal;
begin
  p^.s := [];
  p^.before := p^.before + 1;
  p^.after := p^.after + 1;
end;

function cwr_$pointer: integer32; options(val_param);
var k: integer; n: integer32;
begin
  r.before := 699;
  r.after := 6;
  r.s := [0..95];
  clear(addr(r));
  n := r.before + r.after;
  for k := 0 to 95 do if k in r.s then n := n + 1;
  cwr_$pointer := n;
end;

function count(x: s32): integer32; options(val_param); internal;
var k: integer; n: integer32;
begin
  n := 0;
  for k := 0 to 31 do if k in x then n := n + 1;
  count := n;
end;

function cwr_$complement: integer32; options(val_param);
var x: s32;
begin
  x := [0..21];
  x := [0..31] - x;
  cwr_$complement := count(x);
end;

function cwr_$part: integer32; options(val_param);
var x: s32;
begin
  x := [0..10];
  x := [0..30] - x;
  cwr_$part := count(x);
end;
