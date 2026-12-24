{ Execution test: the frame place of a function's result is not taken
  again before the result has been read (codegen-patterns 1.5, "Which
  place"; bead domain-pascal-ljhs8).  `swap` and `half` write their result
  before they read their argument, so a result in the argument's place
  shows; a `with` over a result is read in a loop that makes other calls,
  and after a backward goto.

  call: RESULT_PLACES w:3
  warns: best effort (not byte-identical)
  expect:
    4
    3
    3
    4
    9
    3
    104
    104
    104
    7
    7
}
module result_places;
type
  pair = record a, b, c: integer32 end;
procedure exec_$logv_l(in v: integer32); options(val_param); extern;
function mk(in a, b: integer32): pair;
var r: pair;
begin r.a := a; r.b := b; r.c := 0; mk := r end;
function swap(in p: pair): pair;
var z: pair;
begin
  z.a := 0; z.b := 0; z.c := 0;
  swap := z;
  z.a := p.b; z.b := p.a;
  swap := z;
end;
function dbl(in i: integer): double;
begin dbl := i * 2.0 end;
function half(in d: double): double;
begin
  half := 0.0;
  half := d / 2.0;
end;
procedure show(in p: pair); begin exec_$logv_l(p.a); exec_$logv_l(p.b) end;
procedure result_places(n: integer); options(val_param);
label again;
var i: integer; r: pair;
begin
  show(swap(mk(n, n + 1)));
  r := swap(swap(mk(n + 0, n + 1)));
  show(r);
  exec_$logv_l(trunc(half(dbl(n * n)) + 0.5));
  exec_$logv_l(trunc(half(half(dbl(n * 2))) + 0.5));
  with mk(n + 1, 100) do
    for i := 1 to 3 do begin
      exec_$logv_l(a + b);
      r := mk(i + 7, i + 8);
    end;
  i := 0;
  with mk(n, n + 1) do begin
again:
    exec_$logv_l(a + b);
    r := mk(i + 9, i + 9);
    i := i + 1;
    if i < 2 then goto again;
  end;
end;
