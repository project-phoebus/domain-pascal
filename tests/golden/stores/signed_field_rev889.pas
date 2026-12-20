{ Golden: codegen-patterns 5.3, "Rev 8.89, a signed field within a byte"
  (bead domain-pascal-usjca, reported by domain-c): at the top of the byte
  `move.b M,D0; asr.b #3,D0; ext.w D0' (cc.m68k 0x045B3E, 0x04AFA2), at the
  bottom `lsl.b #4; asr.b #4; ext.w; ext.l' (cc.a88k 0x230A8C), three bits at
  the top into a longword `asr.b #5; ext.w; ext.l' (0x231140). }
module signed_field_rev889;
type
  r_t = packed record
    top: -16..15;
    rest: 0..7;
    hi: 0..15;
    low: -8..7;
    top3: -4..3;
    rest5: 0..31;
  end;
  p_t = ^r_t;

function top(p: p_t): integer; options(val_param);
begin
  top := p^.top;
end;

function low(p: p_t): integer32; options(val_param);
begin
  low := p^.low;
end;

function top3(p: p_t): integer32; options(val_param);
begin
  top3 := p^.top3;
end;
