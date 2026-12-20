{ Golden: codegen-patterns 8, "A pointer stepped through `integer32`"
  (bead domain-pascal-9ttu9): `p := char_ptr_t(integer32(p) + 1)', `p' in
  memory, updated in place, `addq.l #1,(A0)' (SR10.2 /sys/boot_shell
  sys_conf, 7 sites). }
module pointer_step_in_place;
type
  char_ptr_t = ^char;
procedure step(var p: char_ptr_t; var len: integer);
begin
  p := char_ptr_t(integer32(p) + 1);
  len := len - 1;
end;
