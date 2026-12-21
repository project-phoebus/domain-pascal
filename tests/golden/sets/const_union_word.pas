{ Golden: codegen-patterns 5.1: the union of a constant and a word set in
  memory as a value: the constant first when `moveq' holds it, else the
  set and `ori.w' (/sys/boot_shell check_option 0x809CC8, 0x809D9C; the
  integer `!''s 0xE38CB4; bead domain-pascal-60n1r). }
module const_union_word;
type
  o_t = set of 0..15;
procedure p(var opts: o_t; in n: integer);
begin
  if n = 0 then
    opts := [0] + opts
  else
    opts := [8] + opts;
end;
