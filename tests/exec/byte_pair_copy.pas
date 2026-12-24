{ An array of two bytes copied whole: one word where both sides are even
  (win_$ecc_correct, SAU5 0xE19898; bead domain-pascal-cpae9), and right
  whatever way it is copied: from a device record, through a pointer, an
  element, and at an odd address (`aligned(0)`).

  call: BYTE_PAIR_COPY
  expect:
    1
    2
    3
    4
    5
    6
    7
    8
    10
    11
    12
    13
}
module byte_pair_copy;
type
  b2 = packed array[1..2] of 0..255;
  o2 = [aligned(0)] packed array[1..2] of 0..255;
  dev = [device] record w: integer; p, q: b2 end;
  odd = record c: 0..255; p, q: o2; d: 0..255 end;
  dp = ^dev;
  tab = array[0..3] of b2;
procedure exec_$logv_l(in v: integer32); options(val_param); extern;
procedure show(in a, b: b2);
var i: integer;
begin
  for i := 1 to 2 do exec_$logv_l(a[i]);
  for i := 1 to 2 do exec_$logv_l(b[i]);
end;
procedure from_dev(in d: dp); options(val_param);
var a, b: b2;
begin
  a := d^.p; b := d^.q; show(a, b);
end;
procedure from_tab(in t: tab; in i: integer);
var a, b: b2;
begin
  a := t[i]; b := t[i + 1]; show(a, b);
end;
procedure from_odd(in o: odd);
var a, b: b2; k: odd;
begin
  k.p := o.p; k.q := o.q;
  a[1] := k.p[1]; a[2] := k.p[2]; b[1] := k.q[1]; b[2] := k.q[2];
  show(a, b);
end;
procedure byte_pair_copy;
var d: dev; t: tab; o: odd;
begin
  d.p[1] := 1; d.p[2] := 2; d.q[1] := 3; d.q[2] := 4;
  from_dev(addr(d));
  t[1][1] := 5; t[1][2] := 6; t[2][1] := 7; t[2][2] := 8;
  from_tab(t, 1);
  o.p[1] := 10; o.p[2] := 11; o.q[1] := 12; o.q[2] := 13;
  from_odd(o);
end;
