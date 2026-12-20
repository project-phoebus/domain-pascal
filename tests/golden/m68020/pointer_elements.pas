{ data/pointer_elements on an MC68020 (codegen-patterns 5.2, "A pointer
  element dereferenced"; bead domain-pascal-zk2ef): dereferenced through `lea'
  there too, the index shifted, SAU7 0x3C40F5DE `lsl.l #2,D0; lea
  (0,A0,D0.l),A1; movea.l (A1),A2'; assigned, directly at any displacement,
  0x3C409530 `movea.l (104,A5,D4.w),A2'. }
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
