{ A pointer that is an array's element (codegen-patterns 5.2, "A pointer
  element dereferenced"; bead domain-pascal-zk2ef): dereferenced through the
  element's address at any displacement, APP_$RECEIVE 0xE0085C `lea
  (0,A0,D0.l),A1; movea.l (-4,A1),A4', MSG_$$SEND 0xE0DAC6 `lea
  (0,A0,D0.l),A1; movea.l (A1),A2'; assigned, the same at a displacement other
  than 0, AREA_$FREE_SEGMENTS 0xE086AA `lea (0,A5,D4.w),A2; movea.l
  (104,A2),A2', and direct at 0, AST_ 0xE02132 `movea.l (0,A5,D0.w),A2'; its
  whole target by address, NET_IO_$CLEANUP_NIL 0xE74EF4 `lea (0,A1,D1.w),A1;
  move.l (A1),-(SP)'. }
module pointer_elements;

type
  rec_p = ^rec_t;
  rec_t = record
    next: rec_p;
    n: integer;
    flags: integer;
    end;
  ix_t = 0..7;

var
  pe_$ports: extern array [0..7] of rec_p;
  pe_$socks: extern array [1..8] of rec_p;

var
  zero: static array [0..7] of rec_p;
  tab: static array [0..7] of rec_p;

procedure pe_$use(in r: rec_t); extern;

procedure pe_$deref(i: ix_t; j: ix_t);
  options(val_param);
begin
  pe_$ports[i]^.n := 1;
  pe_$socks[j]^.n := 2;
end;

procedure pe_$walk(i: ix_t; var total: integer);
  options(val_param);
var
  p: rec_p;
begin
  p := tab[i];
  while p <> nil do begin
    total := total + p^.n;
    p := p^.next;
  end;
end;

procedure pe_$walk0(i: ix_t; var total: integer);
  options(val_param);
var
  p: rec_p;
begin
  p := zero[i];
  while p <> nil do begin
    total := total + p^.n;
    p := p^.next;
  end;
end;

procedure pe_$whole(i: ix_t);
  options(val_param);
begin
  pe_$use(pe_$ports[i]^);
end;
