{ codegen-patterns 12.4 R11, "An absolute load and the last entry load":
  the word the first statement starts with is loaded before the last
  parameter, NAME_$SET_WDIRUS 0xE5867E `movea.l (8,A6),A2; move.w
  (PROC1_$AS_ID).l,D0; movea.l (12,A6),A3; lsl.w #3,D0'.  Bead
  domain-pascal-u1jw. }
module first_absolute;

type
  idx_t = 0..63;

var
  as_id: extern idx_t;
  counts: array [0..57] of integer32;

define get_count;

procedure get_count(in i: integer; out n, st: integer32);
begin
  n := counts[as_id];
  st := i;
  st := n;
end;
