{ Execution test: arrays reached by the index of `while' and `repeat' loops,
  which a pointer steps through (codegen-patterns 7.4, "Pointers stepped in
  `while' and `repeat' loops"; bead domain-pascal-j8pw): the index stepped
  last, first, in the middle and downwards, by 2; left by `exit' and
  `return'; `next' before the step; read after the loop; bytes; 16-byte
  records; the array's pointer changed in the loop; a loop in a loop.

  call: WS_$T w:5
  expect:
    15
    6
    28
    5
    54321
    3
    14
    104
    8
    210
    4
    3
    7
    66
    4
}
module while_steps;
%include 'exec.ins.pas';

type
  words_t = array[1..8] of integer32;
  wp_t = ^words_t;
  text_t = array[1..8] of char;
  rec_t = record a, b: integer32; c: integer; d, e, f: integer; end;
  recs_t = array[0..7] of rec_t;

var
  w, v: words_t;
  t: text_t;
  r: recs_t;

procedure last(p: wp_t; n: integer); options(val_param, internal);
var i: integer; sum: integer32;
begin
  i := 1; sum := 0;
  while n > 0 do begin
    sum := sum + p^[i];
    n := n - 1;
    i := i + 1;
  end;
  exec_$log_l(sum);
  exec_$log_l(i);
end;

procedure first(p: wp_t; n: integer); options(val_param, internal);
var i: integer; sum: integer32;
begin
  i := 0; sum := 0;
  repeat
    i := i + 1;
    if i > n then exit;
    if p^[i] = 3 then next;
    sum := sum + p^[i] * 10;
    if sum > 25 then begin
      { not in the loop: it leaves it }
      exec_$log_l(sum + p^[i] - 4);
      sum := p^[i + 1] + p^[i];
      exit;
    end;
  until false;
  exec_$log_l(sum);
end;

procedure down(p: wp_t; n: integer); options(val_param, internal);
var i: integer; sum: integer32;
begin
  i := n; sum := 0;
  while i > 0 do begin
    sum := sum * 10 + p^[i];
    i := i - 1;
  end;
  exec_$log_l(sum);
end;

procedure twos(p, q: wp_t); options(val_param, internal);
var i, k: integer;
begin
  i := 1; k := 0;
  while p^[i] < 5 do begin
    q^[i] := p^[i] + p^[i + 1];
    i := i + 2;
    k := k + 1;
    q^[i + 1] := k * 7;
  end;
  exec_$log_l(q^[1]);
  exec_$log_l(q^[6]);
end;

procedure bytes; options(internal);
var n: integer; c: char;
begin
  n := 0;
  repeat
    c := t[n + 1];
    n := n + 1;
  until c = 'h';
  exec_$log_w(ord(c));
  exec_$log_w(n);
end;

procedure recs; options(internal);
var i: integer; sum: integer32;
begin
  i := 2; sum := 0;
  while r[i].c <> 0 do begin
    with r[i] do begin
      sum := sum + a * 10 + b;
      f := i;
    end;
    i := i + 1;
  end;
  exec_$log_l(sum);
  exec_$log_w(r[4].f);
end;

{ The array's pointer is another one from the second pass on. }
procedure moving(p: wp_t); options(val_param, internal);
var i: integer; sum: integer32;
begin
  i := 1; sum := 0;
  while i < 4 do begin
    sum := sum + p^[i];
    p := addr(v);
    i := i + 1;
  end;
  if sum = 1 + v[2] + v[3] then exec_$log_l(3) else exec_$log_l(sum);
end;

function find(p: wp_t; x: integer32): integer; options(val_param, internal);
var i: integer;
begin
  i := 1;
  while true do begin
    if p^[i] = x then begin
      find := i;
      return;
    end;
    i := i + 1;
  end;
end;

procedure nested; options(internal);
var i, j: integer; sum: integer32;
begin
  i := 1; sum := 0;
  while i <= 3 do begin
    j := 1;
    while j <= 3 do begin
      sum := sum + w[i] * w[j];
      if j = 3 then sum := sum + v[i] - v[i];
      j := j + 1;
    end;
    sum := sum + 10;
    i := i + 1;
  end;
  exec_$log_l(sum);
end;

procedure ws_$t(n: integer); options(val_param);
var k: integer;
begin
  for k := 1 to 8 do begin
    w[k] := k;
    v[k] := 100 * k;
    t[k] := chr(ord('a') + k - 1);
  end;
  for k := 0 to 7 do begin
    r[k].a := k; r[k].b := 5 * k; r[k].c := 6 - k; r[k].f := 0;
  end;
  last(addr(w), n);
  first(addr(w), n);
  down(addr(w), n);
  twos(addr(w), addr(v));
  bytes;
  recs;
  v[2] := 200; v[3] := 300;
  moving(addr(w));
  exec_$log_w(find(addr(w), 7));
  nested;
  exec_$log_w(find(addr(w), 4));
end;
