{ A pointer function's result passed on, in the call whose own pop the end
  of the routine makes needless: the inner call's arguments leave the stack
  before the result is pushed on the arguments pushed already (Reported by
  domain-c, DOMAIN C 6.9's opt_reachdef: h found g's argument in b's place).

  call: RUN
  expect:
    21
    12
    32
    321
    21
    false
    21
}
module nested_call_pop;
define run;
%include 'exec.ins.pas';

type
  pt = ^rt;
  rt = record x: integer end;

var
  r: array [1..3] of rt;

function h(a, b: pt): boolean; options(val_param);
begin
  exec_$log_l(a^.x * 10 + b^.x);
  h := a^.x > b^.x;
end;

function h3(a, b, c: pt): integer32; options(val_param);
begin
  h3 := (a^.x * 10 + b^.x) * 10 + c^.x;
end;

function g(v: integer): pt; options(val_param);
begin
  g := addr(r[v]);
end;

function k(v: integer32): pt; options(val_param);
begin
  k := addr(r[v]);
end;

function first(v: integer; t: pt): boolean; options(val_param);
begin
  first := h(g(v), t);
end;

function last(v: integer; t: pt): boolean; options(val_param);
begin
  last := h(t, g(v));
end;

function long(v: integer32; t: pt): boolean; options(val_param);
begin
  long := h(k(v), t);
end;

function both(a, b: integer; t: pt): integer32; options(val_param);
begin
  both := h3(g(a), k(b), t);
end;

function branch(v: integer; t: pt): boolean; options(val_param);
begin
  if v <> 0 then
    branch := h(g(v), t)
  else
    branch := false;
end;

procedure stored(var b: boolean; v: integer; t: pt); options(val_param);
begin
  b := h(g(v), t);
end;

procedure run;
var
  i: integer;
  b: boolean;
begin
  for i := 1 to 3 do
    r[i].x := i;
  b := first(2, addr(r[1]));
  b := last(2, addr(r[1]));
  b := long(3, addr(r[2]));
  exec_$log_l(both(3, 2, addr(r[1])));
  b := branch(2, addr(r[1]));
  exec_$log_bool(branch(0, addr(r[1])));
  stored(b, 2, addr(r[1]));
end;
