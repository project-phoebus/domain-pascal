{ Execution test: an unsigned longword converted to a double as unsigned,
  also above its type's range (a clock's high longword; bead
  domain-pascal-r7eoj), an integer32 as signed.

  call: DOUBLE_UNSIGNED l:-2147483648 l:-6
  warns: best effort (not byte-identical)
  expect:
    2147483
    -2
    1
}
module double_unsigned;
type linteger = 0..2147483647;
procedure exec_$logv_l(in v: integer32); options(val_param); extern;
procedure double_unsigned(u: linteger; s: integer32); options(val_param);
var d: double;
begin
  d := u;
  exec_$logv_l(trunc(d / 1000.0));
  d := s;
  exec_$logv_l(trunc(d / 3.0));
  d := u;
  if d > 0.0 then exec_$logv_l(1) else exec_$logv_l(0);
end;
