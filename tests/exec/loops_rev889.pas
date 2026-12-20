{ Execution test (beads domain-pascal-bsw02, domain-pascal-kyr9w,
  domain-pascal-7ocwt): Rev 8.89's loops over arrays through a pointer, the
  scaled index stepped: word, unsigned word (from 40000: the index not sign
  extended) and longword indices, constant and run-time lower bounds, from
  a negative bound, downwards, with a `with' over the element; and a small
  constant set as a chain of compares, as a condition and as a value.

  call: LOOPS_$RUN
  dpc: --compiler-revision=8.89
  expect:
    100
    50
    46
    2611
    2611
    1234
    4321
    350
    10
    27
    0
    6
    1
    0
}
module loops_rev889;
%include 'exec.ins.pas';
%if _ISP__M68K %then
type
  addr_t = integer32;
%else
%include 'ptrint.ins.pas';
type
  addr_t = PtrInt;
%endif

type
  word = 0..65535;
  cell = record a, b: integer; end;
  cellp = ^cell;
  elem = record x, k: integer; l: integer32; y: integer32; end;
  tab = record
    n: integer;
    un: word;
    p: array [1..4] of cellp;
    e: array [1..4] of elem;
    s: array [-2..2] of integer32;
  end;
  tabp = ^tab;
  far = array [0..65535] of integer32;
  farp = ^far;
  kind = 0..255;
var
  t: static tab;
  c: static array [1..4] of cell;
  f: static array [0..3] of integer32;

function words(b: tabp): integer32; options(val_param); internal;
var k: integer; r: integer32;
begin
  r := 0;
  for k := 1 to b^.n do r := r + b^.p[k]^.a;
  words := r;
end;

function unsigned(b: tabp; lo: word): integer32; options(val_param); internal;
var k: word; r: integer32;
begin
  r := 0;
  for k := lo to b^.un do r := r + b^.p[k]^.a;
  unsigned := r;
end;

function farsum(b: farp; lo, hi: word): integer32; options(val_param); internal;
var k: word; r: integer32;
begin
  r := 0;
  for k := lo to hi do r := r + b^[k];
  farsum := r;
end;

function longs(b: tabp; lo, hi: integer32): integer32; options(val_param); internal;
var k: integer32; r: integer32;
begin
  r := 0;
  for k := lo to hi do r := r * 10 + b^.e[k].k + b^.e[k].l;
  longs := r;
end;

function withs(b: tabp; lo, hi: integer32): integer32; options(val_param); internal;
var k: integer32; r: integer32;
begin
  r := 0;
  for k := lo to hi do
    with b^.e[k]: q do r := r * 10 + q.k + q.l;
  withs := r;
end;

function up(b: tabp): integer32; options(val_param); internal;
var k: integer; r: integer32;
begin
  r := 0;
  for k := 1 to 4 do r := r * 10 + b^.e[k].x;
  up := r;
end;

function down(b: tabp; hi: integer): integer32; options(val_param); internal;
var k: integer; r: integer32;
begin
  r := 0;
  for k := hi downto 1 do r := r * 10 + b^.e[k].x;
  down := r;
end;

function below(b: tabp; lo: integer): integer32; options(val_param); internal;
var k: integer; r: integer32;
begin
  r := 0;
  for k := lo to 1 do r := r * 5 + b^.s[k];
  below := r;
end;

function after(b: tabp; v: integer): integer32; options(val_param); internal;
var k: integer;
begin
  after := 0;
  for k := 1 to b^.n do
    if b^.p[k]^.b = v then begin
      after := k * b^.p[k]^.b;
      return;
    end;
end;

function chain(k: kind): integer; options(val_param); internal;
begin
  if k in [131, 127, 130, 234] then
    chain := 1
  else if k in [40, 41] then
    chain := 2
  else
    chain := 0;
end;

function member(k: kind): boolean; options(val_param); internal;
begin
  member := k in [75, 144, 161];
end;

procedure loops_$run;
var
  i: integer;
  q: farp;
begin
  t.n := 4;
  t.un := 3;
  for i := 1 to 4 do begin
    t.p[i] := addr(c[i]);
    c[i].a := i * 10;
    c[i].b := i + 1;
    t.e[i].x := i;
    t.e[i].k := i;
    t.e[i].l := 1;
    f[i - 1] := i * 3 + 4;
  end;
  for i := -2 to 2 do t.s[i] := i + 4;
  exec_$logv_l(words(addr(t)));
  exec_$logv_l(unsigned(addr(t), 2));
  q := farp(addr_t(addr(f)) - 160000);
  exec_$logv_l(farsum(q, 40000, 40003));
  exec_$logv_l(longs(addr(t), 1, 4) + 266);
  exec_$logv_l(withs(addr(t), 1, 4) + 266);
  exec_$logv_l(up(addr(t)));
  exec_$logv_l(down(addr(t), 4));
  exec_$logv_l(below(addr(t), -2));
  exec_$logv_l(after(addr(t), 5) div 2);
  exec_$logv_l(words(addr(t)) - 73);
  exec_$logv_l(after(addr(t), 9));
  exec_$logv_l(chain(131) + chain(127) + chain(130) + chain(234) + chain(40) + chain(42) + chain(128));
  exec_$logv_l(ord(member(144)) + ord(member(145)));
  exec_$logv_l(ord(member(0)));
end;
