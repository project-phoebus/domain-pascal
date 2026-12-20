{ codegen-patterns 7.1 ("A test right after a store" and "A variable
  loaded for the second compare") and 12.4 (a compare next to its
  branch); beads domain-pascal-stuk, domain-pascal-3mbm,
  domain-pascal-si9z.

  - reply: the status stored through the parameter's pointer, the branch
    on the store's flags (ACL_$COPY 0xE493A6 `move.l (-180,A6),(A2);
    bne.w').
  - field: with a displacement the kernel does either; tested again
    (0xE160CA).
  - grow: `x' tested, then compared with a variable: loaded first
    (AREA_$GROW 0xE08BFA `move.w (10,A6),D0; beq.s; cmp.w (1506,A5),D0').
  - element: the element's address formed before the `tst', which stays
    next to its branch (BAT_$DISMOUNT 0xE3B92A `lea (0,A5,D0.w),A2; tst.b
    D3; bmi.w'). }
module stflagp;

type
  idx_t = 0..63;
type
  rec = record a, b: integer32; end;
  ent = record k: integer; v: array[1..9] of integer; end;
var
  lim: integer;
  tab: array[0..9] of ent;
procedure ask(r: univ_ptr); val_param; extern;
procedure use(var e: ent); extern;

procedure reply(var st: integer32; var n: integer);
var r: integer32;
begin
  ask(addr(r));
  st := r;
  if st <> 0 then return;
  n := 1;
end;

procedure field(var q: rec; var n: integer);
var r: integer32;
begin
  ask(addr(r));
  q.b := r;
  if q.b <> 0 then return;
  n := 1;
end;

procedure grow(var x: integer; var n: integer);
begin
  if (x <> 0) and then (x <= lim) then n := 1;
end;

procedure element(i: idx_t; b: boolean); val_param;
begin
  with tab[i]: e do begin
    if not b then e.k := 0;
    use(e);
    e.v[1] := 0;
  end;
end;
