{ Execution test (bead domain-pascal-8aokt; Reported by
  domain-fortran): a character array assigned to
  a varying string, its length the array's, a null after it, the characters
  beyond kept ("varying := array of char", ref p. 4-206; "Unassigned
  elements maintain their old values", p. 4-204).

  call: VARYING_ARRAY_$RUN w:3
  expect:
    300
    300
    98
    0
    5
    101
    0
    122
    5
    4
    99
    0 }
module varying_array;
%include 'exec.ins.pas';

type
  s300 = varying [300] of char;
  s8 = varying [8] of char;
  five = array [1..5] of char;

var
  big: array [1..300] of char;
  v: s300;
  t: array [1..4] of five;

procedure varying_array_$run(k: integer); options(val_param);
var
  s: s8;
  i, n: integer;
  p: ^s8;
begin
  for i := 1 to 300 do big[i] := 'b';
  v := big;
  n := 0;
  for i := 1 to 300 do if v.body[i] = 'b' then n := n + 1;
  exec_$log_l(v.length);
  exec_$log_l(n);
  exec_$log_l(ord(v.body[300]));
  i := 301;
  exec_$log_l(ord(v.body[i]));
  for i := 1 to 8 do s.body[i] := 'z';
  t[k] := 'abcde';
  s := t[k];
  exec_$log_l(s.length);
  exec_$log_l(ord(s.body[5]));
  exec_$log_l(ord(s.body[6]));
  exec_$log_l(ord(s.body[8]));
  p := addr(s);
  p^ := t[k];
  exec_$log_l(p^.length);
  p^ := 'wxyz';
  v := p^;
  exec_$log_l(v.length);
  t[1] := 'abc';
  v := t[1];
  exec_$log_l(ord(v.body[3]));
  exec_$log_l(ord(v.body[6]));
end;
