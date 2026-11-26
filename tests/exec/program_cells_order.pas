{ Execution test (codegen-patterns 4, "Main programs"): a program's cells
  for other units' variables are numbered by first use in code order,
  the first at -4, also through an `else if` chain, whose conditions the
  code tests outer first (Reported by ../source: /com/obty, 21 cells;
  dpc numbered them innermost first before), and through a `repeat`,
  whose body comes before its test.  The snapshot keeps the order.

  link: program_cells_order.mod.pas
  call: PROGRAM_CELLS_ORDER
  call: PCO_$X_VALUE -> w
  expect:
    => 26
}
program program_cells_order;

var pco_$a, pco_$b, pco_$c, pco_$d, pco_$e: extern integer;
    pco_$x: extern integer;

procedure step;
begin
  if pco_$x = pco_$a then pco_$x := 11
  else if pco_$x = pco_$b then pco_$x := 22
  else if pco_$x = pco_$c then pco_$x := 33;
end;

begin
  step;
  repeat
    pco_$x := pco_$x + pco_$d;
  until pco_$x >= pco_$e;
end.
