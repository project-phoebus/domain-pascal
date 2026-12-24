{ Execution test: `exp` of a double and of a single, values held over the
  call (gdm_$$debug_p_rep_mat_2 of ../source's /lib/gprlib has the first
  form).  In Domain/OS user code on aarch64 a call of `native_$exp` (bead
  domain-pascal-3wmki).

  call: ALL
  expect:
    7389
    2718
    8007
    320
    40
}
module real_exp;
%include 'exec.ins.pas';
define all;

procedure p(shift: integer; x: double); internal;
const
  ln_2 = 0.69314718;
var
  d: double;
  s, scale: single;
begin
  d := exp(x);
  exec_$log_l(trunc(d * 1000.0));
  s := 1.0;
  s := exp(s);
  exec_$log_l(trunc(s * 1000.0));
  exec_$log_l(trunc((x + exp(x + x - 1.0) * 0.3) * 1000.0) - 18);
  scale := exp(shift * ln_2);
  exec_$log_l(round(scale * 10.0));
  exec_$log_l(round(scale) + shift + 3);
end;

procedure all;
begin
  p(5, 2.0);
end;
