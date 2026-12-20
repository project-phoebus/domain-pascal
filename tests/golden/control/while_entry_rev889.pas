{ Golden: codegen-patterns 7.1: a `while' whose counter was just moved into
  its register, under Rev 8.89: `move.l; ble' over the loop (cc.a88k
  0x2252E6, 0x225342); after an addition the `bra' to the test stays
  (0x2252F8).  Bead domain-pascal-s8uke. }
module while_entry_rev889;
type
  i_t = ^integer32;

procedure copy(a, b: i_t; n: integer32); options(val_param);
var
  k: integer32;
begin
  k := n;
  while k > 0 do begin
    a^ := b^;
    a := univ_ptr(integer32(a) + 4);
    b := univ_ptr(integer32(b) + 4);
    k := k - 1;
  end;
end;

procedure clear(a: i_t; n, m: integer32); options(val_param);
begin
  n := n + m;
  while n > 0 do begin
    a^ := 0;
    a := univ_ptr(integer32(a) + 4);
    n := n - 1;
  end;
end;
