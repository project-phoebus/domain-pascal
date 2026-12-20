{ Golden: codegen-patterns 7.1, "Rev 8.89's cross-jumping": the ends of two
  arms that are equal loops are one, Rev 8.89: cc.m68k cc_walk_it 0x0664EE
  `bra' into the body at 0x0664FE (`f': the counts differ, the bodies are
  one); pool_strings 0x06DB7E, 0x06DB9A into 0x06DBB6 (`g').  Bead
  domain-pascal-kwb5i. }
module equal_loops_rev889;
type
  s_t = record
    n: integer;
    k: integer;
    p: array [1..9] of integer32;
  end;
  s_p = ^s_t;

procedure out(p: integer32); options(val_param, extern);
procedure nam(p: integer32); options(val_param, extern);

procedure f(r, q: s_p); options(val_param);
var
  i: integer;
begin
  if r^.k = 3 then
    for i := 1 to q^.n do
      out(r^.p[i])
  else
    for i := 1 to r^.n do
      out(r^.p[i]);
end;

procedure g(r: s_p); options(val_param);
var
  i: 0..65535;
begin
  case r^.k of
    0: begin
      nam(1);
      for i := 1 to r^.n do
        out(r^.p[i] + 1);
    end;
    1: begin
      nam(2);
      for i := 1 to r^.n do
        out(r^.p[i]);
    end;
    2: begin
      nam(3);
      for i := 1 to r^.n do
        out(r^.p[i]);
    end;
    otherwise
      nam(4);
  end;
end;
