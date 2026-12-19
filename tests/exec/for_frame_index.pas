{ A `for` whose index and locals lose their registers to longer-lived values,
  its bound a difference (/lib/ftnlib pas_$append 0x15DB6 `subq.w #3;
  bmi.w`; bead domain-pascal-k6dj), and by-value parameters that stay in
  their slots where the registers run out (NETLOG_$LOG_IT 0xE71BFC, bead
  domain-pascal-57oj): the passes and the parameters' values.
  call: FF_$RUN
  expect:
    0
    0
    2
    14600
    14
    11345780
    0
}
module ff;
%include 'exec.ins.pas';
type
  r_t = record a, b, c, d: integer32 end;
  p_t = ^r_t;
var
  n_calls: static integer32 := 0;

procedure tick(i: integer); options(val_param, internal);
begin
  n_calls := n_calls + i;
end;

{ more values live through the loop than there are data registers }
function sum(n, a, b, c, d, e, f, g: integer): integer32;
  options(val_param);
var
  k, j, u, v, w, x, y, z: integer;
  s: integer32;
begin
  s := 0;
  u := a;  v := b;  w := c;  x := d;  y := e;  z := f + g;
  for k := 2 to n - 1 do begin
    tick(k);
    for j := 1 to 2 do begin
      tick(0);
      u := u + v;  v := v + w;  w := w + x;  x := x + y;  y := y + z;
      z := z + u;
    end;
    s := s + u + v + w + x + y + z;
  end;
  sum := s;
end;

{ one use of each address in a loop }
procedure pick(n: integer; in r1, r2, r3, r4: r_t; out s: integer32);
  options(val_param);
var
  k: integer;
  p: p_t;
begin
  s := 0;
  for k := 2 to n - 1 do begin
    case k of
      2: p := addr(r1);
      3: p := addr(r2);
      4: p := addr(r3);
      5: p := addr(r4);
    end;
    tick(0);
    s := s * 100 + p^.a + p^.d;
  end;
end;

procedure ff_$run;
var
  r: array[1..4] of r_t;
  i: integer;
  s: integer32;
begin
  for i := 1 to 4 do begin
    r[i].a := i * 22 - 11;
    r[i].d := i - 1;
  end;
  exec_$log_l(sum(2, 1, 2, 3, 4, 5, 6, 7));
  exec_$log_l(n_calls);
  discard(sum(3, 1, 2, 3, 4, 5, 6, 7));
  exec_$log_l(n_calls);
  n_calls := 0;
  exec_$log_l(sum(6, 1, 2, 3, 4, 5, 6, 7));
  exec_$log_l(n_calls);
  pick(6, r[1], r[2], r[3], r[4], s);
  exec_$log_l(s);
  pick(2, r[1], r[2], r[3], r[4], s);
  exec_$log_l(s);
end;
