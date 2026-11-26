{ aarch64 execution test (bead domain-pascal-s6tc; docs/aarch64.md,
  "Reals"): reals by value in floating point registers and real results
  in s0/d0, Apple's convention: a C routine taking two doubles, a single
  and an integer (the integer in x0, the reals in v0-v2) and returning a
  double; a Pascal routine of the same kind called from Pascal (its
  parameters homed from v0-v2 at entry); a single result.

  call: FA_$RUN
  expect:
    6.250
    5.500
    3.75
}
module fa;

function exec_$fmix(a: double; b: real; c: integer32; d: double): double;
  options(val_param); extern;

function third(x: double; n: integer32; y: real): double; options(val_param);
begin
  third := x / 3.0 + n + y;
end;

function half(r: real): real; options(val_param);
begin
  half := r / 2.0;
end;

procedure fa_$run;
begin
  writeln(exec_$fmix(1.5, 2.0, 3, 0.25):1:3);
  writeln(third(4.5, 3, 1.0):1:3);
  writeln(half(7.5):1:2);
end;
