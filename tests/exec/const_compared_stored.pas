{ Execution test (codegen-patterns 7.1, "A constant compared with, then
  stored"; bead domain-pascal-v78r): clamps of signed and unsigned words,
  longwords, bytes and array elements in memory, an equality storing
  another variable, with an `else` part, and a first store of another
  width.
  call: CS_$RUN
  expect:
    25
    -7
    40000
    12
    1114112
    200
    2
    3
    9
    9
}
module cs;
%include 'exec.ins.pas';
type
  word_t = 0..65535;
  byte_t = [byte] 0..255;
  r_t = record
    a, b: integer;
    u, v: word_t;
    c, d: integer32;
    p, q: byte_t;
    e: array[1..4] of integer;
  end;
var
  g: r_t;

procedure clamp(in out r: r_t; in i: integer);
begin
  if r.a > 25 then r.a := 25;
  if r.b < -7 then r.b := -7;
  if r.u > 40000 then r.u := 40000;
  if r.v < 12 then r.v := 12;
  if r.c = 16#110000 then r.d := 16#110000;
  if r.p >= 200 then r.p := 200;
  if r.e[i] = 2 then r.e[1] := 2 else r.e[1] := 5;
  if r.e[i] = 4 then r.e[2] := 4 else r.e[2] := 3;
  if r.e[i + 1] <> 9 then begin
    r.e[i + 1] := 9;
    r.d := r.d + 0;
    r.c := 9;
  end;
end;

procedure cs_$run;
begin
  g.a := 300;
  g.b := -300;
  g.u := 65000;
  g.v := 3;
  g.c := 16#110000;
  g.d := 1;
  g.p := 255;
  g.e[3] := 2;
  g.e[4] := 7;
  clamp(g, 3);
  exec_$log_w(g.a);
  exec_$log_w(g.b);
  exec_$log_l(g.u);
  exec_$log_w(g.v);
  exec_$log_l(g.d);
  exec_$log_w(g.p);
  exec_$log_w(g.e[1]);
  exec_$log_w(g.e[2]);
  exec_$log_w(g.e[4]);
  exec_$log_l(g.c);
end;
