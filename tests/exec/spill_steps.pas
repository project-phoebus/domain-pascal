{ Execution test: a `for' loop over more arrays than there are address
  registers (codegen-patterns 12.4, "Spilling"; bead domain-pascal-z3jwz):
  the stepped pointers held in data registers and frame slots are stepped
  where they are, `addq.l #4,Dw', `addq.l #4,(d,A6)' and, for the 20-byte
  records, `addi.l'; once more with a call in the loop.

  call: SS_$T w:5
  expect:
    1596
    1596
    1596
    20
    741
    10
    0
}
module spill_steps;
%include 'exec.ins.pas';

type
  longs_t = array[1..6] of integer32;
  lp_t = ^longs_t;
  rec_t = record a, b, c, d, e: integer32; end;
  recs_t = array[1..6] of rec_t;
  rp_t = ^recs_t;

var
  a, b, c, d, e, f, g, h: longs_t;
  r, s, t, u, v, w: recs_t;
  steps: integer;

procedure sum(p1, p2, p3, p4, p5, p6, p7, p8: lp_t; n: integer);
  options(val_param, internal);
var i: integer;
begin
  for i := 1 to n do
    p8^[i] := p1^[i] + p2^[i] + p3^[i] + p4^[i] + p5^[i] + p6^[i] + p7^[i];
end;

procedure step(x: integer32); options(val_param);
begin
  steps := steps + x;
end;

procedure with_call(p1, p2, p3, p4, p5, p6, p7, p8: lp_t; n: integer);
  options(val_param, internal);
var i: integer;
begin
  for i := 1 to n do begin
    step(p1^[i]);
    p8^[i] := p2^[i] + p3^[i] + p4^[i] + p5^[i];
    step(1);
    p8^[i] := p8^[i] + p1^[i] + p6^[i] + p7^[i];
  end;
end;

procedure records(p, q, o, u, v, w: rp_t; l1, l4: lp_t; n: integer);
  options(val_param, internal);
var i: integer;
begin
  for i := 1 to n do begin
    o^[i].c := p^[i].a + q^[i].e;
    u^[i].d := l1^[i];
    v^[i].d := u^[i].d * 2;
    w^[i].b := v^[i].d * 4;
    l4^[i] := o^[i].c + u^[i].d + v^[i].d + w^[i].b;
  end;
end;

function total(p: lp_t; n: integer): integer32; options(val_param, internal);
var i: integer; x: integer32;
begin
  x := 0;
  for i := 1 to n do x := x * 2 + p^[i];
  total := x;
end;

procedure ss_$t(n: integer); options(val_param);
var i: integer;
begin
  for i := 1 to 6 do begin
    a[i] := i; b[i] := 2 * i; c[i] := 3 * i; d[i] := 4 * i;
    e[i] := 5 * i; f[i] := 6 * i; g[i] := 7 * i; h[i] := 0;
    r[i].a := i; r[i].e := -1; s[i].e := i; s[i].a := -1; t[i].c := 0;
  end;
  sum(addr(a), addr(b), addr(c), addr(d), addr(e), addr(f), addr(g), addr(h), n);
  exec_$log_l(total(addr(h), 5));
  exec_$log_l(total(addr(h), 6) div 2);
  steps := 0;
  with_call(addr(a), addr(b), addr(c), addr(d), addr(e), addr(f), addr(g), addr(h), n);
  exec_$log_l(total(addr(h), 5));
  exec_$log_l(steps);
  records(addr(r), addr(s), addr(t), addr(u), addr(v), addr(w), addr(a), addr(h), n);
  exec_$log_l(total(addr(h), 5));
  exec_$log_l(t[5].c);
  exec_$log_l(h[6]);
end;
