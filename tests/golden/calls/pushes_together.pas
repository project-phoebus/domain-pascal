{ codegen-patterns 12.4 R11, "A7 does not count": an argument's loads stay
  below the pushes before it.  DIR_$OLD_READ_ENTRIES 0xE57A58 `pea; pea;
  pea; pea; clr.w D1; move.b (16,A2),D1; move.w D1,(-86,A6); pea
  (-86,A6)'; TIME_$WAIT 0xE165C6..0xE165E0, the element's index and base
  after the pushes.  Bead domain-pascal-tzx7. }
module pushes_together;

type
  idx_t = 0..63;

type
  ec_t = record value: integer32; first, last: univ_ptr; end;
  bytes_t = packed record a: char; n: char; end;

var
  quit_ec: extern array [0..57] of ec_t;
  as_id: extern idx_t;

procedure p(v: univ_ptr; a: integer32; b: integer32);
  options(val_param); extern;
procedure q(in n: integer; out a, b, c: integer); extern;

define by_value, by_address;

procedure by_value;
begin
  p(addr(quit_ec[as_id]), 16#10000, 0);
end;

procedure by_address(in r: bytes_t);
var
  a, b, c: integer;
begin
  q(ord(r.n), a, b, c);
end;
