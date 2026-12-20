{ Golden: codegen-patterns 5.2, "Word indices used as `.l`", under Rev
  8.7.127 (bead domain-pascal-40h9e): an unsigned word index scaled by a
  record size whose odd part has three bits, zero-extended and scaled by
  shifts and adds (SR10.2 /sys/boot_shell load_global_managers 0x815F4C,
  x262; load_vstreams 0x816C34, x38); a signed word stays `muls.w'. }
module wide_index_rev8_7_127;
type
  ent_t = record
    p: integer32;
    len: integer;
    name: array[1..256] of char;
  end;
  vs_t = record
    a: integer32;
    b: array[1..34] of char;
  end;
var
  n: 0..32767;
  i: integer;
  tab: array[1..100] of ent_t;
  vs: array[1..200] of vs_t;
procedure put(in p: integer32);
begin
  tab[n].p := p;
  vs[n].a := p;
  tab[i].p := p;
end;
