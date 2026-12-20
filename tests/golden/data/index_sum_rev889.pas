{ Rev 8.89: a constant part that takes an index's type past 16 bits makes the
  index a longword (codegen-patterns 5.2, "A variable with a constant part"):
  DOMAIN C 6.9's cc.m68k 0x570A2 `move.w D2,D0; ext.l D0; move.b D4,(-2,A0,
  D0.l)' for `line[i - 1]' and 0x570AE `move.b D4,(-1,A0,D2.w)' for `line[i]'
  by an `integer' (reported by domain-c; bead domain-pascal-1kyph). }
module index_sum_rev889;

type
  line_t = array [1..1024] of char;
  pos_t = 0..1024;

procedure isr_$integer(var line: line_t; i: integer; c: char);
  options(val_param);
begin
  line[i - 1] := c;
  line[i + 1] := c;
  line[i] := c;
end;

{ Every value of the type and of the sum fits: a word. }
procedure isr_$small(var line: line_t; i: pos_t; c: char);
  options(val_param);
begin
  line[i + 1] := c;
  line[i] := c;
end;
