{ Golden: codegen-patterns 5.3, "One bit of memory cleared in a program":
  `andi #mask' into memory whose mask clears one bit is `bclr' on the byte
  holding it (Reported by ../source: Apollo's own source of SR10.2
  /com/siorf, `& 16#7FFFFFFF' into a status as `bclr #7' on its first
  byte); a mask clearing two bits stays `andi'. }
program bclr_mask;

var x: integer32; w: integer;

begin
  x := x & 16#7FFFFFFF;
  x := x & 16#FFFFFEFF;
  w := w & 16#FFFE;
  x := x & 16#7FFFFFFE;
end.
