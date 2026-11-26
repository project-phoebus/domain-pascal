{ The other unit of tests/exec/program_statics4.pas. }
module program_statics4_data;

var sum: integer32 := 0;

function ps4_$get(in k: integer32): integer32;
begin
  if k = 2 then ps4_$get := 0
  else if k > 10 then ps4_$get := k * 3
  else ps4_$get := k * 7;
end;

procedure ps4_$put(in x: integer32);
begin
  sum := sum * 10 + x;
end;

function ps4_$sum: integer32;
begin
  ps4_$sum := sum;
end;
