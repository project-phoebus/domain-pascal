{ Execution test (aarch64: bead domain-pascal-y6oz): an expression that
  holds more partial values at once than the aarch64 backend has
  evaluation registers (ten), with calls inside it: each operator's left
  operand is held while its right one, itself a nested expression with a
  call, is computed.

  call: DEEP_$RUN l:3 -> l
  expect:
    => 28
}
module deep;

function deep_$id(v: integer32): integer32; options(val_param);
begin
  deep_$id := v;
end;

function deep_$run(n: integer32): integer32; options(val_param);
begin
  deep_$run :=
    n + deep_$id(1) * (n + deep_$id(2) * (n + deep_$id(3) - (n + deep_$id(4) - (n + deep_$id(5) - (n + deep_$id(6) - (n + deep_$id(7) - (n + deep_$id(8) - (n + deep_$id(9) - (n + deep_$id(10) - (n + deep_$id(11) - (n + deep_$id(12) - (n + deep_$id(13)))))))))))));
end;
