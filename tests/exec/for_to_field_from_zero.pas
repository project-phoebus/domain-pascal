{ Execution test (codegen-patterns 7.4, "Run-time bounds"; bead
  domain-pascal-v14u): `for i := 0 to p^.n', the bound loaded through a
  pointer and tested by the load's own flags (ROUTE_$READ_USER_STATS
  0xE6A6C4, /lib/gprlib 0x1924C): no pass for -1, one for 0.

  call: FOR_TO_FIELD_FROM_ZERO_$RUN
  expect:
    0 0
    1 0
    5 10
    0 -32768
}
module for_to_field_from_zero;

type
  r_t = record x: integer; n: integer; end;
  p_t = ^r_t;

var
  rec: r_t;

procedure count(p: p_t); options(val_param);
var
  i, passes, sum: integer;
begin
  passes := 0;
  sum := 0;
  for i := 0 to p^.n do begin
    passes := passes + 1;
    sum := sum + i;
  end;
  if p^.n = -32768 then sum := p^.n;
  writeln(passes:1, ' ', sum:1);
end;

procedure for_to_field_from_zero_$run;
begin
  rec.x := 7;
  rec.n := -1;
  count(addr(rec));
  rec.n := 0;
  count(addr(rec));
  rec.n := 4;
  count(addr(rec));
  rec.n := -32768;
  count(addr(rec));
end;
