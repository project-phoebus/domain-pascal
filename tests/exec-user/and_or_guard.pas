{ Execution test, native only (bead domain-pascal-t9xgz): the left operand
  of a plain `and'/`or' guards the right one (ref "And", p. 4-18, "Or",
  p. 4-134).  An index far outside its table, a division by zero and a
  volatile field behind nil are left out when the left operand settles
  the condition; the m68k's code joins both, as Apollo's compiler does.

  call: AND_OR_GUARD_$RUN
  expect:
    0
    7
    15
    4
}
module and_or_guard;
%include 'exec.ins.pas';

type
  rec = record a: integer; v: [volatile] integer; end;
  ptr = ^rec;

var
  tab: static array[1..4] of integer := [1, 2, 3, 4];
  r: static rec;

function guard(k: integer32; n, x: integer; p: ptr): integer; options(val_param);
var
  v: integer;
  b: boolean;
begin
  v := 0;
  if (k < 5) and (tab[k] >= 3) then v := v + 1;
  b := (k < 5) and (tab[k] >= 3);
  if b then v := v + 2;
  if (n <> 0) and (x div n > 3) then v := v + 4;
  if (p <> nil) and (p^.v = 7) then v := v + 8;
  guard := v;
end;

function either(k: integer32; n, x: integer; p: ptr): integer; options(val_param);
var
  v: integer;
begin
  v := 0;
  if (k >= 5) or (tab[k] >= 3) then v := v + 1;
  if (n = 0) or (x div n > 3) then v := v + 2;
  if (p = nil) or (p^.v = 7) then v := v + 4;
  either := v;
end;

procedure and_or_guard_$run;
begin
  r.a := 0;
  r.v := 7;
  exec_$log_w(guard(1000000000, 0, 9, nil));
  exec_$log_w(either(1000000000, 0, 9, nil));
  exec_$log_w(guard(4, 2, 9, addr(r)));
  exec_$log_w(either(1, 9, 9, addr(r)));
end;
