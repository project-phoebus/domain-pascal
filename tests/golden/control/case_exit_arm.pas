{ Golden: codegen-patterns 7.1, "Branch threading": a `case' arm of only
  `exit' has no code; its table entry goes to the loop's end (Reported by
  ../source: SR10.2 /com/edacl, `opt_none: exit;').  The `bra' it
  would have held is dropped. }
module case_exit_arm;

type opt = (opt_none, opt_a, opt_b, opt_c);

var o: opt; x: integer;

procedure q; extern;

procedure run;
begin
  repeat
    q;
    case o of
      opt_none: exit;
      opt_a: x := 1;
      opt_b: x := 2;
      opt_c: x := 3;
    end;
  until false;
  x := 9;
end;
