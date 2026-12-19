{ Execution test (beads domain-pascal-g61g, domain-pascal-fqr7,
  domain-pascal-y7dk; ../source /lib/gprlib gaps 138, 139 and 143): an
  `integer` in memory as the subscript of an array of 16384 words, a
  member of type 0..31 added to and taken out of sets of 0..15 (in memory
  and held in a register), a 0..31 variable compared with a 0..65535
  one, and words of 0..32767 compared with sums, zero-extended (gap 96,
  bead domain-pascal-tyuj).
  call: WV_$RUN
  expect:
    77
    88
    10
    21
    5
    0
    3
    5
    12
}
module wv;
%include 'exec.ins.pas';
type
  coords_t = array[1..16384] of integer;
  coords_ptr_t = ^coords_t;
  set_t = set of 0..15;
  plane_t = 0..31;
  word_t = 0..65535;
  size_t = 0..32767;
  view_t = record case integer of 0: (s: set_t); 1: (w: integer); end;
var
  coords: coords_t;

function pick(var x: coords_t; in n: integer): integer;
begin
  pick := x[n];
end;

procedure move_members(in out planes, invert: set_t; in n: integer);
var
  plane: plane_t;
begin
  for plane := 0 to n do
    if plane in planes then begin
      invert := invert + [plane];
      planes := planes - [plane];
    end;
end;

function left(in planes: set_t; in n: integer): integer;
var
  s: set_t;
  plane: plane_t;
  v: view_t;
begin
  s := planes;
  for plane := 0 to n do s := s - [plane];
  v.s := s;
  left := v.w;
end;

function above(in highest: word_t): integer;
var
  plane: plane_t;
  n: integer;
begin
  n := 0;
  for plane := 0 to 7 do
    if plane >= highest then n := n + 1;
  above := n;
end;

function sums(in a, b: size_t; in n: integer): integer;
var
  r: integer;
begin
  r := 0;
  if a <> b + 1 then r := r + 1;
  if a <= n - 1 then r := r + 2;
  if b + a > n then r := r + 4;
  if n - 1 < a then r := r + 8;
  sums := r;
end;

procedure wv_$run;
var
  a, b: set_t;
  v: view_t;
begin
  coords[1] := 77;
  coords[16384] := 88;
  exec_$log_w(pick(coords, 1));
  exec_$log_w(pick(coords, 16384));
  a := [0, 1, 2, 3, 4];
  b := [];
  a := a - [0, 2, 4];
  v.s := a;
  exec_$log_w(v.w);
  a := [0, 2, 4, 9];
  move_members(a, b, 7);
  v.s := b;
  exec_$log_w(v.w);
  exec_$log_w(above(3));
  exec_$log_w(above(40000));
  exec_$log_w(left([0, 1, 12], -1) & 3);
  exec_$log_w(sums(32767, 32767, 32767) & 5);
  exec_$log_w(sums(5, 4, -32768) & 13);
end;
