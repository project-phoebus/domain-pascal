{ Golden: codegen-patterns 1.5, "To a `univ` parameter" (bead
  domain-pascal-30q28): a character constant for a larger integer `univ`
  parameter is passed as its own cell, the byte and a pad (SR10.2
  /sys/boot_shell command_loop 0x8086BC `pea' of `)' at 0x808778, `2900',
  for vfmt_$write5's 4-byte argument, its length the longword 1). }
module char_to_univ_integer;
procedure p(in s: univ integer32; in n: univ integer32); extern;
procedure q;
begin
  p(')', 1);
end;
