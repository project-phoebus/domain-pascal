{ codegen-patterns 12.4: a temporary never gets the register of a variable
  its statement reads (bead domain-pascal-xt6v6), as in
  STD_$IN_RANGE_LOWER_TO_UPPER (cc.a88k 0x74C5C): D0..D2 hold the
  parameters, so the two comparisons go to D3 and D4.  A pointer reached
  through a parameter goes beside it, in A1; data/byte_index has the same
  for an element's address (0xE672B0). }
module temporaries_apart;
type
  node_p = ^node_t;
  node_t = record next: node_p; w: integer; end;

function in_range(value, lower, upper: integer32): boolean; options(val_param);
begin
  in_range := (lower <= value) and (value <= upper);
end;

procedure through(p: node_p); options(val_param);
begin
  p^.w := 1;
  p^.next^.w := 2;
end;
