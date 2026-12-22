{ Execution test (bead domain-pascal-v3gw9): a varying string by value is
  copied by its length, not its declared size (/etc/color7_ee_write 0x826A);
  a full one takes whole longwords, and the local beside the copy keeps its
  value.  The copy is the callee's own.

  call: VVP_$RUN w:6
  expect:
    6
    102
    3
    128
    122
    21
    6
}
module vvp;
%include 'exec.ins.pas';

type
  opt_t = varying [128] of char;

function look(b: opt_t; n: integer): integer;
var
  k, m: integer;
begin
  k := 21;
  m := b.length;
  exec_$logv_l(m);
  exec_$logv_l(ord(b.body[n]));
  b.length := 1;
  b.body[1] := 'x';
  look := k;
end;

procedure vvp_$run(n: integer); options(val_param);
var
  s: opt_t;
  i, k: integer;
begin
  k := look('-force', 2);
  if k <> 21 then exec_$logv_l(97);
  s.length := 128;
  for i := 1 to 128 do s.body[i] := 'z';
  exec_$logv_l(3);
  k := look(s, 128);
  exec_$logv_l(k);
  if (s.length <> 128) or (s.body[1] <> 'z') then exec_$logv_l(98);
  exec_$logv_l(n);
end;
