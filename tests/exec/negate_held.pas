{ `x := -x` on a local held in a register: negated in place (/lib/gprlib
  intersect 0x37A10 `neg.w D3`; bead domain-pascal-j17a).
  call: NH_$RUN
  expect:
    5
    5
    70000
    70000
    -9
}
module nh;
%include 'exec.ins.pas';

procedure show(v: integer32); options(val_param, internal);
begin
  exec_$log_l(v);
end;

procedure mag(n, m: integer); options(val_param);
var x: integer;
begin
  x := n - m;
  if x < 0 then x := -x;
  show(x);
end;

procedure magl(n, m: integer32); options(val_param);
var x: integer32;
begin
  x := n - m;
  if x < 0 then x := -x;
  show(x);
end;

{ the old value used beside the new one }
procedure both(n: integer); options(val_param);
var x, y: integer;
begin
  x := n + 1;
  y := x;
  x := -x;
  show(x * 2 + y);
end;

procedure nh_$run;
begin
  mag(3, 8);
  mag(8, 3);
  magl(1, 70001);
  magl(70001, 1);
  both(8);
end;
