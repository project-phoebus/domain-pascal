{ Execution test (codegen-patterns 9, `abnormal'; ref 5.5.6, p. 5-19): a
  call of an `abnormal' routine that returns a second time with only A5, A6
  and SP as they were (fault_$throw, tools/exectest/stubs.s, overwrites the
  others).  What is read after it is in the frame, whatever would hold it
  in a register: a `with's base (SR10.2 /lib/streams dfile1_$seek
  0x1D6F6), the static link of a nested routine (DIR_$INSERT_ENTRY
  0xE4FD58), a `for' loop's index and limit, a parameter's value and a
  function's result (bead domain-pascal-ju4vz).

  call: ABNORMAL_REGISTERS_$RUN
  expect:
    101
    7
    110
    8
    201
    1
    301
    5
    401
    1
    2
    3
    499
    501
    41
}
module abnormal_registers;

%include 'exec.ins.pas';

type
  frame_t = array[1..4] of integer32;
  rec_t = record
    n: integer;
    a: array[1..5] of integer32;
    next: ^rec_t;
  end;
  rec_ptr_t = ^rec_t;

var
  r1, r2: rec_t;
  f: frame_t;
  thrown: integer;

function fault_$catch(out rec: frame_t): integer32; options(abnormal); extern;
procedure fault_$throw(in rec: frame_t); extern;

procedure work(k: integer);
begin
  r2.a[k] := r2.a[k] + 1;
  exec_$clobber;
end;

{ The base of a `with', of a pointer loaded before the call. }
procedure in_with(var p: rec_ptr_t);
begin
  with p^.next^ do begin
    n := 7;
    if fault_$catch(f) <> 0 then begin
      exec_$logv_w(101);
      exec_$logv_w(n);
      n := n + 1;
      return;
    end;
    work(n - 6);
    a[2] := n;
    fault_$throw(f);
  end;
end;

{ The static link. }
procedure outer(k: integer); options(val_param);
var
  got: integer;

  procedure inner;
  begin
    got := k;
    if fault_$catch(f) <> 0 then begin
      exec_$logv_w(201);
      exec_$logv_w(got);
      return;
    end;
    work(got);
    fault_$throw(f);
  end;

begin
  inner;
end;

{ A value parameter, and one passed by address. }
procedure params(v: integer; in p: rec_ptr_t);
begin
  work(v - 4);
  if fault_$catch(f) <> 0 then begin
    exec_$logv_w(301);
    exec_$logv_w(v);
    p^.a[3] := v;
    return;
  end;
  work(v - 3);
  fault_$throw(f);
end;

{ A loop's index and its limit. }
procedure in_loop(p: rec_ptr_t; limit: integer);
var
  i: integer;
begin
  exec_$logv_w(401);
  for i := 1 to limit do begin
    if fault_$catch(f) <> 0 then
      exec_$logv_w(i)
    else begin
      work(i);
      p^.a[i] := i;
      fault_$throw(f);
    end;
  end;
  exec_$logv_w(499);
end;

{ A function's result. }
function result(k: integer): integer;
begin
  result := k * 10 + 1;
  if fault_$catch(f) <> 0 then return;
  work(k);
  fault_$throw(f);
end;

procedure abnormal_registers_$run;
var
  p: rec_ptr_t;
begin
  p := addr(r1);
  r1.next := addr(r2);
  in_with(p);
  exec_$logv_w(110);
  exec_$logv_w(r2.n);
  outer(1);
  params(5, p);
  in_loop(p, 3);
  exec_$logv_w(501);
  exec_$logv_w(result(4));
end;
