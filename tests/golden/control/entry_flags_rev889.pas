{ Golden: codegen-patterns 12.2: the flags of a parameter's entry load serve
  past the address registers loaded after it, also where a parameter is
  assigned later: zero, cc.a88k 0x221A60 `move.l (8,SP),D0; movea.l
  (4,SP),A0; beq.s` (reported by domain-c; bead domain-pascal-qp51p). }
module entry_flags_rev889;
procedure zero(
    p: univ_ptr;
    n: integer32); options(val_param);
type
  long_ptr_t = ^integer32;
begin
  if n <> 0 then begin
    n := rshft(n + 3, 2);
    repeat
      long_ptr_t(p)^ := 0;
      p := univ_ptr(integer32(p) + 4);
      n := n - 1;
    until n = 0;
  end;
end;
