{ aarch64 execution test (bead domain-pascal-0jxq): records laid out as for
  the MC68020, an `aligned(0)' field at any byte (ref 3.15.6.3), as SAU9
  shares them with the PROM.  Run on the PROM with the MMU off, where an
  unaligned access faults: the fields are read and written in bytes.
  - the sizes (a record's is even), as the m68k's with `-cpu 3000', and
    the fields' bytes in place;
  - a longword, a word and a real at odd offsets, through the
    frame, a by-address parameter and the unit's data;
  - a store leaves its neighbours alone; `+ 1' in place; a whole record
    copied; an array of such records, the index not constant.

  call: ODD_FIELDS_$RUN
  expect:
    8
    6
    14
    mem 00 00 07 01 01 01 01 09 00 00 00 00 00 00 00 00
    305419896
    -2
    305419897
    -3
    305419897
    -3
    7
    9
    1000
    -1000
    1001
    -999
    true
    77
    true
    5
}
module odd_fields;
%include 'exec.ins.pas';

type
  dev_t = packed record
    kind: 0..255;
    flag: 0..255;
    ctlr: 0..255;
    id: [aligned(0)] integer32;
    last: 0..255;
  end;
  five_t = packed record
    b: 0..255;
    l: [aligned(0)] integer32;
  end;
  mix_t = packed record
    b: 0..255;
    w: [aligned(0)] integer;
    c: 0..255;
    x: [aligned(0)] single;
    d: 0..255;
    n: [aligned(0)] integer32;
  end;
  rec_t = record
    d: dev_t;
    next: dev_t;
  end;
var
  r: rec_t;
  tab: array [1..6] of five_t;
  m: mix_t;
  ok: boolean;

procedure put2(a, b: integer32); options(val_param);
begin
  exec_$logv_l(a);
  exec_$logv_l(b);
end;

procedure change(in out q: rec_t);
begin
  q.d.id := q.d.id + 1;
  q.next.id := q.next.id - 1;
end;

procedure table(i, j: integer); options(val_param);
var
  k: integer;
begin
  for k := 1 to 6 do begin
    tab[k].b := k;
    tab[k].l := 0;
  end;
  tab[i].l := 1000;
  tab[j].l := -1000;
  put2(tab[i].l, tab[j].l);
  tab[i].l := tab[i].l + 1;
  tab[j].l := tab[j].l + 1;
  put2(tab[i].l, tab[j].l);
  ok := true;
  for k := 1 to 6 do begin
    if tab[k].b <> k then ok := false;
    if (k <> i) and (k <> j) and (tab[k].l <> 0) then ok := false;
  end;
end;

procedure odd_fields_$run;
var
  s: rec_t;
begin
  exec_$logv_l(sizeof(dev_t));
  exec_$logv_l(sizeof(five_t));
  exec_$logv_l(sizeof(mix_t));
  r.d.ctlr := 7;
  r.d.last := 9;
  r.d.id := 16#01010101;
  exec_$log_mem(r, 16);
  r.d.id := 16#12345678;
  r.next.id := -2;
  put2(r.d.id, r.next.id);
  change(r);
  put2(r.d.id, r.next.id);
  s := r;
  put2(s.d.id, s.next.id);
  put2(s.d.ctlr, s.d.last);
  table(2, 5);
  exec_$log_bool(ok);
  m.b := 1;
  m.c := 2;
  m.d := 3;
  m.w := 77;
  m.x := 2.5;
  m.n := 5;
  exec_$logv_w(m.w);
  if (m.b <> 1) or (m.c <> 2) or (m.d <> 3) or (m.x <> 2.5) then ok := false;
  exec_$log_bool(ok);
  exec_$logv_l(m.n);
end;
