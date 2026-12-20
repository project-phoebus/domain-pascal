{ Execution test (docs/register-model.md, part C; bead domain-pascal-e5akw):
  a by-address parameter kept in its slot because `addr' takes its
  address, read again after calls and stores.

  call: AB_$RUN l:5 -> l
  call: AB_$RUN l:-1 -> l
  dpc: --compiler-revision=8.89
  expect:
    mark 7
    mark 8
    => 23
    mark 1
    mark 2
    => 5
}
module addr_byref_rev889;
%include 'exec.ins.pas';
type
  r_t = record
    a: integer32;
    b: integer32;
  end;
  i_p = ^integer32;

procedure bump(p: univ_ptr); options(val_param); internal;
var
  q: i_p;
begin
  q := p;
  q^ := q^ + 1;
end;

procedure work(var r: r_t); options(val_param); internal;
begin
  bump(addr(r.a));
  r.b := r.a;
  bump(addr(r.b));
  exec_$mark(r.a);
  exec_$mark(r.b);
end;

function ab_$run(n: integer32): integer32; options(val_param);
var
  r: r_t;
begin
  r.a := n + 1;
  r.b := 0;
  work(r);
  ab_$run := r.a + 2 * r.b;
end;
