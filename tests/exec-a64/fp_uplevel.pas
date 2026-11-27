{ aarch64 execution test (docs/aarch64.md, "Reals at calls"): the homes
  of parameters that arrive in floating point registers are frame
  objects of dpc-sema's, so a nested routine reaches them as any other
  uplevel object: a double and a single by value, and a c_param record
  of three singles (an HFA, in s0-s2).

  call: FU_$RUN
  expect:
    10.500
    7.250
}
module fu;

type
  ftrip = record a, b, c: real; end;

function outer(x: double; n: integer32; y: real): double; options(val_param);
  function inner: double;
  begin
    inner := x * 2.0 + n + y;
  end;
begin
  outer := inner;
end;

function sumtrip(t: ftrip; k: integer32): double; options(c_param);
  function inner: double;
  begin
    inner := t.a + t.b + t.c + k;
  end;
begin
  sumtrip := inner;
end;

procedure fu_$run;
var
  t: ftrip;
begin
  writeln(outer(4.0, 2, 0.5):1:3);
  t.a := 0.5; t.b := 1.25; t.c := 2.5;
  writeln(sumtrip(t, 3):1:3);
end;
