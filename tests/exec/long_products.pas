{ Execution test: shifts of a longword by 16 or more (bead
  domain-pascal-4hjby), the low word zero-extended (domain-pascal-zdh2a),
  longword products with constants as shifts and adds
  (domain-pascal-sahm1), a byte's product in a longword sum
  (domain-pascal-kwgn4), a field masked once (domain-pascal-kbsjq) and
  signed bytes compared as words (domain-pascal-94zpm).

  call: LP_$RUN
  dpc: --compiler-revision=8.89
  expect:
    4660
    18
    -1
    1450704896
    2013265920
    -2
    22136
    65535
    65500
    65516
    163808
    -327616
    130
    -78
    -2147418113
    458745
    -5119
    2963
    2963
    43981
    1
    2
    4
}
module long_products;
%include 'exec.ins.pas';
type
  rec_t = record
    a: integer32;
    lev: [byte] -128..127;
    num: [byte] 0..255;
  end;
  ptr_t = ^rec_t;
  packed_t = packed record
    x: 0..255;
    mid: 0..65535;
    y: 0..255;
  end;

procedure shifts(x, neg: integer32); options(val_param); internal;
begin
  exec_$logv_l(rshft(x, 16));
  exec_$logv_l(rshft(x, 24));
  exec_$logv_l(neg div 65536);
  exec_$logv_l(lshft(x, 16));
  exec_$logv_l(lshft(x, 24));
  exec_$logv_l(neg div 32768);
end;

procedure low(p: ptr_t; x: integer32); options(val_param); internal;
begin
  exec_$logv_l(x & 16#FFFF);
  exec_$logv_l(p^.a & 16#FFFF);
  exec_$logv_l((p^.a - 35) & 16#FFFF);
  if (p^.a & 16#FFFF) <> 0 then
    exec_$logv_l((p^.a & 16#FFFF) - 19);
end;

procedure products(x: integer32); options(val_param); internal;
begin
  exec_$logv_l((x - 4) * 163808);
  exec_$logv_l((x - 7) * 163808);
  exec_$logv_l(x * 26);
  exec_$logv_l((x - 8) * 26);
  exec_$logv_l((x - 6) * 2147418113);
  exec_$logv_l((x + 2) * 65535);
  exec_$logv_l((x - 6) * 5119);
end;

procedure bytes(p: ptr_t; x: integer32; q: packed_t); options(val_param); internal;
begin
  exec_$logv_l(x - 32 - p^.num * 12);
  exec_$logv_l(x - (32 + 12 * p^.num));
  exec_$logv_l(q.mid);
  if p^.lev < 0 then exec_$logv_l(1);
  if p^.lev < p^.num - 250 then exec_$logv_l(2);
  if p^.lev > 0 then exec_$logv_l(3);
  if p^.lev <= -7 then exec_$logv_l(4);
end;

procedure lp_$run;
var
  r: rec_t;
  q: packed_t;
begin
  shifts(16#12345678, -65536);
  r.a := 16#1FFFF;
  low(addr(r), 16#12345678);
  products(5);
  r.lev := -7;
  r.num := 250;
  q.x := 255;
  q.mid := 16#ABCD;
  q.y := 255;
  bytes(addr(r), 5995, q);
end;
