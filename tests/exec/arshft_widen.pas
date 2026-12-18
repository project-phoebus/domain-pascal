{ Execution test (bead domain-pascal-vik2): `arshft' expands its operand
  to 32 bits before the shift (ref p. 4-29), so a word's sum or
  difference does not overflow: /lib/gprlib gsr_vector 0x4024A `ext.l D3;
  subq.l #1,D3; asr.l #1,D3' for `arshft(major - 1, 1)', where the word's
  `subq.w' gives 16383 for -32768.
  - stored in a word and in a longword; a run-time count;
  - the reference's examples, -100 and 100 shifted by 1 to 3;
  - compared, and of a longword.

  call: ARSHFT_WIDEN_$RUN w:-32768 w:32767
  expect:
    -16385
    -16385
    16384
    -8193
    -16384
    -50
    -25
    -13
    12
    true
    -12346
}
module arshft_widen;
%include 'exec.ins.pas';

var
  r, n: integer;
  l: integer32;

procedure refs(x, y: integer); options(val_param);
begin
  exec_$logv_w(arshft(x, 1));
  exec_$logv_w(arshft(x, 2));
  exec_$logv_w(arshft(x, 3));
  exec_$logv_w(arshft(y, 3));
end;

procedure arshft_widen_$run(lo, hi: integer); options(val_param);
begin
  r := arshft(lo - 1, 1);
  exec_$logv_w(r);
  l := arshft(lo - 1, 1);
  exec_$logv_l(l);
  l := arshft(hi + 1, 1);
  exec_$logv_l(l);
  n := 2;
  l := arshft(lo - 1, n);
  exec_$logv_l(l);
  r := arshft(lo, 1);
  exec_$logv_w(r);
  refs(-100, 100);
  exec_$log_bool(arshft(lo - 1, 4) < 0);
  l := -98765;
  l := arshft(l, 3);
  exec_$logv_l(l);
end;
