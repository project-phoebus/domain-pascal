{ Execution test (tools/exectest_be.py --native-user; docs/aarch64.md,
  "Descriptors and cells"; bead domain-pascal-hnw7f): more than 8 arguments
  to a routine of another unit, through its cell, and through a routine
  pointer: from the ninth on they are on the stack, which the page's two
  entries leave alone.  With a result by a hidden address the tenth is the
  eleventh.

  link: ten_args_callee.mod.pas

  call: TEN_ARGS
  expect:
    1
    -2
    3
    -4
    5
    6
    7
    8
    -9
    97
    11
    900
    1
    -2
    3
    -4
    5
    6
    7
    8
    -9
    98
    12
    901
    36
    -9
}
module ten_args;
type
  pair_t = record a, b: integer32 end;
  ten_t = ^procedure(a: integer32; b: integer; c: integer32; d: integer; e, f, g, h: integer32;
    i: integer; j: char; k: integer32; in out l: integer32); options(val_param);
procedure exec_$logv_l(in v: integer32); options(val_param); extern;
procedure ten(a: integer32; b: integer; c: integer32; d: integer; e, f, g, h: integer32;
  i: integer; j: char; k: integer32; in out l: integer32); options(val_param); extern;
function ten_pair(a, b, c, d, e, f, g, h: integer32; i: integer; j: integer32): pair_t;
  options(val_param); extern;

procedure ten_args;
var p: ten_t; l: integer32; r: pair_t;
begin
  l := 899;
  ten(1, -2, 3, -4, 5, 6, 7, 8, -9, 'a', 11, l);
  exec_$logv_l(l);
  p := addr(ten);
  ten_t(p)^(1, -2, 3, -4, 5, 6, 7, 8, -9, 'b', 12, l);
  exec_$logv_l(l);
  r := ten_pair(1, 2, 3, 4, 5, 6, 7, 8, -9, 0);
  exec_$logv_l(r.a);
  exec_$logv_l(r.b);
end;
