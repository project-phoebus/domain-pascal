{ codegen-patterns 1.6: a pointer result of a call through a routine pointer
  whose type has `d0_return` (ref 5.5.10, p. 5-20) is read from D0, as in the
  DOMAIN C compiler's PDS_$CREATE_SYMBOLS_SECTIONS (Pascal Rev 8.89, cc.a88k
  0x72A34 `jsr (A0); addq.w #4,SP; move.l D0,(1054,A2)`; bead
  domain-pascal-tm13t). }
module d0_return_pointer;
type
  node_p = ^node_t;
  node_t = record next: node_p; id: integer32; end;
  make_p = ^function (size: integer32): node_p; options(val_param, d0_return);

procedure hang(n: node_p; make: make_p); options(val_param);
begin
  n^.next := make^(8);
  n^.id := 1;
end;
