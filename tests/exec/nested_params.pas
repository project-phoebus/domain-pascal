{ Execution test (bead domain-pascal-sr0t, domain-c's gap 21): nested
  routines passed as routine parameters (ref 5.4) and to parameters of a
  routine pointer type, called while their parents are active: they read
  and write their parents' variables, in the activation that passed them
  (Knuth's `man or boy', whose A(10) is -67); passed on; passed by a
  sibling and by a routine two levels further in; one with data of the
  unit; a pointer result.

  call: NESTED_PARAMS_$RUN w:4
  expect:
    10
    114
    3
    10
    40
    5
    -67
    1007
    77
    1
}
module nested_params;
%include 'exec.ins.pas';

type
  p_t = ^integer32;
  walk_p = ^procedure(n: integer32); options(val_param);
var
  total: static integer32 := 1000;
  cell: static integer32 := 77;

procedure walk(procedure p(n: integer32); options(val_param); k: integer); options(val_param);
var
  i: integer;
begin
  for i := 1 to k do
    p(i);
end;

{ By address, the default. }
procedure walk_on(procedure p(n: integer32); options(val_param); k: integer);
begin
  walk(p, k);
end;

procedure walk_ptr(p: walk_p; k: integer); options(val_param);
begin
  while k > 0 do begin
    p^(k);
    k := k - 1;
  end;
end;

function pick(function f: p_t): integer32; options(val_param);
begin
  pick := f^;
end;

function a(k: integer32;
           function x1: integer32; function x2: integer32;
           function x3: integer32; function x4: integer32;
           function x5: integer32): integer32; options(val_param);
var
  res: integer32;

  function b: integer32;
  begin
    k := k - 1;
    res := a(k, b, x1, x2, x3, x4);
    b := res;
  end;

begin
  if k <= 0 then
    res := x4 + x5
  else
    discard(b);
  a := res;
end;

function one: integer32;
begin
  one := 1;
end;

function minus_one: integer32;
begin
  minus_one := -1;
end;

function zero: integer32;
begin
  zero := 0;
end;

procedure nested_params_$run(count: integer); options(val_param);
var
  sum, prod, n: integer32;

  procedure add(n: integer32); options(val_param);
  begin
    sum := sum + n;
  end;

  procedure mul(n: integer32); options(val_param);
  var
    seen: integer32;

    procedure inner(n: integer32); options(val_param);

      procedure deepest;
      begin
        { From three levels in: `add' is run's, `inner' two out. }
        walk(add, 1);
        if n > 1 then
          walk(inner, 1);
      end;

    begin
      seen := seen + 1;
      deepest;
    end;

  begin
    prod := prod * 10 + n;
    seen := 0;
    walk(inner, 2);
    prod := prod + seen;
  end;

  procedure keep(n: integer32); options(val_param);
  begin
    total := total + n;
  end;

  procedure by_sibling;
  begin
    walk_on(add, 3);
    walk_ptr(keep, 2);
  end;

  function where: p_t;
  begin
    where := addr(cell);
    n := n + 1;
  end;

begin
  sum := 0;
  walk(add, count);
  exec_$log_l(sum);
  sum := 100;
  for n := 1 to 2 do
    walk_ptr(add, count - 1);
  walk(add, 1);
  walk(add, 1);
  exec_$log_l(sum);
  sum := 0;
  prod := 1;
  walk(mul, 1);
  exec_$log_l(sum);
  sum := 4;
  by_sibling;
  exec_$log_l(sum);
  sum := 0;
  walk(mul, 0);
  walk_on(add, 4);
  walk_on(add, 4);
  walk(add, 5);
  walk(add, 2);
  walk(add, 1);
  walk(add, 1);
  exec_$log_l(sum);
  exec_$log_l(count + 1);
  exec_$log_l(a(10, one, minus_one, minus_one, one, zero));
  walk(keep, 2);
  walk(keep, 1);
  exec_$log_l(total);
  n := 0;
  exec_$log_l(pick(where));
  exec_$log_l(n);
end;
