{ Execution test (bead domain-pascal-w0gc0): members of a volatile set of
  more than a longword added and taken out, in Domain/OS user code each by
  one change of its byte on the kernel's page; a range, `in', a copy both
  ways, a constant; the neighbours stay.

  call: VOLATILE_BIG_SET_$RUN w:200
  expect:
    true
    false
    true
    true
    false
    true
    false
    5
    true
    false
    77
}
module volatile_big_set;
%include 'exec.ins.pas';
type
  set_t = set of 0..255;
  file_t = record
    max: integer32;
    open: [volatile] set_t;
    last: integer32;
  end;
  file_p = ^file_t;
var
  f: static file_t;

procedure mark(in p: file_p; in c: integer);
begin
  p^.open := p^.open + [c];
end;

procedure clear(in p: file_p; in c: integer);
begin
  p^.open := p^.open - [c];
end;

function is_open(in p: file_p; in c: integer): boolean;
begin
  is_open := c in p^.open;
end;

procedure volatile_big_set_$run(c: integer); options(val_param);
var
  s: set_t;
  i, n: integer;
begin
  f.max := 0;
  f.last := 77;
  f.open := [];
  mark(addr(f), c);
  mark(addr(f), 0);
  mark(addr(f), 255);
  mark(addr(f), 7);
  exec_$log_bool(is_open(addr(f), c));
  exec_$log_bool(is_open(addr(f), c + 1));
  exec_$log_bool(is_open(addr(f), 0));
  exec_$log_bool(is_open(addr(f), 255));
  clear(addr(f), c);
  exec_$log_bool(is_open(addr(f), c));
  exec_$log_bool(is_open(addr(f), 7));
  f.open := f.open - [7, 255];
  exec_$log_bool(is_open(addr(f), 7));
  f.open := f.open + [c..c + 3];
  s := f.open;
  n := 0;
  for i := 0 to 255 do
    if i in s then
      n := n + 1;
  exec_$log_l(n);
  s := [9];
  f.open := s;
  exec_$log_bool(is_open(addr(f), 9));
  f.open := [];
  exec_$log_bool(is_open(addr(f), 9));
  exec_$log_l(f.max + f.last);
end;
