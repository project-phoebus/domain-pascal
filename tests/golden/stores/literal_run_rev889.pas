{ Golden: codegen-patterns 13, "Rev 8.89: a run of constant stores as
  a literal block" (bead domain-pascal-2gdjs): through a pointer, 12 and
  24 bytes copied from literals (cc.m68k type_exp 0x045C64, init_graph
  0x0C7412); 8 bytes stay apart; a run with a byte stays apart
  (COFF_SYM_DMP, cc.a88k 0x0A96E6). }
module literal_run_rev889;
type
  r_t = record
    a, b, c: integer32;
    d, e: integer;
    f, g: integer32;
  end;
  r_ptr_t = ^r_t;
  s_t = record
    v: integer32;
    n, t: integer;
    k, x: char;
  end;
  s_ptr_t = ^s_t;

procedure m1(p: r_ptr_t); options(val_param);
begin
  p^.a := 0;
  p^.b := 0;
  p^.c := 1;
end;

procedure m2(p: r_ptr_t); options(val_param);
begin
  p^.a := 0;
  p^.b := 0;
  p^.c := 0;
  p^.d := 31;
  p^.e := 31;
  p^.f := 0;
  p^.g := 0;
end;

procedure m3(p: r_ptr_t); options(val_param);
begin
  p^.a := 5000;
  p^.b := 6000;
end;

procedure m4(p: s_ptr_t); options(val_param);
begin
  p^.v := 200;
  p^.n := -2;
  p^.t := 0;
  p^.k := chr(103);
  p^.x := chr(1);
end;
