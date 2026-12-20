{ Golden: docs/register-model.md, part C: a body of one statement loads the
  parameters the allocator holds as any other does, Rev 8.89: cc.a88k
  STRINGS_$MEMCPY 0x9A384 and COMPARE_BYTES 0x9A280 `movea.l (12,A6),A3;
  movea.l (8,A6),A2; ..; pea (A3); pea (A2); bsr' (`both'); a pointer by
  value only passed on stays in its slot (`val').  Bead
  domain-pascal-e5akw. }
module one_statement_rev889;
type
  r_t = record
    a, b: integer32;
  end;
  r_p = ^r_t;

procedure move(in out a, b: r_t; n: integer32); options(val_param, extern);
procedure take(p: r_p); options(val_param, extern);

procedure both(in out a, b: r_t; n: integer32); options(val_param);
begin
  move(a, b, n);
end;

procedure val(p: r_p); options(val_param);
begin
  take(p);
end;
