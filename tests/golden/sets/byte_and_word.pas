{ codegen-patterns 5.1, "One-byte sets": a one-byte set and a word set of
  the same elements in one operation (Reported by domain-c, gap 64; the
  forms checked in the DOMAIN C compiler's cc.a88k; bead
  domain-pascal-gme0):
  - `w + b' 0x27D194 `clr.w D5; move.b (1,A0),D5; or.w D5,(A2)';
  - `w + b * [0, 1]' 0x22A5C8 `clr.w D0; move.b (33,A2),D0; andi.w #3,D0;
    or.w D0,(A0)';
  - `b + w * [0, 1]' 0x22A5D4 `moveq #3,D0; and.b (1,A0),D0; or.b
    D0,(33,A2)', the word set's low byte;
  - `b - [0, 1]', `b + b2 * [0, 1]' 0x22A99E `moveq #-4,D3; and.b
    D3,(1,A4); moveq #3,D0; and.b (1,A1),D0; or.b D0,(1,A4)';
  - `b * [2, 3] <> []' 0x226270 `clr.w; move.b; andi.w #12; beq'. }
module byte_and_word;

type
  r_t = (even, odd, modify, write, read, intend, unc, spare, life, ra, tw, st);
  w_t = set of r_t;
  b_t = [byte] set of even..spare;
  opd_t = record
    num: [byte] 0..255;
    r: b_t;
  end;
  opd_p = ^opd_t;
  lr_t = record
    r: w_t;
  end;
  lr_p = ^lr_t;

procedure seen; extern;

procedure mix(o, o2: opd_p; l: lr_p); options(val_param);
begin
  l^.r := l^.r + o^.r;
  l^.r := l^.r + o^.r * [even, odd];
  o^.r := o^.r + l^.r * [even, odd];
  o^.r := o^.r - [even, odd];
  o^.r := o^.r + o2^.r * [even, odd];
  if o^.r * [modify, write] <> [] then
    seen;
end;
