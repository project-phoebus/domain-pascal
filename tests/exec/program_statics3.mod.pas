{ The other unit of tests/exec/program_statics3.pas. }
module program_statics3_data;

type rec = record a, b: integer32; end;
     rp = ^rec;

var r: rec := [a := 1200, b := 34];
    sum: integer32 := 0;

function ps3_$getp: rp;
begin
  ps3_$getp := addr(r);
end;

procedure ps3_$use(in x: integer32);
begin
  sum := sum + x;
end;

function ps3_$sum: integer32;
begin
  ps3_$sum := sum;
end;
