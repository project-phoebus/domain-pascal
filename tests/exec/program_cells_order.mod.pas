{ The other unit of tests/exec/program_cells_order.pas. }
module pco_data;

var pco_$a: define integer := 1;
    pco_$b: define integer := 2;
    pco_$c: define integer := 3;
    pco_$d: define integer := 2;
    pco_$e: define integer := 25;
    pco_$x: define integer := 2;

function pco_$x_value: integer;
begin
  pco_$x_value := pco_$x;
end;
