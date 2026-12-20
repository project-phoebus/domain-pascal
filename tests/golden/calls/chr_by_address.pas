{ codegen-patterns 1.5: `chr' of a word parameter to a larger `univ in'
  array is the address of the parameter's own low byte, with no temporary
  (DOMAIN C 6.9, gen_debug's even_buffer, cc.a88k 0x7B1A0 and cc.m68k
  0x797C0 `pea (11,A6)'; bead domain-pascal-pre45). }
module chr_by_address;
type text_t = array [1..500] of char;
procedure emit_bytes(p: univ_ptr; in t: univ text_t; n: integer32);
  options(val_param); extern;
procedure even_buffer(i: integer; pad: integer); options(val_param);
begin
  emit_bytes(nil, chr(pad), 1);
end;
