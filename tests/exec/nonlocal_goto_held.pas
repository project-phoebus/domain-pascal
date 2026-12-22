{ Execution test (bead domain-pascal-cxtrp): what is read after a label
  that a nested routine jumps to is read from memory: a value parameter
  that is an array's index, before a `return' and after a backward `goto'
  too, a pointer local just dereferenced through A0, a function's result
  set before the label, and the enclosing routine's variable in a routine
  that is itself nested.

  call: NGH_$RUN
  expect:
    50
    5
    6
    72
    -1
    3
    41
    42
}
module nonlocal_goto_held;
%include 'exec.ins.pas';
define ngh_$run;
type
  rec_t = record a, b: integer; end;
  rec_ptr = ^rec_t;
var
  (ngh_tab) tab: array[1..10] of rec_t;

procedure busy;
var
  i, j, k, l: integer;
begin
  i := exec_$id_w(1);
  j := exec_$id_w(2);
  k := exec_$id_w(3);
  l := exec_$id_w(4);
  exec_$clobber;
  if i + j + k + l + i * j + k * l < 0 then exec_$logv_w(-1);
end;

procedure element(n: integer);
label failed;
  procedure bad;
  var i, j, k, l: integer;
  begin
    i := exec_$id_w(1); j := exec_$id_w(2); k := exec_$id_w(3); l := exec_$id_w(4);
    exec_$clobber;
    if i + j + k + l + i * j + k * l > 0 then goto failed;
  end;
begin
  tab[n].b := tab[n].b + 1;
  if tab[n].a > 0 then bad;
  exec_$logv_w(n);
failed:
  exec_$logv_w(tab[n].b - 1);
end;

procedure given(q: univ_ptr);
label failed;
var p: rec_ptr;
  procedure bad;
  begin
    busy;
    goto failed;
  end;
begin
  p := rec_ptr(q);
  if p^.a > 4 then bad;
  return;
failed:
  exec_$logv_w(p^.b);
end;

function get(n: integer): rec_ptr;
begin
  get := addr(tab[n]);
end;

procedure called(n: integer);
label failed;
var p: rec_ptr;
  procedure bad;
  begin
    busy;
    goto failed;
  end;
begin
  p := get(n);
  if p^.a > 4 then bad;
  return;
failed:
  exec_$logv_w(p^.b);
end;

procedure again(n: integer);
label once_more, failed;
var tries: integer;
  procedure bad;
  var i, j, k, l: integer;
  begin
    i := exec_$id_w(1); j := exec_$id_w(2); k := exec_$id_w(3); l := exec_$id_w(4);
    exec_$clobber;
    if i + j + k + l + i * j + k * l > 0 then goto failed;
  end;
begin
  tries := 0;
once_more:
  tab[n].b := tab[n].b + 1;
  if tries < 2 then bad;
  exec_$logv_w(tab[n].b - 1);
  return;
failed:
  tries := tries + 1;
  goto once_more;
end;

function result(n: integer): integer;
label done;
  procedure bad;
  var i, j, k, l: integer;
  begin
    i := exec_$id_w(1); j := exec_$id_w(2); k := exec_$id_w(3); l := exec_$id_w(4);
    exec_$clobber;
    if i + j + k + l + i * j + k * l > 0 then goto done;
  end;
begin
  result := -1;
  if n > 5 then bad;
  result := n;
done:
  busy;
end;

procedure outer(n: integer);
var seen: integer;
  procedure middle(k: integer);
  label failed;
    procedure bad;
    var i, j, m, l: integer;
    begin
      i := exec_$id_w(1); j := exec_$id_w(2); m := exec_$id_w(3); l := exec_$id_w(4);
      exec_$clobber;
      if i + j + m + l + i * j + m * l > 0 then goto failed;
    end;
  begin
    seen := seen + k;
    if seen > 0 then bad;
    seen := 0;
  failed:
    exec_$logv_w(seen);
    seen := seen + 1;
  end;
begin
  seen := n;
  middle(1);
  exec_$logv_w(seen);
end;

procedure ngh_$run;
var
  i: integer;
begin
  for i := 1 to 10 do begin
    tab[i].a := i;
    tab[i].b := i * 10;
  end;
  element(5);
  tab[8].a := 9;
  tab[8].b := 5;
  given(addr(tab[8]));
  tab[9].b := 6;
  called(9);
  again(7);
  exec_$logv_w(result(6));
  exec_$logv_w(result(3));
  outer(40);
end;
