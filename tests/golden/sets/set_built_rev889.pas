{ Golden: codegen-patterns 5.1 "Rev 8.89: [k] of a wider member" (bead
  domain-pascal-p7au5): built in the frame and checked when the member's
  type has values beyond the set's bits (lir_$reinitialize cc.a88k
  0x248780; a set of 16, cc.m68k 0xBC6D8); in a register when its type or
  a mask of a word keeps it within (bv_$set cc.a88k 0x224DCE). }
module set_built_rev889;
type
  s32 = set of 0..31;
  s16 = set of 0..15;
  vec_t = array [0..9] of s32;

procedure add(var s: s32; k: integer); options(val_param); internal;
begin
  s := s + [k];
end;

procedure sub16(var s: s16; k: integer); options(val_param); internal;
begin
  s := s - [k];
end;

procedure word_mask(var s: s32; k: integer); options(val_param); internal;
begin
  s := s + [k & 31];
end;

procedure run(var v: vec_t; var w: s16; k: integer); options(val_param);
begin
  add(v[0], k);
  sub16(w, k);
  word_mask(v[2], k);
end;
