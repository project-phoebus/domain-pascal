{ A longword constant given to a 2-byte `univ` parameter passes its low
  word (/com/db 0x22930; bead domain-pascal-x9srt).

  call: UNIV_LOW_WORD
  expect:
    -22137
    -31072
}
module univ_low_word;
const
  cookie = -16#01235679;
procedure exec_$logv_l(in v: integer32); options(val_param); extern;
procedure show(in a: univ integer);
begin
  exec_$logv_l(a);
end;
procedure univ_low_word;
begin
  show(cookie);
  show(100000);
end;
