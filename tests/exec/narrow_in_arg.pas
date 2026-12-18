{ Execution test (bead domain-pascal-15kt; source-7e's /lib/dblib): an
  integer32 variable passed by address to an `in integer' (the default
  convention, ref 5.2) is passed as the address of its low-order word,
  whose value is the integer32's narrowed as in an assignment (reported,
  not the kernel: SR10.2 dblib's coff_ldm and coff_dst_info).  A local
  changed in a loop (held in a register: stored before its address is
  taken), a global, an array element, a record field and a `var'
  parameter's target; values 70000 (low word 4464), -1 and 32767.
  Best effort.
  call: NIA_$RUN l:70000
  call: NIA_$RUN l:-2
  call: NIA_$RUN l:32766
  warns: best effort (not byte-identical): passing a larger integer variable by address
  expect:
    4464
    4464
    4464
    4464
    4464
    4465
    4464
    4464
    4464
    4464
    -2
    -2
    -2
    -2
    -2
    -1
    -2
    -2
    -2
    -2
    32766
    32766
    32766
    32766
    32766
    32767
    32766
    32766
    32766
    32766
}
module nia;
%include 'exec.ins.pas';

type r_t = record pad: integer; v: integer32; end;
var g: integer32; a: array[1..3] of integer32; r: r_t;

procedure via_var(var x: integer32);
begin
  exec_$log_w(x);
end;

{ The routine's own `in' parameter by address, and transfers (/lib/gprlib
  gaps 135 and 126; beads domain-pascal-vy9n, domain-pascal-flc4). }
procedure via_in(in x: integer32);
begin
  exec_$log_w(x);
  exec_$log_w(integer(x));
end;

procedure nia_$run(y: integer32); options(val_param);
var l: integer32; i: integer;
begin
  g := y;
  exec_$log_w(g);
  a[2] := y;
  exec_$log_w(a[2]);
  r.v := y;
  exec_$log_w(r.v);
  via_var(g);
  l := y;
  exec_$log_w(l);
  for i := 1 to 3 do l := l + 1;
  l := l - 2;
  exec_$log_w(l);
  via_in(y);
  l := y;
  if l = 5 then l := g;
  exec_$log_w(integer(l));
  exec_$log_w(integer(a[2]));
end;
