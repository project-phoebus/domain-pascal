{ Execution test (bead domain-pascal-4938g; ../source
  evidence/etc/find_orphans, `no_list' and `list_gone', tested at 0x8788
  and 0x87BE in the unit's data): a program's own variables with an
  initial value, set on one path only and then read: the initial value,
  which no register has at the program's start.  `twice' is set before
  every read.

  call: PROGRAM_INITIAL
  expect:
    7
    -1
    12
    8
}
program program_initial;
%include 'exec.ins.pas';
var
  w: integer := 7;
  gone: boolean := true;
  twice: integer := 3;
  k: integer;

begin
  k := exec_$id_w(5);
  exec_$clobber;
  if k = 6 then w := 9;
  exec_$logv_w(w);
  if k = 6 then gone := false;
  if gone then exec_$logv_w(-1);
  twice := k + 1;
  exec_$logv_w(twice * 2);
  w := w + 1;
  exec_$logv_w(w);
end.
