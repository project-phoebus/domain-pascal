{ codegen-patterns 8, "Widening a non-negative subrange": a word of a
  non-negative subrange of `integer' is widened as the unsigned word it
  is, `clr.l D0; move.w (2,A0),D0' (Reported by domain-c: cc.m68k put_name
  0xA7130; ref "Max", p. 4-111), and compared with an `integer' as a word
  (idntk 0x98A0C `cmp.w (16,A2),D2'). }
module widen_0_32767;
type
  r_t = record a: integer; len: 0..32767; end;
  p_t = ^r_t;
procedure use(i: integer32); options(val_param); extern;

procedure wide(p: p_t); options(val_param);
begin
  use(p^.len);
end;

procedure eq(p: p_t; n: integer); options(val_param);
begin
  if p^.len = n then use(1);
end;
