{ Execution test: options(nosave) on a routine pointer type (ref 5.5.8,
  p. 5-19): nothing stays in D2-D7/A2-A4 across a call through it, and
  the caller saves them (SR10.2 /lib/pmlib run_db_fh 0x1EE9A; bead
  domain-pascal-pkr4n).  exec_$nosave clobbers D0-D7 and A0-A4; it is
  declared without the option here, as its address could not be taken.

  call: NOSAVE_POINTER w:3
  expect:
    3
    7
    2
    7
    1
    7
    13
}
module nosave_pointer;
type
  proc_t = ^procedure; options(nosave);
  rec_p = ^rec_t;
  rec_t = record next: rec_p; func: proc_t; v: integer end;
var
  recs: array[1..3] of rec_t;
procedure exec_$logv_l(in v: integer32); options(val_param); extern;
procedure exec_$nosave; extern;

procedure walk(list: rec_p; k: integer32; var total: integer32); options(val_param);
var
  h: rec_p;
begin
  h := list;
  while h <> nil do begin
    h^.func^;
    exec_$logv_l(h^.v);
    h^.func^;
    exec_$logv_l(k);
    total := total + h^.v;
    h := h^.next;
  end;
  total := total + k;
end;

procedure nosave_pointer(n: integer); options(val_param);
var
  i: integer;
  t: integer32;
begin
  for i := 1 to n do begin
    recs[i].v := i;
    recs[i].func := addr(exec_$nosave);
    if i = 1 then recs[i].next := nil else recs[i].next := addr(recs[i - 1]);
  end;
  t := 0;
  walk(addr(recs[n]), 7, t);
  exec_$logv_l(t);
end;
