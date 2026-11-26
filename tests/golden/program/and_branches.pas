{ Golden: codegen-patterns 7.1, "A plain `and`/`or` of comparisons in a
  program": jumping code as `and then'/`or else', a compound operand tested
  after a comparison beside it (Reported by ../source from Apollo's own
  source of SR10.2 /com/siotf: convert 0x8368 `cmpi.b #48,D3; bcs.s;
  cmpi.b #57,D3; bhi.s'; open_file 0x8410; rcv_rec's `or' chain tested from
  its last operand). }
program and_branches;

var c: char; x, y: integer;

begin
  if (c >= '0') and (c <= '9') then x := 1;
  if (x = 1) or (y = 2) then x := 2;
  if ((c = 'a') or (c = 'e')) or (c = 'z') then y := 3;
end.
