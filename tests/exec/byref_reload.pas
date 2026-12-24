{ Execution test: a scalar passed by address is read back after a call
  whenever something can read it (codegen-patterns 12.5, "Locals passed by
  address"; bead domain-pascal-i8g0l): the next pass of a loop, also from
  inside another loop, and the paths that skip a later call.

  call: LOOPS w:3
  call: SKIPS w:0 l:40
  call: SKIPS w:1 l:50
  call: CELLS w:3
  expect:
    20
    10
    21
    11
    22
    12
    33
    23
    13
    54
    34
    14
    45
    25
    15
    -1
    16
    80
    120
    100
    140
    60
    100
    90
    100
    140
    41
    100
    200
    40
    39
    1
    107
    157
    2
    70
    120
    107
    157
    3
    100
    50
    100
    4
    51
    107
    147
    5
    30
    29
    1000
    2000
    3000
    4000
    4030
    2010
    10
}
module byref_reload;

type
  node_t = record
    next: ^node_t;
    val: integer32;
  end;
  node_ptr_t = ^node_t;

var
  left: integer;
  nodes: array[1..4] of node_t;

procedure exec_$logv_l(in v: integer32); val_param; extern;

{ next - counts left down; more until it is 0. }
procedure next_(out more: boolean; out n: integer32); internal;
begin
  left := left - 1;
  more := left > 0;
  n := left * 10;
end;

function set_(in yes: integer; out n: integer32): boolean; internal;
begin
  n := yes * 7 + 100;
  set_ := yes > 0;
end;

function yes(in w: integer): boolean; internal;
begin
  yes := w > 0;
end;

procedure step(in out p: node_ptr_t); internal;
begin
  p := p^.next;
end;

procedure loops(w: integer); val_param;
var
  more: boolean;
  n: integer32;
  i: integer;
  k: integer;
begin
  left := w;
  next_(more, n);
  while more do begin
    exec_$logv_l(n);
    next_(more, n);
  end;
  left := w;
  next_(more, n);
  while n > 0 do begin
    exec_$logv_l(n + 1);
    next_(more, n);
  end;
  left := w;
  next_(more, n);
  repeat
    exec_$logv_l(n + 2);
    next_(more, n);
  until not more;
  left := w + 1;
  next_(more, n);
  for i := 1 to 3 do begin
    exec_$logv_l(n + 3);
    next_(more, n);
  end;
  { read on the outer loop's next pass only }
  left := 6;
  next_(more, n);
  while more do begin
    exec_$logv_l(n + 4);
    for k := 1 to 2 do
      next_(more, n);
  end;
  left := 5;
  next_(more, n);
  while more do begin
    if n = 30 then begin
      next_(more, n);
      next;
    end;
    exec_$logv_l(n + 5);
    case left of
      4, 2: next_(more, n);
      otherwise begin
        exec_$logv_l(-1);
        exit;
      end;
    end;
  end;
  exec_$logv_l(n + 6);
end;

procedure skips(w: integer; l: integer32); val_param;
var
  b: boolean;
  n: integer32;
  m: integer32;
begin
  left := 9;
  next_(b, n);
  if yes(w) and then set_(w, n) then exec_$logv_l(1);
  exec_$logv_l(n);
  exec_$logv_l(n + l);
  next_(b, n);
  if yes(w) or else set_(w, n) then exec_$logv_l(2);
  exec_$logv_l(n);
  exec_$logv_l(n + l);
  next_(b, n);
  b := yes(w) and then set_(w, n);
  exec_$logv_l(n);
  exec_$logv_l(n + l);
  if b then exec_$logv_l(3);
  next_(b, n);
  exec_$logv_l(n + l);
  b := yes(w) or else set_(w, n);
  exec_$logv_l(n);
  exec_$logv_l(n + l);
  if b then exec_$logv_l(4);
  m := l;
  exec_$logv_l(m + 1);
  while yes(left - 4) and then set_(w, m) do
    next_(b, n);
  exec_$logv_l(m);
  exec_$logv_l(m + n);
  next_(b, n);
  if w = 1 then
    if not (yes(w - 1) and then set_(3, n)) then exec_$logv_l(5);
  exec_$logv_l(n);
  exec_$logv_l(n - 1);
end;

procedure cells(w: integer); val_param;
var
  p: node_ptr_t;
  a: integer32;
  b: integer32;
  more: boolean;
  i: integer;
begin
  for i := 1 to 3 do begin
    nodes[i].next := addr(nodes[i + 1]);
    nodes[i].val := i * 1000;
  end;
  nodes[4].next := nil;
  nodes[4].val := 4000;
  p := addr(nodes[1]);
  while p <> nil do begin
    exec_$logv_l(p^.val);
    step(p);
  end;
  left := w + 2;
  next_(more, a);
  next_(more, b);
  while more do begin
    exec_$logv_l(a * 100 + b);
    next_(more, a);
    if more then next_(more, b);
  end;
  exec_$logv_l(a * 100 + b);
end;
