{ Execution test: an `integer` member of a large set variable beyond the
  set's bits (bead domain-pascal-2nmto): not in the set, and adding or
  removing it leaves the set and what surrounds it alone.  Rev 8.89 checks;
  cc.m68k 0x0D88A8, 0x0DE556.

  call: LSC_$COUNT w:10 w:200 w:255 -> l
  call: LSC_$COUNT w:256 w:-1 w:-32768 -> l
  call: LSC_$COUNT w:32767 w:300 w:7 -> l
  call: LSC_$AROUND w:256 -> l
  call: LSC_$AROUND w:-1 -> l
  call: LSC_$AROUND w:999 -> l
  dpc: --compiler-revision=8.89
  expect:
    => 7
    => 0
    => 1
    => 305419896
    => 305419896
    => 305419896
}
module large_set_checked;
type
  num_t = 0..255;
  s_t = set of num_t;
  r_t = record
    before: integer32;
    s: s_t;
    after: integer32;
  end;
var
  r: r_t;

function lsc_$count(a, b, c: integer): integer32; options(val_param);
var
  n: integer32;
begin
  r.s := [];
  r.s := r.s + [a];
  r.s := r.s + [b];
  r.s := r.s + [c];
  n := 0;
  if a in r.s then
    n := n + 4;
  if b in r.s then
    n := n + 2;
  if c in r.s then
    n := n + 1;
  if (a + 1) in r.s then
    n := n + 100;
  lsc_$count := n;
end;

function lsc_$around(a: integer): integer32; options(val_param);
var
  i: integer;
  n: integer32;
begin
  r.before := 16#12345678;
  r.after := 16#12345678;
  r.s := [3, 250];
  r.s := r.s + [a];
  r.s := r.s - [a];
  n := 0;
  for i := 0 to 255 do
    if i in r.s then
      n := n + i;
  if n <> 253 then
    lsc_$around := n
  else if r.before <> r.after then
    lsc_$around := -1
  else begin
    r.s := [a];
    if r.s = [] then
      lsc_$around := r.before
    else
      lsc_$around := -2;
  end;
end;
