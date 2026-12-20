{ Execution test (bead domain-pascal-2gdjs; golden
  stores/literal_run_rev889): under Rev 8.89 a run of constant stores
  through a pointer is copied from a literal block; the fields read back.

  call: LRUN_$RUN
  dpc: --compiler-revision=8.89
  expect:
    0
    0
    1
    31
    31
    0
    7
}
module lrun;
%include 'exec.ins.pas';
type
  r_t = record
    a, b, c: integer32;
    d, e: integer;
    f, g: integer32;
  end;
  r_ptr_t = ^r_t;
var
  r: r_t;

procedure fill(p: r_ptr_t); options(val_param);
begin
  p^.a := 0;
  p^.b := 0;
  p^.c := 1;
  p^.d := 31;
  p^.e := 31;
  p^.f := 0;
end;

procedure lrun_$run;
begin
  r.a := 9; r.b := 9; r.c := 9; r.d := 9; r.e := 9; r.f := 9;
  r.g := 7;
  fill(addr(r));
  exec_$log_l(r.a);
  exec_$log_l(r.b);
  exec_$log_l(r.c);
  exec_$log_w(r.d);
  exec_$log_w(r.e);
  exec_$log_l(r.f);
  exec_$log_l(r.g);
end;
