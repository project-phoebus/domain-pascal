{ Execution test (bead domain-pascal-h6ia; codegen-patterns 13, "Store
  merging"): under `--merge-constant-stores` a program merges two word
  constants stored to adjacent words of its data, ascending, into one
  longword store, as /com/login does (0x856A `move.l #1,(0x450,A5)` for
  `streams.input := 0; streams.output := 1`) and ensubs (0x826C `move.l
  #1,(0x100,A5)`, then `move.w #2,(0x104,A5)` for the third); a kernel
  module keeps them apart (NETLOG_$CNTL 0xE719A4).  Reported by
  ../source.  Array elements merge as in ensubs (linked 1988-04-22) under
  its compiler date; the later builds keep them apart (wbak, 1989-07-13).

  dpc: --merge-constant-stores --compiler-date=1988-04-22
  link: program_merge_a5.mod.pas
  call: PROGRAM_MERGE_A5
  call: PMA_$SUM -> l
  expect:
    => 1234
}
program program_merge_a5;

var connv: array[0..2] of integer;
    r: record input, output: integer; end;

procedure pma_$take(in c: univ integer; in x: integer; in y: integer;
                    in a: integer; in b: integer); extern;

begin
  connv[0] := 0;
  connv[1] := 1;
  connv[2] := 2;
  r.input := 3;
  r.output := 4;
  pma_$take(connv, connv[0], connv[1] + connv[2] * 10, r.input, r.output);
end.
