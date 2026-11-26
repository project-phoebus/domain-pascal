{ Execution test (bead domain-pascal-2w9l; codegen-patterns 12.5,
  "A program's own variables"): a program's variables that only its body
  names are held in registers across the body, as /com/dlf's are (SR10.2,
  body 0x81F8).  `kind` is assigned in the body and passed by address to
  an `in` parameter: stored to its home before each call.  `n` is written
  through an `out` parameter by the `while` test's call and read back
  after it, then read in the loop body laid out before the test.  `sev`
  is assigned in the loop and passed by address at the end; `this_sev`
  lives between calls; `abort` is only assigned and read.  `flag` is only
  passed by address and stays in memory.

  link: program_statics.mod.pas
  call: PROGRAM_STATICS
  call: PS_$KSUM -> l
  call: PS_$NSUM -> l
  call: PS_$FINAL -> l
  expect:
    => 111
    => 123
    => 2
}
program program_statics;

var kind, sev, n, this_sev, flag: integer;
    abort: boolean;

function ps_$next(in k: integer; out n: integer): boolean; extern;
procedure ps_$seen(in k: integer; in n: integer; out f: integer); extern;
procedure ps_$sev(in s: integer); extern;

begin
  abort := false;
  sev := 0;
  kind := 0;
  while ps_$next(kind, n) do begin
    kind := 1;
    ps_$seen(kind, n, flag);
    if n > 2 then this_sev := 2 else this_sev := 1;
    if sev < this_sev then sev := this_sev;
    if abort then sev := 9;
  end;
  ps_$sev(sev);
end.
