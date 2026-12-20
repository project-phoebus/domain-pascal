{ Golden: codegen-patterns 5.1 "A held word set updated in place" and 7.1
  "Plain `and` and `or`" (bead domain-pascal-4flwg): a set or boolean held
  in a register and changed by its own value is changed there (cc.a88k
  0x24D192 `andi.l #,D2; ori.l #,D2'; cc.m68k registers_consumed_by_object
  0xED098 `or.l D5,D2', is_same 0xB9E82 `or.b D0,D2'). }
module held_set_updates;
type
  s_t = set of 0..31;

procedure sink(s: s_t; b: boolean); options(val_param); extern;
function more(n: integer): boolean; options(val_param); extern;

procedure run(s, t: s_t; n: integer); options(val_param);
var
  f: s_t;
  b: boolean;
begin
  f := s;
  b := more(1);
  sink(f, b);
  f := f - [18, 27] + [29];
  b := b or more(n);
  sink(f, b);
  f := f + t;
  b := b and more(2);
  sink(f, b);
end;
