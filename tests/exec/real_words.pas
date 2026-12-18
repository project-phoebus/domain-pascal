{ Execution test (codegen-patterns 8.9; beads domain-pascal-untr,
  domain-pascal-77nh, domain-pascal-dbg3; ../source /lib/gprlib gaps 152,
  88 and 153): words and bytes converted to a single and to a double
  (`sflt16_v`, `dflt16_v`, pushed as words), computed words beyond 16
  bits, a 0..65535 above 32767, a
  shifted 1, a double variable on the left of a computed operand
  (`drsub_a`, `drdiv_a`), a double less a constant, and a single compared
  with a constant on either side.
  call: RW_$RUN
  warns: best effort (not byte-identical)
  expect:
    -300
    -299
    40000
    40001
    200
    4096
    -59700
    -60400
    25
    92
    -100007
    16
    true
    false
    true
}
module rw;
%include 'exec.ins.pas';
type
  word_t = 0..65535;
  byte_t = [byte] 0..255;

procedure words(in n: integer; in u: word_t; in b: byte_t; in k: integer);
var
  s: real;
  d: double;
begin
  s := n;
  exec_$log_l(round(s));
  d := n;
  d := d + 1.0;
  exec_$log_l(round(d));
  s := u;
  exec_$log_l(round(s));
  d := u;
  d := d + 1.0;
  exec_$log_l(round(d));
  s := b;
  exec_$log_l(round(s));
  s := lshft(1, k);
  exec_$log_l(round(s));
  s := n * 200 - n;
  exec_$log_l(round(s));
  d := (n - 2) * 200;
  exec_$log_l(round(d));
end;

procedure doubles(in x: double; in n: integer; in m: integer32);
var
  d: double;
begin
  d := x / n;
  exec_$log_l(round(d));
  d := x - n * m;
  exec_$log_l(round(d));
  d := x - 100107.0;
  exec_$log_l(round(d));
  d := x * 0.04 * n;
  exec_$log_l(round(d));
end;

procedure compares(in x: real);
begin
  exec_$log_bool(x > 32767.0);
  exec_$log_bool(40000.5 < x);
  exec_$log_bool(x <= 40000.5);
end;

procedure rw_$run;
var
  d: double;
  r: real;
begin
  words(-300, 40000, 200, 12);
  d := 100.0;
  doubles(d, 4, 2);
  r := 40000.5;
  compares(r);
end;
