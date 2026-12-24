{ The frame places of expressions passed by address (codegen-patterns 1.5,
  "Which place"; bead domain-pascal-ljhs8):
  the place freed last of the same size, a new one when none is free, the
  word skipped by a longword last (SIO_$INIT 0xE32BE0, TERM_$INIT
  0xE32EBA; SR10.2 /sys/dm DELETE_CHR). }
module temp_places;
procedure one(in a: integer32); extern;
procedure two(in a, b: integer32); extern;
procedure w(in a: integer); extern;
procedure mix(in a: integer32; in b, c: integer); extern;
procedure p(in i: integer; in l: integer32); options(val_param);
begin
  w(i + 1);
  one(l + 1);
  two(l + 2, l + 3);
  one(l + 4);
  two(l + 5, l + 6);
  mix(l + 7, i + 2, i + 3);
  w(i + 4);
end;
