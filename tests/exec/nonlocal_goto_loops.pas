{ Execution test (bead domain-pascal-99o5m): a nested routine jumps to a
  label inside a `while' and inside a `repeat' (/usr/apollo/bin/systype
  0x81F8 to 0x89DA).  What the loop and the code after it read is in the
  frame, for no register is kept: locals, a parameter, an array stepped
  by the loop's index, a `with'.
  warns: best effort (not byte-identical): a non-local `goto`

  call: NLGL_$RUN w:4
  expect:
    1
    -2
    3
    -4
    10
    6
    2
    4
    30
    33
}
module nlgl;
%include 'exec.ins.pas';

type
  rec_t = record n, m: integer; end;
  arr_t = array[1..8] of integer32;
var
  a: arr_t;
  r: rec_t;
  depth: integer;

procedure clobber(v: integer32); options(val_param);
begin
  a[8] := v * 3;
  exec_$clobber;
end;

procedure in_while(n: integer); options(val_param);
label 9;
var
  i: integer;
  sum: integer32;
  bad: boolean;

  procedure check(k: integer);
  begin
    clobber(k);
    if not odd(k) then begin
      bad := true;
      goto 9;
    end;
  end;

begin
  i := 0;
  sum := 0;
  while i < n do begin
    i := i + 1;
    bad := false;
    check(i);
    a[i] := i;
  9:
    if bad then a[i] := -i;
    sum := sum + i;
  end;
  for i := 1 to n do exec_$logv_l(a[i]);
  exec_$logv_l(sum);
end;

procedure in_repeat(n: integer; out left: integer); options(val_param);
label 7;
var
  k, hits: integer;

  procedure leave;
  begin
    clobber(k);
    if k < 3 then goto 7;
    hits := hits + 1;
  end;

begin
  k := 0;
  hits := 0;
  left := n + 2;
  with r do begin
    n := 0;
    repeat
      k := k + 1;
      leave;
      m := 30;
    7:
      n := n + 1;
    until k >= 4;
  end;
  exec_$logv_l(left);
  exec_$logv_l(hits);
end;

procedure nlgl_$run(n: integer); options(val_param);
var
  left: integer;
begin
  in_while(n);
  in_repeat(n, left);
  exec_$logv_l(r.n);
  exec_$logv_l(r.m);
  exec_$logv_l(r.m + left - 3);
end;
