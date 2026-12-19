{ codegen-patterns 7.1 ("A one-byte integer in memory against a
  constant"; "Compared twice"); beads domain-pascal-j1uy,
  domain-pascal-26my.  With `--bytes-in-place' a `[byte]' field is
  compared as the byte it is, a packed `0..255' widened:

  - against 0: `tst.b M' (MMAP_$UNWIRE 0xE0CD3C), `clr.w; move.b; tst.w'
    (SOCK_$CLOSE 0xE15FB8);
  - against a constant: `cmpi.b #k,M' (MMAP_$AVAIL 0xE0CC84);
  - two of them: `move.b M,Dn; cmp.b M,Dn', unsigned (0xE01E22);
  - against a word: widened (MMAP_$RELEASE_PAGES 0xE0D050).

  A widened byte compared twice in a chain is widened once
  (ACL_$GET_OBJ_ACL_ATTRS 0xE46104). }
module bytinp;
type r = record p: integer; k, m: [byte] 0..255; end;
  s = packed record a, b: 0..255; end;
procedure f(var x: r; var y: s; var n: integer; j: integer);
begin
  if x.k = 0 then n := 1;
  if x.k = 5 then n := 2;
  if x.k > x.m then n := 3;
  if x.k = j then n := 4;
  if y.a = 0 then n := 5;
  if y.a > y.b then n := 6;
  if (y.a = 2) or else (y.a = 1) then n := 8;
end;
