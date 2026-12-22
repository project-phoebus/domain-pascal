{ Execution test (bead domain-pascal-dx7ny): two locals of 30000 and 4000
  bytes, more than `link.w' reaches together: the larger, declared second,
  stands below the frame and is reached through a pointer (/etc/netmain_srvr
  process_net_msg 0xE2E8 `link.w A6,#-4292; lea (-30028,SP),SP').  Both keep
  their values, and the saved registers survive.

  call: TWO_$RUN w:5
  call: TWO_$RUN w:6
  expect:
    1005
    2005
    15005
    49
    1006
    2006
    15006
    50
}
module two;
%include 'exec.ins.pas';

type
  list_t = array[1..1000] of integer32;
  big_t = record a: array[1..15000] of integer; end;

procedure fill(out l: list_t; out b: big_t; in k: integer);
var
  i: integer;
begin
  for i := 1 to 1000 do l[i] := i + k;
  for i := 1 to 15000 do b.a[i] := i + k;
end;

function run(k: integer): integer; options(val_param);
var
  l: list_t;
  b: big_t;
  i, s: integer;
begin
  s := 0;
  fill(l, b, k);
  exec_$logv_l(l[1000]);
  exec_$logv_l(b.a[2000]);
  exec_$logv_l(b.a[15000]);
  for i := 1 to 4 do
    if (l[i] = i + k) and (b.a[i] = i + k) then s := s + 11;
  run := s + k;
end;

procedure two_$run(k: integer); options(val_param);
var
  a, b, c: integer;
begin
  a := k * 3;
  b := k + 7;
  c := run(k);
  if (a <> k * 3) or (b <> k + 7) then exec_$logv_l(99);
  exec_$logv_l(c);
end;
