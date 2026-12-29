{ Execution test (Reported by domain-fortran, the FORTRAN 10.9 compiler's
  source): `in' on a computed set of a byte, a word and a longword (bead
  domain-pascal-g20rz); records of other sizes compared (bead
  domain-pascal-c6ljs); a double constant by address (bead
  domain-pascal-cb5z7).

  call: SET_EXPR_MEMBER_$RUN w:0
  call: SET_EXPR_MEMBER_$RUN w:1
  call: SET_EXPR_MEMBER_$RUN w:3
  call: SET_EXPR_MEMBER_$BLOCKS
  call: SET_EXPR_MEMBER_$REAL
  expect:
    0
    0
    2
    1
    0
    1
    0
    1
    0
    0
    3
    0
    1
    1
    0
    1
    1
    1
    2
    3
    0
    1
    0
    0
    1
    1
    0
    1
    0
    1
    0
    5
    0
    1073217536
    -1073741824
}
module set_expr_member;
%include 'exec.ins.pas';

type
  t = (a, b, c, d);
  s_t = set of t;
  l_t = set of 0..31;
  y_t = [byte] set of 0..7;
  w_t = record a: array [1..4629] of integer; end;
  q_t = record a: array [1..700] of integer32; end;
  o_t = packed record a: array [1..333] of char; end;
  pair_t = record hi, lo: integer32; end;

var
  w1, w2: w_t;
  q1, q2: q_t;
  o1, o2: o_t;

function which(k: integer): integer;
begin
  which := k;
end;

function kept(x: l_t): l_t;
begin
  kept := x;
end;

procedure bit(x: boolean);
begin
  if x then exec_$log_l(1) else exec_$log_l(0);
end;

procedure set_expr_member_$run(k: integer); options(val_param);
var
  v: t;
  s, s2: s_t;
  l: l_t;
  y: y_t;
begin
  v := t(k);
  s := [a, c, d];
  s2 := [d];
  l := [0, 1, 19];
  y := [1, 3];
  bit(v in s - [a, b]);
  bit(v in s * s2);
  if v in s + s2 then exec_$log_l(2);
  if not (v in s - s2) then exec_$log_l(3);
  bit(k in l - [1]);
  bit(k + 16 in l + [17]);
  bit(which(k) in l * [0..3]);
  bit(which(k) + 1 in kept(l) - [1]);
  bit(k in y + [0]);
  if (k > 0) and (k in l - [1]) then exec_$log_l(4);
end;

procedure set_expr_member_$blocks;
var
  i: integer;
begin
  for i := 1 to 4629 do begin w1.a[i] := i; w2.a[i] := i; end;
  for i := 1 to 700 do begin q1.a[i] := i; q2.a[i] := i; end;
  for i := 1 to 333 do begin o1.a[i] := 'x'; o2.a[i] := 'x'; end;
  bit(w1 = w2); bit(q1 <> q2); bit(o1 = o2);
  w2.a[4629] := 0; q2.a[700] := 0; o2.a[333] := 'y';
  bit(w1 = w2); bit(q1 <> q2); bit(o1 = o2);
  if w1 <> w2 then exec_$log_l(5);
  w2.a[4629] := 4629; w2.a[1] := 0;
  if w1 = w2 then exec_$log_l(6);
end;

procedure conv(in x: univ double);
var
  p: ^pair_t;
begin
  p := addr(x);
  exec_$log_l(p^.hi + p^.lo);
end;

procedure set_expr_member_$real;
begin
  conv(0.0);
  conv(1.5);
  conv(-2.0);
end;
