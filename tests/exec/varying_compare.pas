{ Execution test (bead domain-pascal-u51r): variable-length strings
  compared ("Comparing Variable-Length Strings", p. 4-207: by their
  current lengths, the shorter as if padded with spaces), through the run
  time's pas_$str_compare, as DOMAIN C 6.9's
  assert_is_an_fpx_command_instr (cc.m68k 0x0BBE96) does.
  - the six relations, of two maximums; with constants on either side, a
    character and the empty string;
  - trailing blanks equal; characters unsigned;
  - `substr' of an array and of a varying string; in `and then', `while'
    and `not'.
  Best effort, no kernel site.

  call: VARYING_COMPARE_$RUN w:10
  expect:
    1 =......   <= >=
    2 <......  <> <= <
    3 >......  <> >= >
    4 =......   <= >=
    5 >......  <> >= >
    yes 1
    yes 2
    yes 3
    yes 4
    no 5
    yes 6
    yes 7
    yes 8
    count 4
}
module varying_compare;
%include 'exec.ins.pas';

type
  long_t = varying [40] of char;
  short_t = varying [10] of char;
var
  a: long_t;
  b: short_t;
  chars: array [1..20] of char;

procedure rels(in n: integer; in want: char);
begin
  write(n:1, ' ', want, '...... ');
  if a = b then write(' ');
  if a <> b then write(' <>');
  if a <= b then write(' <=');
  if a >= b then write(' >=');
  if a < b then write(' <');
  if a > b then write(' >');
  writeln;
end;

procedure test(in n: integer; in ok: boolean);
begin
  if ok then writeln('yes ', n:1) else writeln('no ', n:1);
end;

procedure varying_compare_$run(n: integer); options(val_param);
var
  k: integer;
begin
  a := 'abc'; b := 'abc'; rels(1, '=');
  a := 'abc'; b := 'abd'; rels(2, '<');
  a := 'abcx'; b := 'abc'; rels(3, '>');
  a := 'abc   '; b := 'abc'; rels(4, '=');
  a := 'abc'; b := 'abc'; b.body[3] := chr(1); a.body[3] := chr(200); rels(5, '>');
  chars := 'CommandCIRx';
  test(1, substr(chars, 1, n) = 'CommandCIR');
  a := 'x';
  test(2, a = 'x');
  test(3, 'w' < a);
  a.length := 0;
  test(4, a = '');
  a := 'CommandCIR';
  test(5, not (a = 'CommandCIR'));
  test(6, (n > 0) and then (substr(a, 8, 3) = 'CIR'));
  b := 'mm';
  test(7, b = substr(a, 3, 2));
  test(8, 'Cz' >= a);
  k := 0;
  b.length := 0;
  while b <> 'aaaa' do begin
    append(b, 'a');
    k := k + 1;
  end;
  writeln('count ', k:1);
end;
