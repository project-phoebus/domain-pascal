{ Execution test (bead domain-pascal-rn9vu): `for i := 0 to n' over an
  unsigned word index (0..65535) with a program's forms: no guard before the
  loop (/com/db mmu_7_ptov 0x14744, 0x14784; /lib/gprlib data.pas 0x1975C),
  so a bound of 32768 and more runs its passes; an `integer' index and one of
  0..7 are tested by the sign (gpr_circle_filled 0x53CF6).

  dpc: --program-forms
  call: FOR_ZERO_$U w:0
  call: FOR_ZERO_$U w:32767
  call: FOR_ZERO_$U w:32768
  call: FOR_ZERO_$U w:-1
  call: FOR_ZERO_$S w:-1
  call: FOR_ZERO_$S w:3
  expect:
    1
    1
    32768
    32768
    32769
    32769
    65536
    65536
    0
    4
}
module for_zero_unsigned;
%include 'exec.ins.pas';

type
  pinteger = 0..65535;

var
  top: pinteger;

procedure for_zero_$u(n: pinteger); options(val_param);
var
  i: pinteger;
  k: integer32;
begin
  k := 0;
  for i := 0 to n do
    k := k + 1;
  exec_$logv_l(k);
  top := n;
  k := 0;
  for i := 0 to top do
    k := k + 1;
  exec_$logv_l(k);
end;

procedure for_zero_$s(n: integer); options(val_param);
var
  i: integer;
  k: integer32;
begin
  k := 0;
  for i := 0 to n do
    k := k + 1;
  exec_$logv_l(k);
end;
