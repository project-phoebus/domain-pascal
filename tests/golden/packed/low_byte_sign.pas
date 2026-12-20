{ Golden: codegen-patterns 5.3 "Boolean field, test": a boolean in bit 7 of
  a word that is loaded, here a [device] one, is the sign of its low byte:
  SAU7 PARITY_$CHK 0x3C40C912 `move.w (16,A2),D0; tst.b D0; smi D0`, then
  bit 6 `btst #6`; 0x3C40CA4E `move.w (A0),D2; tst.b D2; bpl` (bead
  domain-pascal-vekkg). }
module low_byte_sign;
type
  reg_t = [device] packed record
      high: 0..255;
      b7: boolean;
      b6: boolean;
      low: 0..63;
    end;
  reg_p = ^reg_t;

function value(p: reg_p): boolean; options(val_param);
begin
  value := p^.b7;
end;

function value6(p: reg_p): boolean; options(val_param);
begin
  value6 := p^.b6;
end;

function branch(p: reg_p): integer; options(val_param);
begin
  branch := 0;
  if p^.b7 then
    branch := 5;
end;
