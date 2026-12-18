{ Execution test (bead domain-pascal-0c29): `ptoc' ("Ptoc", p. 4-149) and
  `ctop' ("Ctop", p. 4-61), calls of the run time's pas_$ptoc and
  pas_$ctop, as DOMAIN C 6.9's addarg and preprocess make them (cc.m68k
  0x05A5CE, 0x05ACBA).
  - `ptoc' puts a null after the characters and keeps the length, also
    in a string of its maximum length;
  - `ctop' finds the length, also 0; through a pointer, a record's field
    and a `var' parameter.
  Best effort, no kernel site.

  call: PTOC_CTOP_$RUN w:3
  expect:
    3 0 100
    10 0
    5 [hello]
    0 []
    2 [ok]
    -7
    4 [well]
}
module ptoc_ctop;
%include 'exec.ins.pas';

type
  str_t = varying [10] of char;
  str_p = ^str_t;
var
  a: str_t;
  r: record before: integer; s: str_t; after: integer; end;

procedure show(in s: str_t);
var
  k: integer;
begin
  write(s.length:1, ' [');
  for k := 1 to s.length do write(s.body[k]);
  writeln(']');
end;

procedure cut(var s: str_t; in n: integer);
begin
  s.body[n + 1] := chr(0);
  ctop(s);
end;

procedure ptoc_ctop_$run(n: integer); options(val_param);
var
  p: str_p;
begin
  a := 'abcde';
  a.body[4] := 'd';
  a.length := n;
  ptoc(a);
  writeln(a.length:1, ' ', ord(a.body[4]):1, ' ', ord('d'):1);
  r.after := -7;
  r.s := '0123456789';
  ptoc(r.s);
  writeln(r.s.length:1, ' ', ord(r.s.body[10]) - ord('9'):1);
  a := 'hello';
  a.length := 9;
  ctop(a);
  show(a);
  a.body[1] := chr(0);
  ctop(a);
  show(a);
  p := addr(r.s);
  p^ := 'ok';
  p^.length := 7;
  ctop(p^);
  show(r.s);
  writeln(r.after:1);
  a := 'wellington';
  cut(a, n + 1);
  show(a);
end;
