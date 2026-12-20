{ A value stored in a frame variable and then pushed, its last use, is
  not held through the call: D0, not a saved register (codegen-patterns
  12.4 R4(c); RING_$START 0xE76892 `move.w D0,(-2,A6); move.w D0,-(SP)`,
  AREA_$REMOTE_SYNC 0xE087EC; bead domain-pascal-gxuzc). }
module stored_then_pushed;

type
  unit_t = record
    state: integer;
    tmask: integer;
  end;

procedure set_hw_mask(unit: integer; mask: integer);
  options(val_param); extern;

procedure start(var u: unit_t);
var
  mask: integer;
begin
  mask := u.tmask ! 16#BF;
  set_hw_mask(u.state, mask);
end;
