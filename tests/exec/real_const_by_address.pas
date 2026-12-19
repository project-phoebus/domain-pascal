{ Execution test (bead domain-pascal-6mh9): real constants passed by
  address, single and double, from their cells in the code (/lib/gprlib
  tri_decomp 0x70242 `pea (d,PC)' of eight zero bytes for 0.0); equal
  values share a cell, an integer constant given to a real parameter is
  converted; a parameter passed on keeps the value.

  call: RC_$RUN w:0
  expect:
    0
    -25
    15
    70
    15
    -70
}
module rc;
%include 'exec.ins.pas';

procedure show_d(in d: double);
begin
  exec_$log_w(trunc(d * 10.0));
end;

procedure show_s(in s: single);
begin
  exec_$log_w(trunc(s * 10.0));
end;

procedure pass(in d: double);
begin
  show_d(d);
end;

procedure rc_$run(n: integer); options(val_param);
begin
  show_d(0.0);
  show_d(-2.5);
  show_s(1.5);
  show_d(7);
  pass(1.5);
  show_s(-7);
end;
