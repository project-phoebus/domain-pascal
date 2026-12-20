{ Golden: docs/register-model.md, part C: a use at the end of a block that
  falls into a label costs no load (`ends_basic_block'), Rev 8.89.  After
  cc.a88k CONSIDER_ALL_USES 0x287150, whose registers are these: e and i in
  A2, n and jn in A3, lts in A4, j in A0, mark in D2, orig in D3, list in
  D4.  Bead domain-pascal-e5akw. }
module block_end_rev889;
type
  l_p = ^l_t;
  i_p = ^i_t;
  j_p = ^j_t;
  l_t = record
    f: integer32;
    refs: i_p;
    mark: integer32;
    next: l_p;
    jl: j_p;
  end;
  i_t = record
    link: i_p;
    a, b: l_p;
  end;
  j_t = record
    next: j_p;
    instr: i_p;
  end;

procedure add(var list: l_p; o: l_p; l: l_p); options(val_param, extern);

function all(var list: l_p; lts: l_p; orig: l_p; mark: integer32): boolean;
  options(val_param); internal;
var
  e, n: l_p;
  j, jn: j_p;
  i: i_p;
begin
  if lts^.refs = nil then begin
    all := true;
    return;
  end;
  lts^.mark := mark;
  if lts <> orig then
    if lts^.refs^.link <> nil then
      add(list, orig, lts);
  if lts^.f <> 0 then begin
    e := lts^.next;
    while e <> nil do begin
      n := e^.next;
      if e^.mark <> mark then begin
        e^.mark := mark;
        add(list, orig, e);
      end;
      e := n;
    end;
    j := lts^.jl;
    while j <> nil do begin
      jn := j^.next;
      i := j^.instr;
      if i^.a^.mark <> mark then begin
        i^.a^.mark := mark;
        if not all(list, i^.b, orig, mark) then begin
          all := false;
          return;
        end;
      end;
      j := jn;
    end;
  end;
  all := true;
end;

function entry(var list: l_p; l: l_p): boolean; options(val_param);
begin
  entry := all(list, l, l, 1);
end;
