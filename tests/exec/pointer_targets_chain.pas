{ Execution test (bead domain-pascal-g9vw): the target of a pointer field
  passed by address, the record itself reached through a pointer in
  memory, `p^.q^.r^' (codegen-patterns 1.5).
  - the field at an offset that is a multiple of 4: the field pushed,
    `move.l (4,A1),-(SP)' (/lib/gprlib autorefresh 0x209BC);
  - at offset 2: loaded, `movea.l (2,A1),A2; pea (A2)' (/lib/streams
    dir_io 0x166D2);
  - two such arguments of one call;
  - through a by-address pointer parameter, the routine's own (pushed,
    /lib/streams pipe_io 0x285EC) and the enclosing one's (loaded, FILE_
    0xE5EDDE).

  call: POINTER_TARGETS_CHAIN_$RUN
  expect:
    11
    22
    33 11
    12
    23
    13
    14
}
module pointer_targets_chain;
%include 'exec.ins.pas';

type
  leaf_t = record v: integer32; w: integer; end;
  leaf_p = ^leaf_t;
  mid_t = record
    tag: integer32;
    p: leaf_p;
    q: leaf_p;
  end;
  mid_p = ^mid_t;
  top_t = record m: mid_p; end;
  top_p = ^top_t;
  odd_t = packed record
    tag: integer;
    p: leaf_p;
  end;
  odd_p = ^odd_t;
  otop_t = record o: odd_p; end;
  otop_p = ^otop_t;
var
  a, b, c: leaf_t;
  mid: mid_t;
  top: top_t;
  od: odd_t;
  otop: otop_t;

procedure bump(in out x: leaf_t);
begin
  writeln(x.v:1);
  x.v := x.v + 1;
end;

procedure two(in out x: leaf_t; in y: leaf_t);
begin
  writeln(x.v:1, ' ', y.v:1);
end;

procedure work(in t: top_p; in u: otop_p);
begin
  bump(t^.m^.p^);
  bump(u^.o^.p^);
end;

procedure pair(in t: top_p);
begin
  two(t^.m^.q^, t^.m^.p^);
end;

procedure outer(in p: leaf_p);
  procedure inner;
  begin
    bump(p^);
  end;
begin
  bump(p^);
  inner;
end;

procedure pointer_targets_chain_$run;
begin
  a.v := 11;
  b.v := 22;
  c.v := 33;
  mid.p := addr(a);
  mid.q := addr(c);
  top.m := addr(mid);
  od.p := addr(b);
  otop.o := addr(od);
  work(addr(top), addr(otop));
  a.v := a.v - 1;
  pair(addr(top));
  a.v := a.v + 1;
  work(addr(top), addr(otop));
  outer(addr(a));
end;
