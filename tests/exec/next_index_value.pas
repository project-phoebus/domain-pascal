{ Execution test (gprlib gap 169, bead domain-pascal-rxq4; codegen-patterns
  7.4): `i + 1' or `i - 1' computed in the body of a `for' loop, which the
  loop's step reuses: word, longword and byte indices, up and down, with
  calls, `next', `exit', an `if' before or around it, nested loops that
  read the outer next value, several uses, and the index read after an
  `exit'.

  call: NX_$RUN
  warns: best effort (not byte-identical)
  expect:
    14
    6
    70009
    22
    12
    36
    5
    4
    199
}
module next_index_value;
%include 'exec.ins.pas';

function same(n: integer): integer; options(val_param);
begin
  same := n;
end;

procedure work(in n: integer; in m: integer32);
var
  i, j, t: integer;
  l: integer32;
  tl: integer32;
  c: 0..255;
begin
  t := 0;
  for i := 1 to n do t := t + same(i + 1);
  exec_$log_l(t);
  t := 0;
  for i := n downto 1 do begin
    if same(i - 1) > 2 then t := t + 100;
    t := t + same(i - 1);
    if t >= 100 then t := t - 100;
  end;
  exec_$log_l(t);
  tl := 0;
  for l := m to m + 2 do begin
    if l > m then next;
    tl := tl + l + 1 + same(8);
  end;
  exec_$log_l(tl);
  t := 0;
  for i := 1 to n do begin
    if i = 2 then next;
    t := t + same(i + 1);
    t := t + (i + 1);
  end;
  exec_$log_l(t);
  t := 0;
  for i := 1 to n do begin
    if odd(i) then t := t + same(i + 1);
    t := t + 1;
  end;
  exec_$log_l(t + 2);
  t := 0;
  for i := 1 to 3 do
    for j := i + 1 to i + 2 do t := t + same(j + 1) + same(i + 1);
  exec_$log_l(t - 9);
  for i := 1 to 10 do begin
    t := same(i + 1);
    if t = 5 then exit;
  end;
  exec_$log_l(t);
  exec_$log_l(i);
  t := 0;
  for c := 200 downto 1 do begin
    t := same(c - 1);
    if t = 199 then exit;
  end;
  exec_$log_l(t);
end;

procedure nx_$run;
begin
  work(4, 70000);
end;
