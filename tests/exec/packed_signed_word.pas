{ Execution test: an unsigned word stored in a signed packed field that is
  not at the top of its longword leaves the field before alone, for every
  value (../source lib/tfp gap 2, bead domain-pascal-jxjfc).

  call: PACKED_SIGNED_WORD w:32768 w:5
  expect:
    6
    -32768
    9
    6
    5
    9
    -4
    5
    9
    -4
    -32768
    9
    6
    -7
    1
}
module packed_signed_word;
type
  pinteger = 0..65535;
  ids_t = packed record
    b31: boolean;
    id: -32768..32767;
    level: -32768..32767;
    rest: 0..32767;
  end;
  small_t = packed record
    a: 0..7;
    b: -8..7;
    c: 0..511;
  end;
procedure exec_$logv_l(in v: integer32); options(val_param); extern;
procedure from_word(var r: ids_t; in p: pinteger); begin r.level := p end;
procedure from_integer(var r: ids_t; in i: integer); begin r.level := i end;
procedure show(in r: ids_t);
begin
  exec_$logv_l(r.id); exec_$logv_l(r.level); exec_$logv_l(r.rest);
end;
procedure packed_signed_word(big, five: pinteger); options(val_param);
var r: ids_t; s: small_t; n: pinteger;
begin
  r.b31 := false; r.id := 6; r.level := 0; r.rest := 9;
  from_word(r, big); show(r);
  from_word(r, five); show(r);
  r.id := -4; from_integer(r, 5); show(r);
  from_word(r, big); show(r);
  s.a := 6; s.b := 0; s.c := 1;
  n := five + 4;
  s.b := n;
  exec_$logv_l(s.a); exec_$logv_l(s.b); exec_$logv_l(s.c);
end;
