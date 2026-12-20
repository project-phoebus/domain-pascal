{ Golden: codegen-patterns 8, "Shifts": sixteen of a longword's shift by
  its halves (bead domain-pascal-4hjby).  Right `clr.w; swap` (PMAP_
  0xE13DAA), left `swap; clr.w` (0xE3E77A), signed `swap; ext.l`
  (0xE07904), the rest of the count after. }
module long_shifts_halves;
procedure sink(x: integer32); options(val_param); extern;
procedure right(x: integer32); options(val_param);
begin
  sink(rshft(x, 16));
  sink(rshft(x, 22));
end;
procedure left(x: integer32); options(val_param);
begin
  sink(lshft(x, 16));
  sink(lshft(x, 24));
end;
procedure signed(x: integer32); options(val_param);
begin
  sink(x div 262144);
end;
