{ Golden: docs/register-model.md, F4 ("A label only branches reach"): an `else'
  part after a set test of a byte (`clr.w D0; ...; move.b c,D0; btst
  D0,...') compares the byte in memory again, not the widened copy the
  test left in D0 (cc.a88k alias_$ind_for_captured_lvalue `cmpi.b
  #14,(-6,A6)'; get_integer 0x556B6 `cmpi.b #65,(11016,A5)'; Reported by
  domain-c; bead domain-pascal-8l3v6), where a plain load is read from
  its register (DIR_$FIX_DIR 0xE53EEC). }
module else_widened_copy;
var
  c: char;
  k: integer;
procedure classify;
begin
  if c in ['0'..'9', 'a'..'f'] then
    k := 1
  else if c = 'A' then
    k := 2
  else
    k := 3;
end;
