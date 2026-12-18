{ Execution test (gprlib gap 178, bead domain-pascal-up78; codegen-patterns
  1.5): a variable of a larger set for an `in' or a value parameter of a
  smaller one, passed by the address of the bytes that hold the smaller
  set's members: a local, a parameter, a field.

  call: LS_$RUN
  expect:
    37
    37
    1
    32768
}
module larger_set_passed;
%include 'exec.ins.pas';

type
  mask_t = set of 0..15;
  planes_t = set of 0..31;
  rec_t = record
    k: integer;
    s: planes_t;
  end;

function bits(in m: mask_t): integer32;
var
  i: integer;
  n: integer32;
begin
  n := 0;
  for i := 15 downto 0 do begin
    n := n * 2;
    if i in m then n := n + 1;
  end;
  bits := n;
end;

function by_value(m: mask_t): integer32;
begin
  m := m * [0..14];
  by_value := bits(m);
end;

procedure work(in p: planes_t; in r: rec_t);
var
  l: planes_t;
begin
  l := p;
  exec_$log_l(bits(l));
  exec_$log_l(bits(p));
  exec_$log_l(by_value(r.s));
  exec_$log_l(bits(r.s) - 1);
end;

procedure ls_$run;
var
  r: rec_t;
  p: planes_t;
begin
  r.k := 5;
  r.s := [0, 15, 16];
  p := [0, 2, 5, 17, 31];
  work(p, r);
end;
