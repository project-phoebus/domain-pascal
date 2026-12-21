{ Execution test (bead domain-pascal-fcv5; golden
  results/constant_at_exit): a function whose only assignment is a
  constant returns it on every path, from a `return' in an `if', a loop
  and a `case', and with the assignment in an arm.

  call: CAE_$LAST w:-1 -> l
  call: CAE_$LAST w:5 -> l
  call: CAE_$LOOP w:3 -> l
  call: CAE_$LOOP w:9 -> l
  call: CAE_$CASE w:1 -> l
  call: CAE_$CASE w:3 -> l
  call: CAE_$CASE w:7 -> l
  call: CAE_$ARM w:0 -> l
  call: CAE_$ARM w:1 -> l
  expect:
    mark 1
    => 77
    mark 1
    mark 2
    => 77
    => 42
    mark 3
    => 42
    mark 11
    => 5
    mark 13
    => 5
    mark 4
    => 5
    mark 5
    => 9
    => 9
}
module cae;
%include 'exec.ins.pas';

function cae_$last(a: integer): integer32; options(val_param);
begin
  exec_$mark(1);
  if a < 0 then return;
  exec_$mark(2);
  cae_$last := 77;
end;

function cae_$loop(a: integer): integer32; options(val_param);
var
  i: integer;
begin
  cae_$loop := 42;
  for i := 1 to 5 do
    if i = a then return;
  exec_$mark(3);
end;

function cae_$case(a: integer): integer32; options(val_param);
begin
  case a of
    1: begin exec_$mark(11); return; end;
    2: return;
    3: begin exec_$mark(13); return; end;
    4: return;
  end;
  exec_$mark(4);
  cae_$case := 5;
end;

function cae_$arm(a: integer): integer32; options(val_param);
begin
  if a = 0 then begin
    exec_$mark(5);
    cae_$arm := 9;
  end;
end;
