{ Execution test (bead domain-pascal-7x7ap): a non-local `goto' to a label
  inside a `with' statement, of an array's element, through a pointer, and
  two nested: the record is read after the label, though the routines left
  have used every register (/sys/dm/dm pad_write 0x23540 reads the
  record's address from its frame).

  call: NGW_$RUN
  expect:
    101
    30
    7
    202
    30
    8
    303
    51
    41
    0
}
module nonlocal_goto_with;
%include 'exec.ins.pas';
type
  rec_t = record a, b: integer; next: ^rec_t; end;
define ngw_$run;
var
  (ngw_tab) tab: array[1..10] of rec_t;

procedure busy(var r: integer32; n: integer32);
var
  x: integer32;
begin
  x := n * 2 + (n * 3 + (n * 4 + (n * 5 + (n * 6 + exec_$id_l(n)))));
  r := x;
end;

procedure element(n: integer);
label
  failed;
var
  junk: integer32;
  procedure bad;
  begin
    busy(junk, 9);
    goto failed;
  end;
begin
  with tab[n] : p do begin
    p.b := p.b + 1;
    if p.a > 0 then bad;
    exec_$logv_l(-1);
    return;
failed:
    exec_$logv_l(p.a);
    exec_$logv_l(p.b + 9);
    p.b := 7;
  end;
  exec_$logv_l(tab[n].b);
end;

procedure pointer(q: univ_ptr);
label
  failed;
type
  rec_ptr = ^rec_t;
var
  junk: integer32;
  r: rec_ptr;
  procedure bad;
  begin
    busy(junk, 11);
    goto failed;
  end;
begin
  r := q;
  with r^ : p, tab[3] : t do begin
    bad;
    exec_$logv_l(-2);
failed:
    exec_$logv_l(p.a);
    exec_$logv_l(p.b);
    p.b := t.b + 1;
    t.b := 8;
  end;
  exec_$logv_l(tab[3].b);
end;

procedure plain;
begin
  with tab[4] : p do begin
    exec_$logv_l(p.a);
    exec_$logv_l(p.b);
  end;
end;

procedure ngw_$run;
var
  i: integer;
begin
  for i := 1 to 10 do begin
    tab[i].a := i * 101;
    tab[i].b := i * 10 + 10;
  end;
  element(1);
  pointer(addr(tab[2]));
  tab[4].a := 303;
  tab[4].b := tab[2].b + 10;
  plain;
  exec_$logv_l(tab[2].b);
  exec_$logv_l(0);
end;
