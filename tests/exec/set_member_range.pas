{ Execution test (codegen-patterns 5.1; bead domain-pascal-h7ex): `in' with
  an element whose type has values outside the set's bits, which are no
  members (ref 3.9.3, p. 3-16), where the register `btst' would take them
  modulo 32 (/lib/gprlib 0x107EE `moveq #31,D4; cmp.w D1,D4; bcs.s').
  - sets of one word and one longword in memory, in a register, constant;
  - elements: integers, a 0..65535 word, a longword, a char, negative ones;
    a subrange within the set, and a masked value, which need no check;
  - as a condition, negated, and as a value.

  call: SET_MEMBER_RANGE_$RUN
  expect:
    2 2 2 2 2 2
    3 3 2
    3 10 1
    10000
    00111
}
module set_member_range;

type
  pinteger = 0..65535;
  small = 0..15;
  words_t = set of 0..15;
  longs_t = set of 0..31;
  list_t = array[1..10] of integer;

var
  l: longs_t;
  w: words_t;
  a: list_t := [0, 5, 16, 31, 32, 37, 64, -1, -32, -32768];

procedure variables(in ls: longs_t; hs: longs_t; hw: words_t); options(val_param);
var
  i, k, n1, n2, n3, n4, n5, n6: integer;
begin
  n1 := 0; n2 := 0; n3 := 0; n4 := 0; n5 := 0; n6 := 0;
  for i := 1 to 10 do begin
    k := a[i];
    if k in ls then n1 := n1 + 1;
    if k in hs then n2 := n2 + 1;
    if k in l then n3 := n3 + 1;
    if k in hw then n4 := n4 + 1;
    if not (k in w) then n5 := n5 + 1;
    if a[i] in w then n6 := n6 + 1;
  end;
  writeln(n1:1, ' ', n2:1, ' ', n3:1, ' ', n4:1, ' ', (10 - n5):1, ' ', n6:1);
end;

procedure others;
var
  i, n1, n2, n3, n4: integer;
  p: pinteger;
  j: integer32;
  c: char;
  s: small;
  b: boolean;
begin
  n1 := 0; n2 := 0; n3 := 0;
  for i := 1 to 10 do begin
    p := a[i];
    j := a[i];
    if p in [0, 5, 31] then n1 := n1 + 1;
    if j in [0, 5, 31] then n2 := n2 + 1;
    if a[i] in [0, 5] then n3 := n3 + 1;
  end;
  writeln(n1:1, ' ', n2:1, ' ', n3:1);
  n1 := 0; n2 := 0; n3 := 0;
  for i := 1 to 10 do begin
    if (a[i] & 31) in [0, 31] then n1 := n1 + 1;
    s := i;
    if s in [1..10] then n2 := n2 + 1;
    c := chr(i * 10);
    if ord(c) in [10, 18] then n3 := n3 + 1;
  end;
  writeln((n1 - 4):1, ' ', n2:1, ' ', n3:1);
  for i := 1 to 5 do begin
    b := a[i * 2 - 1] in l;
    write(ord(b) & 1:1);
  end;
  writeln;
  for i := 1 to 5 do begin
    b := not (a[i] in w) and (i > 2);
    write(ord(b) & 1:1);
  end;
  writeln;
end;

procedure set_member_range_$run;
begin
  l := [0, 5];
  w := [0, 5];
  variables(l, l, w);
  others;
end;
