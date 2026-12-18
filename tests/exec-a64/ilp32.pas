{ aarch64 execution test of 4-byte pointers (aarch64_be-apollo-domainos
  only; docs/aarch64.md, bead domain-pascal-xfqa).  The size of a pointer
  and of records that hold one; an initialised pointer beside a longword
  (a `.word', not 8 bytes); a pointer stored without touching its
  neighbours; an address formed by arithmetic whose 64-bit register has
  bits above bit 31 (a shift, and a C function's result with junk there),
  used directly, without a store that would drop them; a pointer argument
  on the stack to C, which reads 8 bytes; by-address, hidden-result and
  stack arguments together; a routine pointer; a variable two levels up
  (the 4-byte static link slot).

  call: IL_$RUN
  expect:
    4
    10
    77
    1234
    -1
    5678
    -2
    5678
    5678
    5678
    5678
    5678
    5680
    45
    5678
    5700
    5730
    true
}
module il;
%include 'exec.ins.pas';

type
  lp_t = ^integer32;
  mix_t = record a: integer; p: lp_t; v: integer32; end;
  trip_t = record before: integer32; p: lp_t; after: integer32; end;
  big_t = record a, b, c, d, e: integer32; end;
  fn_t = ^function (n: integer32): integer32; options(val_param);

var
  target: static integer32 := 77;
  init: static record p: lp_t; v: integer32; end := [p := addr(target), v := 1234];

function exec_$ninth_p(a, b, c, d, e, f, g, h: integer32; p: lp_t): integer32;
  options(val_param); extern;

function add2(n: integer32): integer32; options(val_param);
begin
  add2 := n + 2;
end;

function mixed(var a: integer32; b, c, d, e, f, g, h: integer32; var i: integer32;
               p: lp_t): big_t;
var r: big_t;
begin
  r.a := a + b + c + d + e + f + g + h;
  r.b := i;
  r.c := p^;
  r.d := 0;
  r.e := 0;
  mixed := r;
end;

procedure outer(p: lp_t); options(val_param);
var
  q: lp_t;

  procedure middle;

    procedure inner(n: integer32); options(val_param);
    begin
      q^ := q^ + n;
      if n > 20 then return;
      exec_$logv_l(p^);
      inner(n + 10);
    end;

  begin
    inner(20);
    exec_$logv_l(q^);
  end;

begin
  q := p;
  q^ := 5680;
  middle;
end;

procedure il_$run;
var
  t: trip_t;
  l, a, nine: integer32;
  f: fn_t;
  r: big_t;
begin
  exec_$logv_l(sizeof(lp_t));
  exec_$logv_l(sizeof(mix_t));
  exec_$logv_l(init.p^);
  exec_$logv_l(init.v);
  t.before := -1;
  t.after := -2;
  l := 5678;
  t.p := addr(l);
  exec_$logv_l(t.before);
  exec_$logv_l(t.p^);
  exec_$logv_l(t.after);
  a := integer32(addr(l));
  exec_$logv_l(lp_t(lshft(rshft(a, 2) ! 16#40000000, 2))^);
  exec_$logv_l(lp_t(exec_$id_l(a))^);
  exec_$logv_l(lp_t(exec_$id_p(addr(l)))^);
  exec_$logv_l(exec_$ninth_p(1, 2, 3, 4, 5, 6, 7, 8, addr(l)));
  exec_$logv_l(exec_$ninth_p(1, 2, 3, 4, 5, 6, 7, 8, lp_t(lshft(rshft(a, 2) ! 16#40000000, 2))));
  f := addr(add2);
  exec_$logv_l(f^(l));
  nine := 9;
  a := 1;
  r := mixed(a, 2, 3, 4, 5, 6, 7, 8, nine, addr(l));
  exec_$logv_l(r.a + r.b);
  exec_$logv_l(r.c);
  outer(addr(l));
  exec_$log_bool(t.p = addr(l));
end;
