{ Execution test: compares made at a word's width.  The sign of an
  integer's lshft (/lib/gprlib 0x3833E `lsl.w; smi', bead
  domain-pascal-af7rm), and a masked integer against an integer variable
  (/lib/gprlib 0x55600, 0x37F84 `andi.w; cmp.w', bead
  domain-pascal-n0oda).  A shift used as a longword is widened first, and
  one compared with another constant too.
  call: WCO_$TRY w:0x4001 w:1 w:0
  call: WCO_$TRY w:0x8001 w:1 w:0x8000
  call: WCO_$TRY w:0x8001 w:0 w:0
  call: WCO_$TRY w:0x4001 w:17 w:0x8000
  expect:
    1
    0
    1
    0
    1
    262160
    0
    1
    0
    0
    1
    -524272
    1
    0
    0
    1
    0
    -524272
    1
    0
    1
    1
    0
    262160
}
module wco;
%include 'exec.ins.pas';

procedure wco_$try(in pw: integer; in pn: integer; in pfirst: integer); options(val_param);
var
  w, n, first: integer;
  l: integer32;
  on: boolean;
begin
  w := pw; n := pn; first := pfirst;
  { the sign of the shifted word }
  on := lshft(w, n mod 16) < 0;
  if on then exec_$logv_l(1) else exec_$logv_l(0);
  if lshft(w, n mod 16) >= 0 then exec_$logv_l(1) else exec_$logv_l(0);
  if 0 > lshft(w, 1) then exec_$logv_l(1) else exec_$logv_l(0);
  { the masked word }
  if (w & 16#8000) <> first then exec_$logv_l(1) else exec_$logv_l(0);
  if first = (w & 16#8000) then exec_$logv_l(1) else exec_$logv_l(0);
  { a longword }
  l := lshft(w, 4);
  exec_$logv_l(l);
end;
