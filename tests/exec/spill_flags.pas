{ Execution test (bead domain-pascal-9xuw; ../source /lib/gprlib gap 151):
  values live across calls that write every register (options(nosave),
  whose stubs clobber D0-D7 and A0-A4), among them booleans set from a
  comparison's flags, tested bits and a loop counter: each in a frame
  slot, reloaded and stored with the condition codes kept where they are
  live (a difference tested by its sign: `movem.l Dn,(d,A6)' after the
  `sub.l', bead domain-pascal-z3jwz).
  call: SF_$RUN
  warns: best effort (not byte-identical): a call of an options(nosave) routine
  expect:
    3
    -13
    -69
}
module sf;
%include 'exec.ins.pas';

function mix(n, m: integer32; w: integer): integer32; options(val_param);
var
  i, k: integer;
  a, b, c: boolean;
  x, y: integer32;
begin
  a := (w & 16#7fff) = 5;
  x := n;
  y := m;
  for i := 1 to w do begin
    b := (x < y) and (not a);
    k := w - i;
    exec_$nosave;
    if odd(x) then y := y + 3
    else y := y - x;
    c := (y > 0) or b;
    exec_$nosave;
    if a and c then x := x + k;
    if b or odd(k) then x := x - 1;
    exec_$nosave;
    if c <> a then x := x + y;
    m := m - k;
    if m < 0 then x := x + 1;
    exec_$nosave;
    if m < -9 then y := y - 1;
  end;
  if a then mix := x - y else mix := x + y;
end;

procedure sf_$run;
begin
  exec_$log_l(mix(1, 2, 5));
  exec_$log_l(mix(10, 3, 4));
  exec_$log_l(mix(-7, 12, 9));
end;
