{ Golden: codegen-patterns 5.1, "`in` on sets in memory, constant member":
  through the enclosing routine's by-address parameter the word is loaded
  whole (/sys/boot_shell print_error 0x80A9C4, 0x809D6E, 0x80B06A;
  /lib/pmlib 0x18DC6); through the routine's own, the byte is tested in
  memory (NETWORK_$REPORT_FAILURE 0xE10420; bead domain-pascal-e9e2g). }
module uplevel_param_member;
type
  o_t = set of 0..15;
procedure put(in n: integer); extern;
procedure outer(in opts: o_t);

  procedure note;
  begin
    if 6 in opts then
      put(1);
  end;

begin
  if 6 in opts then
    put(2);
  note;
end;
