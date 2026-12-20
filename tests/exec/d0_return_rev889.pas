{ Execution test: functions with d0_return (ref 5.5.10, p. 5-20; bead
  domain-pascal-wdaxo): the pointer comes back where a caller with the
  option expects it, with registers restored after it, from several
  returns, and as a wrapper's own result.

  call: D0R_$ENTRY l:5 -> l
  call: D0R_$EITHER l:1 -> l
  call: D0R_$EITHER l:0 -> l
  call: D0R_$WRAPPER l:7 -> l
  call: D0R_$NONE -> l
  dpc: --compiler-revision=8.89
  expect:
    => 105
    => 11
    => 22
    => 107
    => 1
}
module d0_return_rev889;
type
  r_t = record id: integer32; next: ^r_t; end;
  r_p = ^r_t;
var
  a, b: r_t;

function fill(p: r_p; id, more: integer32): r_p; options(val_param, d0_return);
var e: r_p;
begin
  e := p;
  e^.id := id;
  e^.next := nil;
  e^.id := e^.id + more;
  fill := e;
end;

function pick(n: integer32): r_p; options(val_param, d0_return);
begin
  if n <> 0 then begin
    pick := addr(a);
    return;
  end;
  pick := addr(b);
end;

function again(id: integer32): r_p; options(val_param, d0_return);
begin
  again := fill(addr(b), id, 100);
end;

function none: r_p; options(val_param, d0_return);
begin
  none := nil;
end;

function d0r_$entry(id: integer32): integer32; options(val_param);
var e: r_p;
begin
  e := fill(addr(a), id, 100);
  d0r_$entry := e^.id;
end;

function d0r_$either(n: integer32): integer32; options(val_param);
begin
  a.id := 11;
  b.id := 22;
  d0r_$either := pick(n)^.id;
end;

function d0r_$wrapper(id: integer32): integer32; options(val_param);
var e: r_p;
begin
  e := again(id);
  if e = addr(b) then d0r_$wrapper := b.id else d0r_$wrapper := -1;
end;

function d0r_$none: integer32; options(val_param);
begin
  if none = nil then d0r_$none := 1 else d0r_$none := 0;
end;
