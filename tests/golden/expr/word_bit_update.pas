{ codegen-patterns 8, "One bit set or cleared in memory"; 7.1, "One bit"
  (bead domain-pascal-vxig).  An integer word's bit:
  - set and cleared through an address register with `bset'/`bclr' on its
    byte: AREA_$GROW_TO 0xE08D66 `bset #4,(47,A3)', 0xE08DA4 `bclr
    #4,(47,A3)'; the high byte's, NETWORK_$PROCESS_PAGING_REQUEST 0xE10ABC
    `bset #7,(-440,A2)';
  - through an absolute address, whose operand stays the word's: the high
    byte's with `bset' and the bit's number in the word, as a word set's
    member (sau2 MMAP_$INIT 0xE31B56), the low byte's with `ori.w'
    (PARITY_$CHK 0xE0B11C);
  - tested with the word loaded (AREA_$GROW_TO 0xE08D42 `btst #4,D1'), bit
    7 with `tst.b' of the low byte (AST_$LOCATE_ASTE 0xE070AC `tst.b
    (191,A1)').
  A longword's stays a longword: AREA_$DEACTIVATE_ASTE 0xE0A1DE `ori.l
  #16,(8,A0)'. }
module word_bit_update;

type
  entry_t = record
    owner: integer32;
    links: integer32;
    flags: 0..65535;
    count: integer;
  end;
  entry_p = ^entry_t;

var
  flags: extern 0..65535;

procedure wait; extern;

procedure mark(e: entry_p); options(val_param);
begin
  while (e^.flags & 16) <> 0 do
    wait;
  e^.flags := e^.flags ! 16;
  e^.flags := e^.flags ! 16#8000;
  e^.links := e^.links ! 16;
  if (e^.flags & 128) <> 0 then
    wait;
  e^.flags := e^.flags & ~16;
  e^.flags := e^.flags ! 16#180;
end;

procedure mark_global;
begin
  flags := flags ! 16#8000;
  flags := flags ! 64;
  flags := flags & ~64;
end;
