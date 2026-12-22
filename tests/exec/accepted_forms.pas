{ Execution test (bead domain-pascal-jpbco): forms Apollo's compiler took.
  A bit field of a value parameter assigned (/lib/tfp flopseq's retryable,
  `bclr #7' on its slot), read before and after; one bit of a pointer seen
  as an integer (/lib/tfp tfp_$set_parity 0x1488C `move.l A0,D0; btst
  #0,D0'); a case label twice, the first arm executed (/lib/dialoglib
  field).
  call: AF_$TRY l:41 w:1
  call: AF_$TRY l:-7 w:2
  call: AF_$TRY l:3 w:3
  call: AF_$TRY l:4 w:4
  expect:
    83
    41
    1
    0
    10
    -13
    -7
    1
    0
    20
    7
    3
    1
    0
    10
    9
    4
    1
    0
    30
}
module af;
%include 'exec.ins.pas';

type
  rec_t = packed record
    fail: boolean;
    b: 0..127;
    c: 0..255;
    w: integer;
  end;
  bytes_t = array[0..7] of char;
  byte_ptr_t = ^char;
%if _ISP__M68K %then
  addr_t = integer32;
%else
%include 'ptrint.ins.pas';
type
  addr_t = PtrInt;
%endif

function twice(r: rec_t; l: integer32): integer32; internal;
var
  k: integer32;
begin
  k := 0;
  if r.fail then k := l;
  r.fail := false;
  if r.fail then k := 0;
  twice := k + l + r.b;
  r.b := 5;
  if r.b <> 5 then twice := 0;
end;

function bit(p: byte_ptr_t): integer; internal;
begin
  if (addr_t(p) & 1) <> 0 then begin
    p^ := chr(1);
    bit := 1;
  end
  else
    bit := 0;
end;

function arm(k: integer): integer; internal;
begin
  case k of
    1: arm := 10;
    2: arm := 20;
    1, 3: arm := 10 * ord(k = 3);
    3: arm := 99;
  otherwise arm := 30;
  end;
end;

procedure af_$try(l: integer32; k: integer); options(val_param);
var
  r: rec_t;
  a: bytes_t;
begin
  r.fail := true;
  r.b := 1;
  r.c := 0;
  r.w := 0;
  exec_$logv_l(twice(r, l));
  if r.fail then exec_$logv_l(l) else exec_$logv_l(0);
  exec_$logv_w(bit(addr(a[1])) + bit(addr(a[0])) * 2);
  exec_$logv_w(bit(addr(a[2])));
  exec_$logv_w(arm(k));
end;
