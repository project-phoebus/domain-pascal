{ Execution test (bead domain-pascal-ba22): a function returning double,
  its result through a hidden address on the m68k as a record's of more
  than 4 bytes (Reported by ../source: SR10.2 /lib/swtlib swtu_$ctod
  0xC3A4, the address at (8,A6), the parameters from (12,A6)); called
  with the result assigned to a double, passed to an `in double'
  parameter, and from a nested routine; set from a variable, an
  expression and an integer; recursion; used in an expression, before and
  inside a statement, twice in one, and in a condition (bead
  domain-pascal-jpbco: /lib/syslib lib_$cvfp_io 0x8640, `cvfp_$e61(..) *
  r').  Best effort, no kernel site.

  call: DR_$RUN w:7
  expect:
    21
    35
    14
    5040
    9
    84
    46
    -15
    1
    3
}
module dr;
%include 'exec.ins.pas';

function triple(in i: integer): double;
var
  r: double;
begin
  r := i;
  r := r * 3.0;
  triple := r;
end;

function half_plus(in d: double; in k: integer): double;
begin
  half_plus := d / 2.0 + k;
end;

function fact(in n: integer): double;
var
  r: double;
begin
  if n <= 1 then
    fact := 1
  else begin
    r := fact(n - 1);
    fact := r * n;
  end;
end;

procedure show(in d: double);
begin
  exec_$log_w(trunc(d));
end;

procedure dr_$run(n: integer); options(val_param);
var
  x, y: double;
  function inner(in m: integer): double;
  begin
    inner := m + n;
  end;
begin
  x := triple(n);
  show(x);
  y := half_plus(x, 25);
  show(y);
  show(inner(n));
  show(fact(n));
  y := inner(2);
  show(y);
  y := 4.0;
  y := triple(n) * y;
  show(y);
  x := triple(n) + half_plus(triple(2), n) + triple(n - 2);
  show(x + 0.5);
  exec_$log_w(trunc(triple(n) * half_plus(x, 0) / 4.0 - 136.0));
  if triple(n) > half_plus(x, n) - 11.0 then exec_$log_w(1) else exec_$log_w(2);
  exec_$log_w(trunc(half_plus(5.0, 1)));
end;
