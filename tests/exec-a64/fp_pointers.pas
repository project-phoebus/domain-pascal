{ aarch64 execution test (owner, 2026-11-27: Apple's arm64 ABI,
  docs/aarch64.md "Reals at calls"): a call through a routine pointer
  passes its real value arguments in v registers and reads a real result
  from s0/d0, as a direct call does.  Pascal calls C functions through
  pointers C hands it and Pascal functions through pointers of its own;
  C calls Pascal functions through pointers; a double and a single
  around an integer, and a single result.

  call: FQ_$RUN
  expect:
    3.500
    3.500
    -1.000
    21.000
    4.500
    c: -0.750
    c: 15.000
    c: 7.750
    c: 2.500
}
module fq;

type
  dmix_t = ^function (a: double; n: integer32; b: real): double; options(val_param);
  shalf_t = ^function (x: real): real; options(val_param);

function exec_$ptr_dmix: dmix_t; extern;
function exec_$ptr_shalf: shalf_t; extern;
procedure exec_$call_fps(d: dmix_t; s: shalf_t); options(val_param); extern;

function pmix(a: double; n: integer32; b: real): double; options(val_param);
begin
  pmix := a - n - b;
end;

function phalf(x: real): real; options(val_param);
begin
  phalf := x * 3.0;
end;

procedure fq_$run;
var
  d: dmix_t;
  s: shalf_t;
  r: real;
begin
  d := exec_$ptr_dmix;
  writeln(d^(1.5, 2, 0.5):1:3);
  s := exec_$ptr_shalf;
  writeln(s^(7.0):1:3);
  d := addr(pmix);
  writeln(d^(1.5, 2, 0.5):1:3);
  s := addr(phalf);
  r := s^(7.0);
  writeln(r:1:3);
  writeln(s^(1.0) + d^(1.5, 0, 0.0):1:3);
  exec_$call_fps(addr(pmix), addr(phalf));
  d := exec_$ptr_dmix;
  s := exec_$ptr_shalf;
  exec_$call_fps(d, s);
end;
