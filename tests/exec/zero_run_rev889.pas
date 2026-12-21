{ Execution test (bead domain-pascal-01i9j; golden stores/zero_run_rev889):
  under Rev 8.89 a run of zero stores is cleared as a block; the fields
  below and above it keep their values.

  call: ZRUN_$RUN
  dpc: --compiler-revision=8.89
  expect:
    9
    0
    0
    0
    0
    8
}
module zrun;
%include 'exec.ins.pas';
type
  r_t = record
    a, b, c, d: integer32;
    w, x: integer;
  end;
  r_ptr_t = ^r_t;
var
  r: r_t;

procedure clear(p: r_ptr_t); options(val_param);
begin
  p^.b := 0;
  p^.c := 0;
  p^.d := 0;
  p^.w := 0;
end;

procedure zrun_$run;
begin
  r.a := 9; r.b := 9; r.c := 9; r.d := 9; r.w := 9; r.x := 8;
  clear(addr(r));
  exec_$log_l(r.a);
  exec_$log_l(r.b);
  exec_$log_l(r.c);
  exec_$log_l(r.d);
  exec_$log_w(r.w);
  exec_$log_w(r.x);
end;
