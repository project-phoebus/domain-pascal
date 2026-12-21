{ codegen-patterns 3, "A constant result at the exit": a function whose
  only assignment is a constant loads it at its exit, where every `return'
  lands (/lib/gprlib gdm_$$dn3000_cir: the returns of rows 65 and 69 to the
  `clr.l D0' at 0x2445E; /lib/streams sio_close, assigned first).  With a
  second assignment, or a computed value, a `return' goes past it
  (/lib/kslib acl_$add_entry 0x1026A). }
module constant_at_exit;

procedure g(i: integer); options(val_param); extern;

function last(a: integer; var st: integer32): integer32; options(val_param);
begin
  st := 0;
  if a < 0 then return;
  st := 1;
  last := 0;
end;

function first(a: integer): boolean; options(val_param);
begin
  first := false;
  g(1);
  if a < 0 then return;
  g(2);
end;

function computed(a: integer; var st: integer32): integer32; options(val_param);
begin
  st := 0;
  if a < 0 then return;
  computed := st + 1;
end;
