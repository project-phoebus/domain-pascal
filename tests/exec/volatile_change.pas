{ Execution test: changes of a volatile object by a sum, a difference or
  bits of itself (ref 3.15.1).  In Domain/OS user code on aarch64 they are
  made by the counters of the kernel's page (bead domain-pascal-cnlb6;
  Reported by ../source, docs/sau31-native-user.md 3.2): the neighbours
  stay, a negative operand, one that reads the object, one narrower than
  the object, and a conversion that is not the object itself.

  call: ALL
  expect:
    1001
    -3
    506
    1
    65535
    12345
    12337
    48
    -49
    14
    6
    2
    1
    30
    7
    8
    1
    0
    3
    1
    15
    9
    11
    5
    6
    77
}
module volatile_change;
%include 'exec.ins.pas';
type
  r = [volatile] record
    l: integer32;
    n: integer;
    b: 0..255;
    c: char;
    s: set of 0..15;
    u: 0..65535;
  end;
  pk = [volatile] packed record
    a: boolean;
    m: 0..3;
    d: boolean;
    e: 0..15;
    w: 0..255;
  end;
  one = packed record
    x: 0..15;
    y: [volatile] 0..15;
    z: 0..255;
  end;
  rp = ^r;
  pp = ^pk;
  op = ^one;
var
  g: static r;
  h: static pk;
  o: static one;
  gl: static [volatile] integer32;
define all;

procedure whole(p: rp; k: integer; m: integer32); internal;
begin
  p^.l := p^.l + 1;
  exec_$log_l(p^.l);
  p^.n := p^.n - k;
  exec_$log_l(p^.n);
  p^.b := p^.b + 253;
  exec_$log_l(p^.b);
  exec_$log_l(ord(p^.c));
  p^.u := p^.u - 1;
  exec_$log_l(p^.u);
  p^.l := 12340 + p^.l + k - 1001;
  exec_$log_l(p^.l);
  p^.l := p^.l & (~8);
  exec_$log_l(p^.l);
  p^.l := p^.l & m;
  exec_$log_l(p^.l);
  p^.l := ~p^.l;
  exec_$log_l(p^.l);
  p^.s := p^.s + [1, 2, 3];
  exec_$log_l(integer(p^.s));
  p^.s := p^.s - [k - 2];
  exec_$log_l(integer(p^.s));
  p^.s := p^.s * [0, 1];
  exec_$log_l(integer(p^.s));
  p^.l := 257;
  p^.l := p^.l + p^.l - 513;
  exec_$log_l(p^.l);
  p^.n := 15;
  p^.n := p^.n + p^.n;
  exec_$log_l(p^.n);
end;

procedure fields(p: pp; q: op; k: integer); internal;
begin
  p^.w := 7;
  p^.e := 8;
  p^.a := true;
  exec_$log_l(p^.w);
  exec_$log_l(p^.e);
  exec_$log_l(ord(p^.a));
  exec_$log_l(ord(p^.d));
  p^.m := k;
  exec_$log_l(p^.m);
  p^.d := true;
  p^.m := 1;
  p^.a := false;
  exec_$log_l(p^.m);
  p^.e := p^.e + k + 4;
  exec_$log_l(p^.e);
  q^.x := 9;
  q^.y := 11;
  q^.z := 0;
  exec_$log_l(q^.x);
  exec_$log_l(q^.y);
  q^.y := k + 2;
  exec_$log_l(q^.y);
end;

procedure all;
begin
  g.l := 1000;
  g.n := 2;
  g.b := 253;
  g.c := chr(1);
  g.u := 0;
  g.s := [];
  whole(addr(g), 5, 50);
  fields(addr(h), addr(o), 3);
  gl := 5;
  gl := gl + 1;
  exec_$log_l(gl);
  gl := xor(gl, 75);
  exec_$log_l(gl);
end;
