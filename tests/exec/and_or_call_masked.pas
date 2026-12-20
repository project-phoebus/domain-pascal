{ Execution test: a function's result masked by a constant and compared
  with 0 as the right operand of a plain `or' / `and' (codegen-patterns
  7.1; FIM_$BUILD_DF 0xE0A56A `andi.l #0x0fffe000,D0; sne D2; tst.b D2;
  bpl', the flags those of the mask).  The value's other bits must not
  count; = and <>; word and longword; the chain's earlier operands
  short-circuited.

  call: AOM_$OR @w:3 @l:0
  call: AOM_$OR @w:0 @l:0
  call: AOM_$OR @w:0 @l:8192
  call: AOM_$OR @w:0 @l:8191
  call: AOM_$OR @w:0 @l:134217728
  call: AOM_$OR @w:0 @l:268435456
  call: AOM_$OR @w:0 @l:-1
  call: AOM_$OR @w:7 @l:8191
  call: AOM_$AND @w:1 @w:16
  call: AOM_$AND @w:1 @w:15
  call: AOM_$AND @w:0 @w:15
  call: AOM_$AND @w:1 @w:-32768
  call: AOM_$AND @w:1 @w:-1
  expect:
    mark 1
    mark 0
    mark 1
    mark 0
    mark 1
    mark 0
    mark 1
    mark 1
    mark 0
    mark 1
    mark 0
    mark 1
    mark 0
}
module and_or_call_masked;

%include 'exec.ins.pas';

procedure aom_$or(in u: integer; in n: integer32);
begin
  if (u = 3) or else (u = 7) or ((exec_$id_l(n) & 16#0FFFE000) <> 0) then
    exec_$mark(1)
  else
    exec_$mark(0);
end;

procedure aom_$and(in u, n: integer);
begin
  if (u <> 0) and ((exec_$id_w(n) & 16#7FF0) = 0) then
    exec_$mark(1)
  else
    exec_$mark(0);
end;
