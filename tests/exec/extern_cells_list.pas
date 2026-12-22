{ Execution test (codegen-patterns 4, "Main programs"; bead
  domain-pascal-7wtzf): with `--extern-cells=NAME` a module reaches only the
  listed variable through a cell below its data base, the other by its
  absolute address (Reported by ../source: SR10.2 /sys/dm/dm, `uid_$nil` at
  A5-4 0x205A0, its own variables `clr.b 0x4310A` 0x203C4).

  dpc: --extern-cells=mec_$a
  link: module_extern_cells.mod.pas
  call: MEC_$CHK l:7 -> b
  call: MEC_$CHK l:9 -> b
  call: MEC_$CHK l:3 -> b
  call: MEC_$BUMP
  call: MEC_$CHK l:8 -> b
  expect:
    => true
    => true
    => false
    => true
}
module mec;

var mec_$a: extern integer32;
    mec_$b: extern integer32;

function mec_$chk(x: integer32): boolean; options(val_param);
begin
  mec_$chk := (x = mec_$a) or (x = mec_$b);
end;

procedure mec_$bump;
begin
  mec_$a := mec_$a + 1;
end;
