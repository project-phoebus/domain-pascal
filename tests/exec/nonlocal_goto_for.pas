{ Execution test: a `for' loop whose body holds a label a nested
  routine's non-local `goto' reaches (Reported by ../source: db's
  disk_$print_dvtbl 0x2624E..0x26524, the index and the count in the
  frame, the label before the step).  Every pass runs; the passes whose
  call jumps skip the rest of the body.  Best effort.
  call: NLGF_$RUN
  warns: best effort (not byte-identical): a `for` loop whose body a non-local `goto` reaches
  expect:
    mark 3
    mark 5
    mark 15
}
module nlgf;
%include 'exec.ins.pas';

procedure nlgf_$run;
label 9;
var volx, worked, passes, sum: integer;

  procedure print_it;
  begin
    if not odd(volx) then goto 9;
  end;

begin
  worked := 0;
  passes := 0;
  sum := 0;
  for volx := 1 to 5 do begin
    print_it;
    worked := worked + 1;
  9:
    passes := passes + 1;
    sum := sum + volx;
  end;
  exec_$mark(worked);
  exec_$mark(passes);
  exec_$mark(sum);
end;
