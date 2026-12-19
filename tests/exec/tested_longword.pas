{ Execution test (codegen-patterns 7.1, "A tested longword read again";
  bead domain-pascal-vzjn): a frame longword tested against 0, then
  stored, compared or both from the register it was loaded into, on both
  paths, with D0 free and with a value held over the branch in D0.

  call: TLX_$STORED l:0
  call: TLX_$STORED l:-5
  call: TLX_$COMPARED l:0
  call: TLX_$COMPARED l:327688
  call: TLX_$COMPARED l:65536
  call: TLX_$BOTH l:0 w:3
  call: TLX_$BOTH l:7 w:3
  call: TLX_$BOTH l:9 w:3
  call: TLX_$WORD w:0
  call: TLX_$WORD w:4
  call: TLX_$WORD w:5
  expect:
    mark 100
    mark -5
    mark 1
    mark 1
    mark 2
    mark 100
    mark 4
    mark 7
    mark 4
    mark -1
    mark 4
    mark 0
    mark 40
    mark 5
}
module tested_longword;
%include 'exec.ins.pas';

type
  status_t = record all: integer32; end;

procedure work(in n: integer32; out status: status_t);
begin
  status.all := n;
end;

procedure put(in n: integer32; out status_ret: status_t);
var
  status: status_t;
begin
  work(n, status);
  if status.all <> 0 then
    status_ret := status;
end;

procedure tlx_$stored(in n: integer32); options(val_param);
var
  st: status_t;
begin
  st.all := 100;
  put(n, st);
  exec_$mark(st.all);
end;

procedure tlx_$compared(in n: integer32); options(val_param);
var
  status: status_t;
begin
  work(n, status);
  if (status.all = 0) or else (status.all = 16#50008) then
    exec_$mark(1)
  else
    exec_$mark(2);
end;

procedure add(in n: integer32; in k: integer; out sum: integer; out status_ret: status_t);
var
  status: status_t;
  t: integer;
begin
  work(n, status);
  t := k + 1;
  if status.all <> 0 then begin
    if status.all = 9 then
      status_ret.all := -1
    else
      status_ret := status;
  end;
  sum := t;
end;

procedure tlx_$both(in n: integer32; in k: integer); options(val_param);
var
  st: status_t;
  sum: integer;
begin
  st.all := 100;
  add(n, k, sum, st);
  exec_$mark(st.all);
  exec_$mark(sum);
end;

procedure word(in out n: integer);
begin
  if n <> 0 then begin
    if n = 4 then
      n := 40;
  end;
end;

procedure tlx_$word(in n: integer); options(val_param);
var
  v: integer;
begin
  v := n;
  word(v);
  exec_$mark(v);
end;
