{ Execution test (bead domain-pascal-l8rpl; ref 5.5.6, p. 5-19): what a
  routine holds outside its variables around a call that comes back a
  second time (abnormal_registers.pas).  A `for' loop goes on with the
  passes left when the handler runs, not those left when it was set; the
  parts of an expression and the other arguments of a call are there again.

  call: ABNORMAL_LOOPS_$RUN
  expect:
    1
    2
    3
    103
    4
    5
    200
    11
    12
    1012
    13
    21
    22
    23
    300
    1234
    11234
    400
}
module abnormal_loops;

%include 'exec.ins.pas';

type
  frame_t = array[1..4] of integer32;

var
  f: frame_t;
  hits, total: integer32;

function fault_$catch(out rec: frame_t): integer32; options(abnormal); extern;
procedure fault_$throw(in rec: frame_t); extern;

{ Calls, and values held around them, that write over what was below the
  caller's frame. }
function deep(n: integer32): integer32; options(val_param);
var
  a: array[1..12] of integer32;
  i: integer;
begin
  for i := 1 to 12 do a[i] := n * i + 77;
  if n > 0 then
    deep := (a[1] + a[2]) * (a[3] + deep(n - 1)) + a[12]
  else
    deep := a[5];
end;

{ Set in the first pass, signalled in the third. }
procedure later(n: integer); options(val_param);
var
  i: integer;
begin
  hits := 0;
  for i := 1 to n do begin
    if i = 1 then
      if fault_$catch(f) <> 0 then begin
        exec_$logv_l(100 + i);
        next;
      end;
    exec_$logv_w(i);
    total := total + deep(3);
    if (i = 3) and (hits = 0) then begin
      hits := 1;
      fault_$throw(f);
    end;
  end;
end;

{ A loop in a loop, each signal in the inner one. }
procedure both(n, m: integer); options(val_param);
var
  i, k: integer;
begin
  hits := 0;
  for i := 1 to n do
    for k := 1 to m do begin
      if fault_$catch(f) <> 0 then begin
        exec_$logv_l(1000 + i * 10 + k);
        next;
      end;
      exec_$logv_w(i * 10 + k);
      total := total + deep(2);
      if (i = 1) and (k = 2) and (hits = 0) then begin
        hits := 1;
        fault_$throw(f);
      end;
    end;
end;

function four(a, b, c, d: integer32): integer32; options(val_param);
begin
  four := a * 1000 + b * 100 + c * 10 + d;
end;

{ The other arguments of a call, and an operand. }
procedure held(k: integer32); options(val_param);
var
  r: integer32;
begin
  hits := 0;
  r := k * 10000 * fault_$catch(f) + four(k, k + 1, k + 2, k + 3);
  exec_$logv_l(r);
  total := total + deep(4);
  if hits = 0 then begin
    hits := 1;
    fault_$throw(f);
  end;
end;

procedure abnormal_loops_$run;
begin
  total := 0;
  later(5);
  exec_$logv_l(200);
  both(2, 3);
  exec_$logv_l(300);
  held(1);
  exec_$logv_l(400);
end;
