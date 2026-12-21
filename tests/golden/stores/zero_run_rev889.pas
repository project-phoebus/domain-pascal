{ Golden: codegen-patterns 13, "Rev 8.89: a run of constant stores as a
  literal block", the all-zero run (bead domain-pascal-01i9j): more than 8
  bytes through a pointer cleared by `clr.l (An)+' (cc.m68k dominators
  0x0E5C72, build_alias_desc 0x0744EC); 8 bytes stay apart
  (utils_$initialize_lts_hint_pointers, cc.a88k 0x2852CE); a byte ends
  the run; and so do 12 through a `with' record's address (obj_$map, cc.a88k
  0x08BEFE; bead domain-pascal-7x6kp), where a run not all zero is a
  literal block (initialize_stmt_nodes). }
module zero_run_rev889;
type
  r_t = record
    a, b, c, d: integer32;
    w: integer;
    f, g: boolean;
  end;
  r_ptr_t = ^r_t;
  h_t = record n: integer32; p: r_ptr_t; end;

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

procedure z12w(var h: h_t);
begin
  with h.p^ do begin
    b := 0;
    c := 0;
    d := 0;
  end;
end;

procedure c12w(var h: h_t);
begin
  with h.p^ do begin
    b := 0;
    c := 1;
    d := 0;
  end;
end;
