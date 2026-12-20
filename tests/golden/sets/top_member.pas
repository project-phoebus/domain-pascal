{ Member 15 of a word set is the sign of the word, in place (codegen-patterns
  5.1; bead domain-pascal-mithq): PROC2_$ACKNOWLEDGE 0xE3F3FE `tst.w
  (-186,A4); bmi.s', XPD_$GET_FP 0xE5C068 `tst.w (16,A0); bpl.s', as a value
  MST_$GET_VA_INFO 0xE440F6 `tst.w (-6,A6); smi D1'. }
module top_member;

define a, b;

type
  rec_t = record
    pad: array[0..4] of integer;
    s: set of 0..15;
  end;

procedure a(in rec: rec_t; out n: integer);
begin
  if 15 in rec.s then
    n := 1;
end;

procedure b(in rec: rec_t; out on: boolean);
begin
  on := 15 in rec.s;
end;
