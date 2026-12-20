{ Golden: codegen-patterns, "Cross-jumping": Rev 8.89's peephole pass goes
  over the code twice at least, so that nothing is left of an arm of a
  `case` merged into a later one: no second `bra` after the tests
  (get_constant_size of DOMAIN C 6.9; bead domain-pascal-1sngk).  Reported
  by domain-c, its gap 111. }
module merged_arm_rev889;
type
  n_t = record
      a: integer;
      kind: integer;
      c: integer32;
      w: integer32;
      len: 0..65535;
    end;
  n_p = ^n_t;
function size_of(n: n_p): integer32; options(val_param);
begin
  case n^.kind of
    92: size_of := n^.len;
    77, 87, 86, 200: size_of := 1;
    78, 83, 80, 84, 81: size_of := 2;
    137, 195, 163, 88, 79, 85, 82: size_of := 4;
    90, 89: size_of := 8;
    198: size_of := 16;
    156: size_of := n^.len;
    176: size_of := n^.w;
    otherwise size_of := 0;
  end;
end;
