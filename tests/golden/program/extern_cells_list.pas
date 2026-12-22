{ Golden: codegen-patterns 4, "Main programs" (bead domain-pascal-7wtzf):
  `--extern-cells=$', a program's external variables with a `$' in the name
  through cells below the data base, its binary's own absolutely (SR10.2
  /sys/dm/dm main 0x203C4 `clr.b 0x4310A', `uid_$nil' at A5-4 0x205A0). }
program cells_list;
type pair = record a, b: integer32; end;
var uid_$nil: extern pair;
    crsr_shown: extern boolean;
    count: integer;

procedure use(in v: pair); extern;

procedure p;
begin
  crsr_shown := false;
  use(uid_$nil);
  count := 1;
end;

begin
  p;
end.
