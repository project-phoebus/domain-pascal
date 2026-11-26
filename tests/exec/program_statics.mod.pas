{ The other unit of tests/exec/program_statics.pas: the routines the
  program calls, recording what they are passed. }
module program_statics_data;

var calls: integer32 := 0;
    ksum: integer32 := 0;
    nsum: integer32 := 0;
    final: integer32 := 0;

function ps_$next(in k: integer; out n: integer): boolean;
begin
  calls := calls + 1;
  ksum := ksum * 10 + k;
  n := calls;
  ps_$next := calls <= 3;
end;

procedure ps_$seen(in k: integer; in n: integer; out f: integer);
begin
  nsum := nsum * 10 + n;
  f := k;
end;

procedure ps_$sev(in s: integer);
begin
  final := s;
end;

function ps_$ksum: integer32;
begin
  ps_$ksum := ksum;
end;

function ps_$nsum: integer32;
begin
  ps_$nsum := nsum;
end;

function ps_$final: integer32;
begin
  ps_$final := final;
end;
