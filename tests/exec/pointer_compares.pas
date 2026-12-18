{ Execution test (/lib/gprlib gap 92, bead domain-pascal-bxzi;
  codegen-patterns 7.1): pointers compared for `=` and `<>`: two in memory,
  one with the address of a field of the record that holds it, a local with
  an element's address and with a parameter's, each equal and not, and a
  pointer compared twice and then followed.

  call: PC_$RUN
  warns: best effort (not byte-identical)
  expect:
    1
    0
    0
    1
    3
    1
    0
    7
}
module pointer_compares;
%include 'exec.ins.pas';
type
  node_ptr_t = ^node_t;
  node_t = record
    next: node_ptr_t;
    prev: node_ptr_t;
    val: integer32;
    top: ^integer32;
  end;
var
  a, b: node_t;
  v: array[1..4] of integer32;

procedure two(in x, y: node_t);
begin
  if x.next = y.next then exec_$log_l(1) else exec_$log_l(0);
end;

procedure field(in x: node_t);
begin
  if x.top <> addr(x.val) then exec_$log_l(1) else exec_$log_l(0);
end;

procedure element(p: univ_ptr); options(val_param);
var
  i, k: integer;
begin
  k := 0;
  for i := 1 to 4 do
    if p = addr(v[i]) then k := i;
  exec_$log_l(k);
end;

procedure param(in x: node_t);
begin
  if x.prev = addr(x) then exec_$log_l(1) else exec_$log_l(0);
end;

procedure follow(in x: node_t);
begin
  if x.next <> x.prev then
    if x.next = addr(b) then
      exec_$log_l(x.next^.val);
end;

procedure pc_$run;
begin
  a.next := addr(b);  b.next := addr(b);
  a.prev := addr(a);  b.prev := nil;
  b.val := 7;
  a.top := addr(a.val);
  b.top := addr(a.val);
  two(a, b);
  b.next := nil;
  two(a, b);
  field(a);
  field(b);
  element(addr(v[3]));
  param(a);
  param(b);
  follow(a);
end;
