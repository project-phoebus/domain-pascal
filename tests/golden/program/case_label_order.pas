{ Golden: codegen-patterns 7.3, "case": a program tests a multi-label arm's
  labels in reverse written order, all labels first (Reported by ../source,
  evidence/com/case-blankfill-survey.txt: Apollo's own emt.pas line 1281,
  process_stroke 0xB4D6, the arm `F1, F2, F3, BREAK' tested BREAK, F3, F2,
  F1); kernel modules test them as written. }
program case_label_order;

var m: integer; z: integer;

begin
  case m of
    100, 7, 300: z := 1;
    50: z := 2;
  end;
end.
