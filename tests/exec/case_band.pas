{ Execution test (bead domain-pascal-338r, domain-c's gap 2): a `case'
  of 12 labels over 35, dispatched by a jump table (codegen-patterns 7.3:
  up to 4 * (n - 1); the DOMAIN C compiler's errorlst, reported: cc.m68k
  0x0498B0); labels outside the range and missing ones go to
  `otherwise'.

  call: CASE_BAND_$RUN w:48 w:57 w:58 w:76
  call: CASE_BAND_$RUN w:82 w:83 w:47 w:-1
  expect:
    1
    1
    4
    2
    3
    4
    4
    4
}
module case_band;
%include 'exec.ins.pas';

function sel(k: integer): integer; options(val_param);
begin
  case k of
    48, 49, 50, 51, 52, 53, 54, 55, 56, 57: sel := 1;
    76: sel := 2;
    82: sel := 3;
    otherwise sel := 4;
  end;
end;

procedure case_band_$run(i: integer; j: integer; k: integer; l: integer);
  options(val_param);
begin
  exec_$log_w(sel(i));
  exec_$log_w(sel(j));
  exec_$log_w(sel(k));
  exec_$log_w(sel(l));
end;
