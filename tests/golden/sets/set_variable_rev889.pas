{ Golden: codegen-patterns 5.1, "Rev 8.89, a set variable": a member
  whose type reaches beyond the set is checked, `bcs.s` to where the test
  goes for no member, and the test reads the borrow and the bit at once
  (`tst.w` clears C; `bls`/`bhi`): cc.m68k 0x0D88A8..0x0D88C2 and 0x0C8280.
  A `0..255` in a set of 256 is not (0x0E2970).  Reported by domain-c; bead
  domain-pascal-2nmto. }
module set_variable_rev889;
type
  num_t = 0..255;
  s_t = set of num_t;
procedure q; extern;
procedure wide(var s, t: s_t; vn: integer); options(val_param);
begin
  if vn in s then q;
  if (vn in s) or else (vn in t) then q;
end;
procedure narrow(var s: s_t; v: num_t); options(val_param);
begin
  if v in s then q;
end;
