{ Execution test (tools/exectest_be.py --native-user; docs/aarch64.md,
  "User code"; beads domain-pascal-kev5j, domain-pascal-cu4eb,
  domain-pascal-kffpq): the forms of Domain/OS user code on SAU 31.

  call: USER_FORMS l:3
  expect:
    305419896
    305419896
    7
    45
    36
    45
    6
    2
    14
    8
}
module user_forms;
type
  odd_t = packed record
    c: char;
    l: [aligned(0)] integer32;
  end;
  odd_p = ^odd_t;
  long_p = ^integer32;
  pair_t = record a, b: integer32 end;
  dfunc_t = ^function(x: double; n: integer32): double; options(val_param);
var
  odd: odd_t;
procedure exec_$logv_l(in v: integer32); options(val_param); extern;

{ an object at an odd address, through a pointer }
procedure whole(p: long_p); options(val_param);
var v: integer32;
begin
  v := p^;
  exec_$logv_l(v);
  p^ := 7;
end;

{ the result's address is the first argument: nine more, two on the stack }
function pairs(a, b, c, d, e, f, g, h, i: integer32): pair_t; options(val_param);
var r: pair_t;
begin
  r.a := a + b + c + d + e + f + g + h + i;
  r.b := a + b + c + d + e + f + g + h;
  pairs := r;
end;

function twice(x: double; n: integer32): double; options(val_param);
begin
  twice := x * n;
end;

function comes_back(n: integer32): integer32; options(val_param, abnormal);
begin
  comes_back := n;
end;

procedure user_forms(n: integer32); options(val_param);
var
  r: pair_t;
  d: double;
  f: dfunc_t;
  t: integer32;
  [section(other_procedure$, other_data$)]
  procedure inner(k: integer32); options(val_param);
  begin
    t := t + n * k;
  end;
begin
  odd.l := 16#12345678;
  exec_$logv_l(odd.l);
  whole(addr(odd.l));
  exec_$logv_l(odd.l);
  r := pairs(1, 2, 3, 4, 5, 6, 7, 8, 9);
  exec_$logv_l(r.a);
  exec_$logv_l(r.b);
  d := 15.0;
  f := addr(twice);
  d := f^(d, n);
  exec_$logv_l(trunc(d));
  d := twice(d, 2) / 15.0;
  exec_$logv_l(trunc(d));
  t := 2;
  exec_$logv_l(t);
  inner(4);
  exec_$logv_l(t);
  exec_$logv_l((n + 1) * comes_back(6) div n);
end;
