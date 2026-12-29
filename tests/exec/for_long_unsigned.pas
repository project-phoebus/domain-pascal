{ Execution test (bead domain-pascal-vhiay): `for' bounds of
  0..2147483647: differences below zero make no pass (ref p. 4-90), and a
  value outside the subrange in both bounds, one of them an integer32,
  makes one pass, as Apollo's code does (Reported by ../source:
  /etc/chuvol 0x18FCC).

  call: FOR_LONG_UNSIGNED_$RUN l:0 l:2
  call: FOR_LONG_UNSIGNED_$RUN l:3 l:5
  call: FOR_LONG_UNSIGNED_$RUN l:5 l:3
  call: FOR_LONG_UNSIGNED_$HIGH l:-2147409083
  expect:
    0
    0
    0
    0
    0
    2
    0
    0
    0
    0
    4
    2
    2
    2
    2
    1
    1
    1
    1
}
module for_long_unsigned;
%include 'exec.ins.pas';

type
  long = 0..2147483647;

{ Passes, at most 5. }
procedure for_long_unsigned_$run(a, b: long); options(val_param);
var
  i: integer32;
  u: long;
  n: integer32;
begin
  n := 0;
  for i := 1 to a - 1 do begin n := n + 1; if n = 5 then exit; end;
  exec_$log_l(n);
  n := 0;
  for i := 1 to a - b do begin n := n + 1; if n = 5 then exit; end;
  exec_$log_l(n);
  n := 0;
  for i := 1 to integer32(a - b) do begin n := n + 1; if n = 5 then exit; end;
  exec_$log_l(n);
  n := 0;
  for i := a - b downto 1 do begin n := n + 1; if n = 5 then exit; end;
  exec_$log_l(n);
  n := 0;
  for i := integer32(a - b) downto 1 do begin n := n + 1; if n = 5 then exit; end;
  exec_$log_l(n);
end;

procedure for_long_unsigned_$high(e: integer32); options(val_param);
var
  last: long;
  d: long;
  n: integer32;
begin
  last := e;
  n := 0;
  for d := e to last do begin n := n + 1; if n = 5 then exit; end;
  exec_$log_l(n);
  n := 0;
  for d := last to e do begin n := n + 1; if n = 5 then exit; end;
  exec_$log_l(n);
  n := 0;
  for d := e downto last do begin n := n + 1; if n = 5 then exit; end;
  exec_$log_l(n);
  n := 0;
  for d := last to last do begin n := n + 1; if n = 5 then exit; end;
  exec_$log_l(n);
end;
