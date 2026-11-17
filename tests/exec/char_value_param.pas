{ Execution test (bead domain-pascal-hi5e; source-7e's /etc/invol): a
  value parameter that is an array of char, passed by address (the
  default convention, ref 5.2) and copied by the callee at entry, byte by
  byte (reported, not the kernel: SR10.2 /etc/invol's get_length 0x9630
  `movea.l (8,A6),A0; lea (-40,A6),A1; moveq #31,D0; move.b (A0)+,(A1)+;
  dbf').  The callee changes its copy; the caller's array is unchanged.
  Best effort.
  call: CVP_$RUN
  warns: best effort (not byte-identical): copying a value parameter that is an array of char
  expect:
    5
    mem 61 62 63 64 65 20 20 20
}
module cvp;
%include 'exec.ins.pas';

type name_t = array[1..8] of char;
var g: name_t;

function trimmed_length(name: name_t): integer;
var i: integer;
begin
  i := 8;
  while (i > 0) and then (name[i] = ' ') do begin
    name[i] := 'x';
    i := i - 1;
  end;
  trimmed_length := i;
end;

procedure cvp_$run;
var n: integer;
begin
  g := 'abcde';
  n := trimmed_length(g);
  exec_$logv_w(n);
  exec_$log_mem(g, 8);
end;
