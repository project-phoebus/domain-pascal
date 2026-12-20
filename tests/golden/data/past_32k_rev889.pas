{ codegen-patterns 11, "a static past 32K of the data is absolute": a static that ends
  past 32K of the unit's data is addressed absolutely, its first bytes too,
  the others from A5 (reported by domain-c; bead domain-pascal-ia936):
  spos_$start_include_file, DOMAIN C 6.9's cc.a88k 0x0738F6 `addq.l
  #1,(12016,A5)', 0x0738FA `addq.l #1,0x2CE7EA', 0x073908 `move.w
  0x2CE7E8,(12030,A5)'.

  The elements (0x07391C `movea.l #0x2CE7E8,A0; ... lea (0,A0,D0.l),A0') are
  best effort: tests/exec/past_32k_rev889.pas. }
module past_32k_rev889;

type
  entry_t = record
    p: univ_ptr;
    w: array [1..8] of integer32;
  end;

var
  depth: integer32;
  kept: integer;
  table: record
    next: integer;
    last: integer32;
    e: array [0..3000] of entry_t;
  end;

procedure p32_$start;
begin
  depth := depth + 1;
  table.last := table.last + 1;
  kept := table.next;
end;
