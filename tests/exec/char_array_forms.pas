{ Execution test (bead domain-pascal-6t2v): forms of SR10.2 /com/bind and
  /com/bind_sr9.7 that dpc refused before.
  - Ordering two arrays of `char' of one length (ref Table 4-1, p. 4-2):
    the first differing character decides, unsigned (`cmpm.b' loop,
    then bls/bhi/bcs/bcc; bind_sr9.7 quick_name), as a branch and as a
    value; chr(200) sorts after 'z'.
  - A 1024-character array against a string constant, padded (`move.w
    #255' count, `cmpm.l'; bind's -ALIGN `typ = 'LONG'').
  - addr() of a string constant passed as a pointer (bind's add_maker(m,
    addr(unknown_maker), 11), `pea' of the constant).
  Best effort, no kernel site.

  call: CHAR_ARRAY_FORMS_$RUN w:0
  expect:
    1
    0
    1
    0
    1
    1
    0
    0
    1
    0
    true
    false
    1
    0
    1
    unknown
}
module char_array_forms;
%include 'exec.ins.pas';

const
  unknown_name = 'unknown';
type
  name_t = array [1..8] of char;
  long_t = array [1..1024] of char;
  name_ptr_t = ^name_t;
var
  a, b: name_t;
  typ: long_t;
  i: integer;

procedure logb(x: boolean);
var
  v: integer32;
begin
  if x then v := 1 else v := 0;
  exec_$log_l(v);
end;

procedure show(p: name_ptr_t; n: integer);
var
  k: integer;
begin
  for k := 1 to n do write(p^[k]);
  writeln;
end;

procedure char_array_forms_$run(n: integer); options(val_param);
var
  t: boolean;
begin
  a := 'abc     ';
  b := 'abd     ';
  if a < b then logb(true) else logb(false);
  if a > b then logb(true) else logb(false);
  if a <= b then logb(true) else logb(false);
  if a >= b then logb(true) else logb(false);
  b := a;
  if a <= b then logb(true) else logb(false);
  if a >= b then logb(true) else logb(false);
  if a < b then logb(true) else logb(false);
  if a > b then logb(true) else logb(false);
  b[1] := chr(200);
  if a < b then logb(true) else logb(false);
  if a > b then logb(true) else logb(false);
  t := a < b;
  exec_$log_bool(t);
  t := a >= b;
  exec_$log_bool(t);
  for i := 1 to 1024 do typ[i] := ' ';
  typ[1] := 'L'; typ[2] := 'O'; typ[3] := 'N'; typ[4] := 'G';
  if typ = 'LONG' then logb(true) else logb(false);
  if typ = 'QUAD' then logb(true) else logb(false);
  typ[1024] := 'x';
  if typ <> 'LONG' then logb(true) else logb(false);
  show(addr(unknown_name), 7);
end;
