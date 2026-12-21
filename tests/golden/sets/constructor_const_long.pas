{ Golden: codegen-patterns 5.1: a run-time constructor of an integer and a
  constant whose members fit a longword: in a longword register
  (/sys/boot_shell 0x817F4C `move.w (-154,A6),D1; clr.l D2; subq.w #1,D1;
  bset D1,D2; andi.l #-26738689,D2; bne'; bead domain-pascal-d172u). }
module constructor_const_long;
const
  keep_set = [3, 4, 16, 19];
procedure put(in n: integer); extern;
procedure p(i: integer);
begin
  if [i] - keep_set <> [] then
    put(1);
  if [i - 1] * keep_set = [] then
    put(2);
end;
