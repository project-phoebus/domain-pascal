{ codegen-patterns 3, 12.4 R2 ("A call's result stays in D0"; bead
  domain-pascal-59gz): a local assigned a function's result and not live
  across a call stays in D0, with no copy, tested there with `tst'
  (FLP_ EXCS 0xE3E316 `tst.l D0; beq.s; cmpi.l #0x8001D,D0; beq.s',
  0xE3E29A `tst.l D0; bne.w'; DISK_$WAIT_IO 0xE3CA64); a two-address
  operation works on a copy (0xE01B9C `move.w D0,D1; lsl.w #2,D1').  SAU2
  copies a result into D1 at 26 sites.  And no branch over a `bra'. }
module local_in_d0;
var b: integer; st: integer32;
function chk(w: integer): integer32; options(val_param); extern;
function rd(w: integer): integer; options(val_param); extern;
procedure h(w: integer); options(val_param); extern;

function f(i: integer): integer32; options(val_param);
var s: integer32;
begin
  s := chk(3);
  if (s <> 0) and then (s <> 16#8001D) then st := s;
  f := 0;
end;
function g(i: integer): integer32; options(val_param);
var s: integer32;
begin
  s := chk(i);
  if s <> 0 then begin g := s; return; end;
  h(4);
  s := chk(i + 1);
  if s <> 0 then begin g := s; return; end;
  h(5);
  g := 0;
end;
procedure w(i: integer); options(val_param);
var n: integer;
begin
  n := rd(i);
  if n <> 0 then begin b := b + n; st := st - n; end;
end;
