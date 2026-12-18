{ Execution test (bead domain-pascal-gttw): `substr' and `append' on
  varying strings ("Substr", p. 4-189; "Append", p. 4-21), and
  `varying := varying' of another maximum length (p. 4-205), as SR10.2
  /lib/swtlib login uses them:
  - `substr' of a character array (pas_$ctov, then pas_$substr, the
    copy by longwords after), of a varying string and of a constant;
  - `append' of string constants, a character constant and a varying
    string (pas_$append);
  - a varying string copied into one of another maximum: its length,
    characters and trailing null (p. 4-205); into one of the same
    maximum (bead domain-pascal-4zaa), also empty, through a pointer, a
    record's field and an array's element, the neighbours left alone.
  Best effort, no kernel site.

  call: VARYING_STRINGS_$RUN w:3
  expect:
    [jane do]
    [jane do - x]
    [cde]
    [cdexyz!]
    [abcdefghij]
    [world]
    5
    0
    [world]
    []
    [abcdefghij]
    [abcdefghij]
    [xyz]
    -7
    -9
}
module varying_strings;
%include 'exec.ins.pas';

type
  name_t = array [1..20] of char;
  vs80_t = varying [80] of char;
  vs80_p = ^vs80_t;
var
  s: vs80_t;
  t: varying [40] of char;
  u: varying [10] of char;
  name: name_t;
  same: vs80_t;
  guard: record before: integer; v: vs80_t; after: integer; end;
  list: array [1..3] of varying [10] of char;

procedure copy_to(p: vs80_p; in v: vs80_t); options(val_param);
begin
  p^ := v;
end;

procedure show(in v: vs80_t);
var
  k: integer;
begin
  write('[');
  for k := 1 to v.length do write(v.body[k]);
  writeln(']');
end;

procedure varying_strings_$run(n: integer); options(val_param);
begin
  name := 'jane doe';
  s := substr(name, 1, 7);
  show(s);
  append(s, ' - ', 'x');
  show(s);
  t := 'abcdefghij';
  s := substr(t, 3, n);
  show(s);
  u := 'xyz';
  append(s, u, '!');
  show(s);
  s := t;
  show(s);
  t := substr('hello world', 7, 5);
  s := t;
  show(s);
  exec_$log_w(s.length);
  exec_$log_l(ord(s.body[s.length + 1]));
  same := s;
  show(same);
  s.length := 0;
  same := s;
  show(same);
  guard.before := -7;
  guard.after := -9;
  s := 'abcdefghij';
  guard.v := s;
  show(guard.v);
  copy_to(addr(same), guard.v);
  show(same);
  list[1] := 'a';
  list[2] := u;
  list[3] := list[2];
  t := list[3];
  s := t;
  show(s);
  exec_$log_w(guard.before);
  exec_$log_w(guard.after);
end;
