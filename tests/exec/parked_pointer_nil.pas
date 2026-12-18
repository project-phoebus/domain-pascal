{ Execution test (codegen-patterns 12.2, "Pointers in data registers"; bead
  domain-pascal-pwwx): pointers held in data registers for want of address
  registers, compared with nil.  SR10.2 /lib/gprlib
  gsr_$$open_virtual_device 0x4A41C `tst.l D5; beq.s', no copy to an
  address register.
  - `= nil' and `<> nil', the pointer nil and not;
  - the pointer used after the test, and not used.

  call: PARKED_POINTER_NIL_$RUN
  expect:
    11 0 1
    -1 7 0
}
module parked_pointer_nil;

type
  rec_ptr_t = ^rec_t;
  rec_t = record
    a, b, c, d: integer32;
  end;
  proc_t = record
    p, q, r: rec_ptr_t;
  end;

var
  calls: integer;

procedure g(in n: integer);
begin
  calls := calls + n;
end;

procedure f(in out x: proc_t; in n: integer; in m: integer;
            in out t: rec_t; in out u: rec_t; out st: integer32);
var
  mgr, v: rec_ptr_t;
begin
  mgr := x.p;
  v := x.q;
  st := 0;
  g(m);
  t.a := u.b; t.b := u.c; u.d := t.c; v^.a := t.a; v^.b := u.a;
  x.r := nil;
  if mgr <> nil then mgr^.d := mgr^.d + n;
  t.a := u.b; t.b := u.c; u.d := t.c; v^.a := t.b; v^.b := u.b;
  if st <> 0 then st := 1;
  g(n);
  t.b := u.b; t.c := u.c; u.a := t.c; v^.a := t.c; v^.b := u.c;
  if st <> 0 then st := 2;
  if mgr = nil then v^.c := 7;
  if mgr = nil then st := -1;
end;

procedure parked_pointer_nil_$run;
var
  x: proc_t;
  r, v, t, u: rec_t;
  st: integer32;

  procedure clear(out z: rec_t);
  begin
    z.a := 1; z.b := 2; z.c := 0; z.d := 10;
  end;

begin
  calls := 0;
  clear(r); clear(v); clear(t); clear(u);
  x.q := addr(v);
  x.p := addr(r);
  f(x, 1, 2, t, u, st);
  writeln(r.d:1, ' ', v.c:1, ' ', ord((st = 0) and (calls = 3)):1);
  x.p := nil;
  f(x, 1, 2, t, u, st);
  writeln(st:1, ' ', v.c:1, ' ', ord(r.d <> 11):1);
end;
