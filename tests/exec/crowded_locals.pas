{ Execution test (/lib/gprlib gap 167, bead domain-pascal-7glq;
  codegen-patterns 12.4, "Spilling"): more variables live across calls that
  write the callee-saved registers than there are registers.  The locals and
  the `for' indices among them are worked on in their frame places, and the
  parameters loaded again from their slots: words, longwords, bytes and
  booleans, an index read in its loop and after an `exit', one variable the
  index of two loops, a byte and a longword index, `downto', loops in an
  `if' and in a `case' arm, and value parameters of each size, one assigned.

  call: CL_$REALS
  call: CL_$INDICES
  call: CL_$PARAMS w:5 l:70000 b:200 l:-3
  warns: best effort (not byte-identical)
  expect:
    30
    8
    15
    255
    100003
    36
    65
    6
    3
    12
    186
    199998
    24
    5
    70000
    200
    -3
    12
    280000
    800
    -12
}
module crowded_locals;
%include 'exec.ins.pas';
type
  byte_t = [byte] 0..255;

procedure reals_in(in n: integer; in u: real);
var
  a: array[0..9] of real;
  v, w: real;
  idx, k, i, total: integer;
  big: integer32;
  flag: boolean;
  c: byte_t;
begin
  v := u;
  for i := 0 to 9 do a[i] := 1.0;
  idx := 3;
  big := 100000;
  flag := false;
  c := 250;
  total := 0;
  for i := n downto 1 do begin
    k := idx;
    idx := idx - 1;
    if idx < 0 then idx := 9;
    w := v * a[k];
    a[idx] := w + 1.0;
    v := w / a[k];
    total := total + i + k;
    if k = 0 then flag := true;
    c := c + 1;
    big := big + 1;
    if big = 100003 then big := big;
  end;
  exec_$log_l(total);
  exec_$log_l(idx);
  exec_$log_l(round(v) + n * 2 + 4);
  if flag then exec_$log_l(c) else exec_$log_l(0);
  exec_$log_l(big - 2);
end;

procedure cl_$reals;
begin
  reals_in(5, 1.0);
end;

procedure in_loops(in n: integer; in u: real);
var
  a: array[1..8] of real;
  v: real;
  i, j, last: integer;
  ch: char;
  l: integer32;
  sum, count: integer;
  lsum: integer32;
begin
  for i := 1 to 8 do a[i] := u;
  v := u;
  sum := 0;
  count := 0;
  for i := 1 to 8 do begin
    v := v * a[i];
    sum := sum + i;
    count := count + 1;
  end;
  exec_$log_l(sum);
  for ch := 'A' to 'Z' do begin
    v := v * a[1];
    last := ord(ch);
    if v < 100.0 then exit;
    sum := sum + 1;
  end;
  exec_$log_l(last);
  sum := 0;
  if n > 0 then
    for i := n downto 1 do
      for j := i to n do begin
        v := v * a[j];
        sum := sum + 1;
        if v > 2.0 then sum := 0;
      end;
  exec_$log_l(sum);
  count := 0;
  for i := 1 to 8 do begin
    v := v * a[i];
    if i = 3 then exit;
    count := count + i;
  end;
  exec_$log_l(count);
  lsum := 0;
  case n of
    1: exec_$log_l(0);
    3: begin
        for l := 1 to n do begin
          v := v * a[2];
          lsum := lsum + l + l;
        end;
        exec_$log_l(lsum);
      end;
    otherwise exec_$log_l(1);
  end;
  lsum := 0;
  for l := 33332 to 33334 do begin
    v := v * a[2];
    lsum := lsum + l + l;
    count := count + sum * 10 + 1;
  end;
  exec_$log_l(count);
  exec_$log_l(lsum);
end;

procedure cl_$indices;
begin
  in_loops(3, 1.0);
end;

procedure cl_$params(w: integer; l: integer32; b: byte_t; m: integer32);
  options(val_param);
var
  v: real;
  n, i: integer;
  sw, sb: integer;
  sl, sm: integer32;
begin
  v := 2.0;
  n := 12;
  sw := 0;  sb := 0;  sl := 0;  sm := 0;
  for i := 1 to 4 do begin
    v := v * 2.0;
    sw := sw + 3;
    sb := sb + b;
    sl := sl + l;
    sm := sm + m;
    n := n * 2;
    if v > 1000.0 then w := 1;
  end;
  exec_$log_l(n div 8);
  exec_$log_l(w);
  exec_$log_l(l);
  exec_$log_l(b);
  exec_$log_l(m);
  exec_$log_l(sw);
  exec_$log_l(sl);
  exec_$log_l(sb);
  exec_$log_l(sm);
end;
