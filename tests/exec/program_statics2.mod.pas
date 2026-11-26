{ The other unit of tests/exec/program_statics2.pas. }
module program_statics2_data;

var sum: integer32 := 0;
    wide: integer32 := 0;
    calls: integer := 0;

procedure ps2_$add(in x: integer);
begin
  sum := sum + x;
end;

procedure ps2_$wide(in x: integer32);
begin
  wide := wide + x;
end;

function ps2_$next(out l: integer): boolean;
begin
  calls := calls + 1;
  l := calls * 4;
  ps2_$next := calls <= 3;
end;

function ps2_$sum: integer32;
begin
  ps2_$sum := sum;
end;

function ps2_$wide_total: integer32;
begin
  ps2_$wide_total := wide;
end;
