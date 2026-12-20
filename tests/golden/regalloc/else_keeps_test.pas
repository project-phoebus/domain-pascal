{ An else part reads the register its test loaded or an earlier store
  left, though the then part made a call: only the branch leads there
  (docs/register-model.md F4; DIR_$FIX_DIR 0xE53EEC `move.l D0,(A3)`,
  DBUF_$INVALIDATE's token; bead domain-pascal-f7nf8).  A `tst` there
  reads memory (XNS_IDP_$OPEN 0xE187FA). }
module else_keeps_test;

type
  rec_t = record
    a: integer;
    b: integer;
    s: integer32;
  end;

function lock(var l: integer32): integer; options(val_param); extern;
procedure unlock(var l: integer32; t: integer); options(val_param); extern;
procedure work(var x: rec_t); options(val_param); extern;

var
  l: integer32;

procedure status(var x: rec_t; out o: integer32);
var
  s: integer32;
begin
  s := x.s;
  work(x);
  if (s = 16#F0003) or else (s = 16#E000D) then
    work(x)
  else
    o := s;
end;

procedure token(var x: rec_t);
var
  t: integer;
begin
  t := lock(l);
  if x.a <> 0 then begin
    unlock(l, t);
    work(x);
  end
  else begin
    unlock(l, t);
    x.b := 0;
  end;
end;

procedure tested(var x: rec_t);
begin
  if x.a = 3 then
    work(x)
  else if x.a <> 0 then
    x.b := 0;
end;
