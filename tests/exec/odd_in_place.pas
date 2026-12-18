{ Execution test (/lib/gprlib gaps 144 and 142, beads domain-pascal-c0pb,
  domain-pascal-4pgw, domain-pascal-r9sv): `odd` of a word and a longword in
  memory, tested on their last byte (`btst #0,(1,An)`, `(3,An)`) under
  8.7(127), of an enclosing routine's word (loaded), for even and odd
  values whose other bytes are odd; and constants of one size and several
  types passed by address, which share a cell.

  call: OP_$RUN
  dpc: --compiler-revision=8.7.127
  expect:
    1
    0
    1
    0
    1
    0
    1
    1
    1
    0
}
module odd_in_place;
%include 'exec.ins.pas';
type
  small_t = 0..3;
  color_t = (red, green, blue);
  flags_t = set of 0..15;

procedure word(in w: integer);
begin
  if odd(w) then exec_$log_l(1) else exec_$log_l(0);
end;

procedure long(in l: integer32);
begin
  if not odd(l) then exec_$log_l(0) else exec_$log_l(1);
end;

procedure outer(in w: integer);
var
  n: integer;

  procedure inner;
  begin
    if odd(n) then exec_$log_l(1) else exec_$log_l(0);
  end;

begin
  n := w;
  inner;
  n := n + 1;
  inner;
end;

procedure by_small(in s: small_t);
begin
  exec_$log_l(s);
end;

procedure by_color(in c: color_t);
begin
  exec_$log_l(ord(c));
end;

procedure by_flags(in f: flags_t);
begin
  if 0 in f then exec_$log_l(1) else exec_$log_l(0);
  if 8 in f then exec_$log_l(1) else exec_$log_l(0);
end;

procedure op_$run;
begin
  word(16#101);
  word(16#100);
  long(16#1010001);
  long(16#1010100);
  outer(5);
  by_small(1);
  by_color(green);
  by_flags([0]);
end;
