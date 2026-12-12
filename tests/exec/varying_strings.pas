{ Execution test (bead domain-pascal-gttw): `substr' and `append' on
  varying strings ("Substr", p. 4-189; "Append", p. 4-21), and
  `varying := varying' of another maximum length (p. 4-205), as SR10.2
  /lib/swtlib login uses them:
  - `substr' of a character array (pas_$ctov, then pas_$substr, the
    copy by longwords after), of a varying string and of a constant;
  - `append' of string constants, a character constant and a varying
    string (pas_$append);
  - a varying string copied into one of another maximum: its length,
    characters and trailing null (p. 4-205).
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
}
module varying_strings;
%include 'exec.ins.pas';

type
  name_t = array [1..20] of char;
  vs80_t = varying [80] of char;
var
  s: vs80_t;
  t: varying [40] of char;
  u: varying [10] of char;
  name: name_t;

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
end;
