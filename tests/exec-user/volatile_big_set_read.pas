{ Execution test (bead domain-pascal-1g9ly): a volatile set of more than a
  longword read as a whole, in Domain/OS user code by plain loads: compared
  with the empty set, a constant and another set; copied; an operand of an
  intersection, a sum and a difference; made from two other sets.

  call: VOLATILE_BIG_SET_READ_$RUN w:200
  expect:
    true
    false
    false
    true
    true
    false
    true
    false
    true
    true
    true
    false
    true
    true
    false
    true
    false
    77
}
module volatile_big_set_read;
%include 'exec.ins.pas';
type
  set_t = set of 0..255;
  file_t = record
    max: integer32;
    data: [volatile] set_t;
    last: integer32;
  end;
  file_p = ^file_t;
var
  f, g: static file_t;

procedure compare(in p: file_p; in want: set_t);
begin
  exec_$log_bool(p^.data = []);
  exec_$log_bool(p^.data <> []);
  exec_$log_bool(p^.data = want);
end;

procedure some(in p: file_p; in want: set_t; out got: set_t);
begin
  got := want * p^.data;
end;

procedure volatile_big_set_read_$run(in n: integer); options(val_param);
var
  w, s: set_t;
begin
  f.last := 77;
  f.data := [];
  w := [3, n];
  compare(addr(f), w);
  f.data := f.data + [n];
  f.data := f.data + [3];
  exec_$log_bool(f.data <> []);
  exec_$log_bool(f.data = w);
  exec_$log_bool(f.data <> w);
  f.data := f.data + [100];
  some(addr(f), w, s);
  exec_$log_bool(s = w);
  exec_$log_bool(100 in s);
  s := f.data;
  exec_$log_bool(100 in s);
  s := f.data - w;
  exec_$log_bool(100 in s);
  s := f.data + [n - 1];
  exec_$log_bool((n - 1) in s);
  exec_$log_bool((n - 1) in f.data);
  g.data := f.data * w;
  exec_$log_bool(n in g.data);
  exec_$log_bool(g.data = w);
  exec_$log_bool(g.data = f.data);
  exec_$log_bool(3 in g.data);
  exec_$log_bool(100 in g.data);
  exec_$log_l(f.last);
end;
