{ Golden: codegen-patterns 7.1, "`not (a or b)` on a plain `and`/`or`"
  under Rev 8.7.127 (bead domain-pascal-ewpv5): the branch on the `or.b'
  itself with the opposite sense, `or.b D1,D0; bpl', no `not.b' (SR10.2
  /sys/boot_shell next_word 0x8021C2..0x8021D2; no `not.b' before a
  `bmi'/`bpl' in /com/db, /sys/boot_shell or /lib/pmlib).  The kernel's
  `not.b D0; bmi' (0xE0AED6) is in golden control/and_or. }
module not_or_rev8_7_127;
type
  char_ptr_t = ^char;
procedure skip(var p: char_ptr_t; var len: integer);
begin
  while (len <> 0) and then not ((p^ = ',') or (p^ = ' ')) do
    len := len - 1;
end;
