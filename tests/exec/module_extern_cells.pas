{ Execution test (owner 2026-11-26; codegen-patterns 4, "Main
  programs"): with `--module-extern-cells` a module with no data of its
  own reaches other units' variables through cells below its data base,
  as a program does: it loads A5 and reads each variable's address from
  its cell (Reported: SR10.2 /com/sigp's node_owners module, `lea
  0x101E4,A5`, its two extern variables at A5-8 and A5-4).

  dpc: --module-extern-cells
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
