{ Execution test (bead domain-pascal-y1pv3): `v := -w', w an integer and v
  an integer32, negates the word and then extends it, `neg.w; ext.l'
  (/lib/streams 0x305C8), so -(-32768) stays -32768; in a longword sum the
  word is widened first (/sys/dm/dm 0x2F86A), and a negated
  product keeps its 32 bits.
  call: WNG_$NEG w:5 l:100
  call: WNG_$NEG w:-7 l:100
  call: WNG_$NEG w:-32768 l:100
  expect:
    -5
    95
    -10
    7
    107
    14
    -32768
    32868
    65536
}
module wng;
%include 'exec.ins.pas';

procedure wng_$neg(w: integer; l: integer32); options(val_param);
var v: integer32;
begin
  v := -w;
  exec_$logv_l(v);
  v := l + (-w);
  exec_$logv_l(v);
  v := -(w * 2);
  exec_$logv_l(v);
end;
