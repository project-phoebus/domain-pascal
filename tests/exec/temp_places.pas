{ Execution test: expressions passed by address, whose frame places are
  taken again after a call (codegen-patterns 1.5, "Which place"; bead
  domain-pascal-ljhs8): no call sees another's value, also with calls
  inside the arguments, record results passed on, loops and branches.

  call: TEMP_PLACES w:3
  expect:
    4
    33
    1112
    15
    70
    1516
    605
    44
    9
    13
    50
    4
    33
    1112
    16
    90
    1617
    605
    44
    9
    13
    50
}
module temp_places;
type
  pair = record a, b: integer32 end;
procedure exec_$logv_l(in v: integer32); options(val_param); extern;
procedure one(in a: integer32); begin exec_$logv_l(a) end;
procedure two(in a, b: integer32); begin exec_$logv_l(a * 100 + b) end;
procedure w(in a: integer); begin exec_$logv_l(a) end;
function twice(in a: integer32): integer32; begin twice := a * 2 end;
function mk(in a, b: integer32): pair;
var r: pair;
begin r.a := a; r.b := b; mk := r end;
procedure sum(in x, y: pair); begin exec_$logv_l(x.a + x.b * 2 + y.a * 3 + y.b * 4) end;
procedure mix(in a: integer32; in b, c: integer);
begin exec_$logv_l(a); exec_$logv_l(b); exec_$logv_l(c) end;
procedure temp_places(n: integer); options(val_param);
var i: integer; l: integer32;
begin
  l := 10;
  for i := 1 to 2 do begin
    w(n + 1);
    one(l * 3 + n);
    two(11, l + 2 - 0 * i);
    one(l + 4 + i);
    one(twice(l * i + twice(l + n - 0) - 1 - (l - 10)) - 0 + (20 - twice(l + 3)) * 1 + (6 - 0));
    two(l + 4 + i, l + 5 + i);
    if n = 3 then two(twice(n + 0), twice(l + 0) - 15) else w(n - 1);
    mix(l + 34, n * 3, n + 10);
    sum(mk(l - 9, l - 8), mk(n + 0, n * 3));
  end;
end;
