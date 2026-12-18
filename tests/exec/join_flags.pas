{ Execution test (beads domain-pascal-gwwc, domain-pascal-0wi3; ../source
  /lib/gprlib gaps 77 and 91): arms that share a conditional branch, and
  tests whose flags every way into a join left already; a register, a
  field in memory, and a loop's own test.
  call: JF_$RUN
  expect:
    18
    14
    165
    17
    1535
}
module jf;
%include 'exec.ins.pas';
type
  rec_t = record p: integer; q: integer32; end;
  rec_ptr_t = ^rec_t;
var
  rec: rec_t;
  vals: array[0..4] of integer := [-3, -1, 0, 1, 2];

procedure link(f: rec_ptr_t; a, b: integer; in out r, s: integer);
options(val_param);
begin
  if a > 0 then
    f^.p := b
  else
    f^.p := a;
  if f^.p <> 0 then r := r + 1;
  if f^.p < 0 then s := s + 1;
end;

function kind(a: integer32): integer; options(val_param);
begin
  if a = 0 then
    kind := 1
  else
    if a > 0 then kind := 2
    else kind := 3;
end;

procedure near(a, b: integer; in out u: integer); options(val_param);
begin
  if a < b then begin
    if b - a < 3 then u := u + 1;
  end
  else begin
    if a - b < 3 then u := u + 1;
  end;
end;

function count(f: rec_ptr_t; a: integer): integer; options(val_param);
var
  x, n: integer;
begin
  n := 0;
  if a < 0 then x := -a else x := a;
  while x <> 0 do begin
    x := x - 1;
    n := n + 1;
  end;
  f^.q := a;
  while f^.q > 0 do begin
    f^.q := f^.q - 1;
    n := n + 100;
  end;
  count := n;
end;

procedure jf_$run;
var
  i, j, r, s, t, u, n: integer;
begin
  r := 0; s := 0; t := 0; u := 0; n := 0;
  for i := 0 to 4 do
    for j := 0 to 4 do begin
      link(addr(rec), vals[i], vals[j], r, s);
      t := t + kind(vals[i]) * (j + 1);
      near(vals[i], vals[j], u);
      n := n + count(addr(rec), vals[i]);
    end;
  exec_$log_w(r);
  exec_$log_w(s);
  exec_$log_w(t);
  exec_$log_w(u);
  exec_$log_w(n);
end;
