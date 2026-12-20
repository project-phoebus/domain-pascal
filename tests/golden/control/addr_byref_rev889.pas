{ Golden: docs/register-model.md, part C: a by-address parameter whose
  address `addr' takes stays in its slot, Rev 8.89: cc.a88k MEM_$OPEN_POOL
  0x6B134, `pname' read three times from (12,A6); c_syntax's DECLARATION
  reads (16,A6) 24 times.  A part passed by address (`keep') does not
  count.  Bead domain-pascal-e5akw. }
module addr_byref_rev889;
type
  r_t = record
    a: integer32;
    b: integer32;
  end;

procedure q(var x: integer32); options(val_param, extern);
procedure v(x: univ_ptr); options(val_param, extern);

procedure slot(var r: r_t); options(val_param);
begin
  v(addr(r.b));
  r.b := 1;
  v(addr(r));
end;

procedure keep(var r: r_t); options(val_param);
begin
  q(r.b);
  r.b := 1;
  q(r.a);
end;
