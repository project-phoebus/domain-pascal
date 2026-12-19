{ Golden: codegen-patterns 8, "Narrowing a computed value": a longword
  expression of variables and constants used as a word is computed in
  words, from the variables' low words.
  - XNS_IDP_$OS_SEND 0xE18302 `add.w (54,A3),D1'; DISK_IO 0xE3D8EA `and.w
    (42,A3),D0' with a mask a `moveq' loads.
  - Reported by domain-c (DOMAIN C 6.9, cc.a88k): 0x25C114 `move.w n+2,D0;
    lsl.w #2,D0; move.w D0,-(SP)', 0x25C1AC `muls.w', 0x25CC88 `addq.w #1;
    lsl.w #2', 0x22CB1A `move.w; lsl.w #5; add.w'.
  - Not with a larger mask: 0xE4F25E `move.l (10,A0),D1; andi.l #1023,D1;
    move.w D1,-(SP)'.  (Nor with a right shift: golden `expr/narrow'.) }
module narrow_low;
type
  rec_t = record a, b: integer32; end;
  rec_p = ^rec_t;
var
  n, m: integer32;

procedure take(size: integer); options(val_param); extern;

procedure nl_$args(p: rec_p); options(val_param);
begin
  take(n * 4);
  take(n * m * 4);
  take((n + 1) * 4);
  take(p^.b & 31);
  take(p^.b & 1023);
end;

procedure nl_$store(slot: integer; out bit: integer); options(val_param);
begin
  bit := slot + n * 32;
end;
