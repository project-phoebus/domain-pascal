{ Execution test (bead domain-pascal-0rebz): a type transfer written in a
  `for' bound is part of its value (ref "Type Transfer Functions",
  p. 4-198): `integer(len - 1)' is a signed word, in a loop as in an
  assignment, on every target.  Bounds from 0 up, `downto', a transfer
  within a sum, of a function's result, and to `0..65535'.

  call: FOR_TRANSFER_$RUN w:0
  call: FOR_TRANSFER_$RUN w:-1
  call: FOR_TRANSFER_$RUN w:4
  expect:
    0
    0
    1
    0
    6
    -1
    0
    0
    0
    0
    5
    -2
    3
    3
    5
    4
    0
    3
}
module for_transfer;
%include 'exec.ins.pas';

type
  word = 0..65535;

function same(w: word): word; options(val_param);
begin
  same := w;
end;

procedure for_transfer_$run(len: word); options(val_param);
var
  i: integer;
  u: word;
  n: integer32;
begin
  n := 0;
  for i := 1 to integer(len - 1) do n := n + 1;
  exec_$log_l(n);
  n := 0;
  for i := integer(len - 1) downto 1 do n := n + 1;
  exec_$log_l(n);
  n := 0;
  for i := 1 to integer(len - 1) + 2 do n := n + 1;
  exec_$log_l(n);
  n := 0;
  for i := 1 to integer(same(len)) do n := n + 1;
  exec_$log_l(n);
  n := 0;
  for u := 65530 to word(integer(len) - 1) do n := n + 1;
  exec_$log_l(n);
  n := integer(len - 1);
  exec_$log_l(n);
end;
