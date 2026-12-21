{ Golden: codegen-patterns 13, "Rev 8.89: a run of constant stores as a
  literal block", the all-zero run (bead domain-pascal-01i9j): more than 8
  bytes through a pointer cleared by `clr.l (An)+' (cc.m68k dominators
  0x0E5C72, build_alias_desc 0x0744EC); 8 bytes stay apart
  (utils_$initialize_lts_hint_pointers, cc.a88k 0x2852CE); a byte ends
  the run. }
module zero_run_rev889;
type
  r_t = record
    a, b, c, d: integer32;
    w: integer;
    f, g: boolean;
  end;
  r_ptr_t = ^r_t;

procedure z12(p: r_ptr_t); options(val_param);
begin
  p^.a := 0;
  p^.b := 0;
  p^.c := 0;
end;

procedure z14(p: r_ptr_t); options(val_param);
begin
  p^.b := 0;
  p^.c := 0;
  p^.d := 0;
  p^.w := 0;
  p^.f := false;
end;

procedure z8(p: r_ptr_t); options(val_param);
begin
  p^.a := 0;
  p^.b := 0;
end;
