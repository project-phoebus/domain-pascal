{ Execution test (bead domain-pascal-mxi6): set expressions of more than
  a longword passed by address ("Set Operations", pp. 4-173..4-175;
  ref 5.2 Table 5-1), as DOMAIN C 6.9's func_call_stat `check(102,
  follow + [61])' (cc.m68k 0x050970): formed in a frame temporary whose
  address is passed.
  - union with a constant, with a run-time member, of two variables;
    difference, intersection; a constructor of run-time members;
  - two set expressions in one call, beside a value whose own call has a
    temporary; a value parameter the callee changes;
  - the operands keep their values; in a loop; a smaller set widened.
  Best effort, no kernel site.

  call: SET_EXPR_ARGS_$RUN w:61
  expect:
    1: 3 61 100
    2: 3 61 99 100
    3: 3 7 100 111
    4: 3
    5: 100
    6: 5 61
    7: 3 100 / 7 111 = 12
    8: 3 8 100
    8: 3 9 100
    9: 2 61
    10: 3 100
    11: 7 111
}
module set_expr_args;
%include 'exec.ins.pas';

type
  s_t = set of 0..111;
  small_t = set of 0..47;
var
  f, g: s_t;

procedure list(in s: s_t);
var
  k: integer;
begin
  for k := 0 to 111 do
    if k in s then write(' ', k:1);
end;

procedure show(in n: integer; in s: s_t);
begin
  write(n:1, ':');
  list(s);
  writeln;
end;

procedure two(in a: s_t; in n: integer; in b: s_t);
begin
  write('7:');
  list(a);
  write(' /');
  list(b);
  writeln(' = ', n:1);
end;

procedure change(s: s_t);
begin
  s := s - [3];
  s := s - [100];
end;

function twice(in n: integer): integer;
begin
  twice := n * 2;
end;

procedure set_expr_args_$run(n: integer); options(val_param);
var
  k: integer;
  small: small_t;
begin
  f := [3, 100];
  g := [7, 111];
  k := 5;
  show(1, f + [61]);
  show(2, f + [n, 99]);
  show(3, f + g);
  show(4, f - [100]);
  show(5, f * [61..111]);
  show(6, [k, n]);
  two(f + [], twice(k + 1), g * [0..111]);
  for k := 8 to 9 do
    show(8, f + [k]);
  small := [2];
  show(9, small + [n]);
  change(f + [1]);
  show(10, f);
  show(11, g);
end;
