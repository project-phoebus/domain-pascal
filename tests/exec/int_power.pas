{ Execution test (bead domain-pascal-jpbco): `**' of two integers
  (/lib/ftnlib 0xBC94 `2 ** bits', the run time's m$eis$lll).
  call: IPW_$TRY w:2 w:10 l:3
  call: IPW_$TRY w:-3 w:3 l:2
  call: IPW_$TRY w:-1 w:-3 l:5
  call: IPW_$TRY w:7 w:-1 l:4
  call: IPW_$TRY w:0 w:0 l:1
  call: IPW_$LOG l:1000
  call: IPW_$LOG l:65536
  expect:
    1024
    21
    -27
    -10
    -1
    -20
    0
    116
    0
    1
    65536
    10
    16
}
module ipw;
%include 'exec.ins.pas';

const
  big = 2 ** 16;

procedure ipw_$try(x, y: integer; l: integer32); options(val_param);
begin
  exec_$logv_l(x ** y);
  exec_$logv_l(l + l ** (1 + 1) * x ** 1 * abs(1));
end;

procedure ipw_$log(n: integer32); options(val_param);
var
  bits: integer;
begin
  if n = 1000 then exec_$logv_l(big);
  bits := 0;
  while 2 ** bits < n do bits := bits + 1;
  exec_$logv_l(bits);
end;
