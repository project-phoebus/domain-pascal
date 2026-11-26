{ The other unit of tests/exec/program_merge_a5.pas. }
module program_merge_a5_data;

var sum: integer32 := 0;

procedure pma_$take(in c: univ integer; in x: integer; in y: integer;
                    in a: integer; in b: integer);
begin
  sum := x * 1000 + y * 10 + a * 100 + b - 4 + 1234 - 210 - 300;
end;

function pma_$sum: integer32;
begin
  pma_$sum := sum;
end;
