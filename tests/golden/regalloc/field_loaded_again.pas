{ Rev 8.89: a pointer field used again is kept in its register and the
  next one loaded into another (docs/register-model.md F2;
  OPT_VEC_$PROCESS_LOOP, cc.m68k 0x967C0 `movea.l (56,A2),A0',
  `movea.l (48,A2),A1', `movea.l (40,A0),A1'; domain-c's gap 122, bead
  domain-pascal-07mtr).  After a call or a store it is loaded again.  A
  field taken out with a mask and a shift is kept too, into the else part
  (VARN_FROM_FORTRAN_SYMBOL, cc.a88k 0xAA0C6). }
module field_loaded_again;

type
  n_p = ^n_t;
  n_t = record
    w0: integer;
    kind: integer;
    op: integer32;
    a: n_p;
    b: n_p;
  end;
  q_p = ^q_t;
  q_t = packed record
    nib: 0..15;
    tag: 0..4095;
  end;

var
  r: integer;

procedure out(p: n_p); options(val_param); extern;

procedure twice(s: n_p); options(val_param);
begin
  if s^.kind = 142 then
    if s^.a^.kind = 143 then
      if s^.b^.kind = 144 then
        if s^.a^.b^.kind = 110 then
          out(s);
end;

procedure stored(s: n_p); options(val_param);
begin
  if s^.a^.kind = 143 then
    if s^.b^.kind = 144 then begin
      s^.b^.a := nil;
      s^.a^.kind := 1;
    end;
end;

procedure nibble(q: q_p); options(val_param);
begin
  if q^.nib = 3 then
    r := 10
  else if q^.nib = 5 then
    r := 2;
end;
