{ Exec: an integer word's bit set, cleared and tested in memory
  (codegen-patterns 8, "One bit set or cleared in memory"; 7.1, "One
  bit"; bead domain-pascal-vxig): the bits of both bytes, through a
  pointer, in a frame local, in an array's element and in a module's
  variable, with the neighbours unchanged.

  call: WB_$RUN w:1 w:0 -> l
  call: WB_$RUN w:2 w:-1 -> l
  call: WB_$RUN w:3 w:0 -> l
  call: WB_$RUN w:4 w:-1 -> l
  call: WB_$RUN w:5 w:0 -> l
  call: WB_$RUN w:6 w:-1 -> l
  call: WB_$RUN w:7 w:128 -> l
  call: WB_$RUN w:7 w:-129 -> l
  call: WB_$RUN w:8 w:32767 -> l
  call: WB_$RUN w:8 w:-32768 -> l
  warns: best effort (not byte-identical)
  expect:
    => 33168
    => 32367
    => 33168
    => 32367
    => 33168
    => 32367
    => 1
    => 0
    => 0
    => 1 }
module wb;

type
  rec_t = record
    before: integer;
    flags: 0..65535;
    after: integer;
  end;
  rec_p = ^rec_t;
  row_t = array[0..3] of 0..65535;

var
  g: rec_t;

procedure set_bits(p: rec_p); options(val_param);
begin
  p^.flags := p^.flags ! 16;
  p^.flags := p^.flags ! 128;
  p^.flags := p^.flags ! 256;
  p^.flags := p^.flags ! 16#8000;
end;

procedure clear_bits(p: rec_p); options(val_param);
begin
  p^.flags := p^.flags & ~16;
  p^.flags := p^.flags & ~128;
  p^.flags := p^.flags & ~256;
  p^.flags := p^.flags & 16#7FFF;
end;

function elements(i: integer; x: integer; on: boolean): integer32; options(val_param);
var
  a: row_t;
  k: integer;
begin
  for k := 0 to 3 do
    a[k] := x & 16#FFFF;
  if on then begin
    a[i] := a[i] ! 16;
    a[i] := a[i] ! 128;
    a[i] := a[i] ! 256;
    a[i] := a[i] ! 16#8000;
  end
  else begin
    a[i] := a[i] & ~16;
    a[i] := a[i] & ~128;
    a[i] := a[i] & ~256;
    a[i] := a[i] & 16#7FFF;
  end;
  if (a[i - 1] <> a[0]) or (a[i + 1] <> a[0]) then
    elements := -1
  else
    elements := a[i];
end;

function wb_$run(what: integer; x: integer): integer32; options(val_param);
var
  r: rec_t;
begin
  r.before := x;
  r.flags := x & 16#FFFF;
  r.after := x;
  g := r;
  case what of
    1: set_bits(addr(r));
    2: clear_bits(addr(r));
    3: begin
         g.flags := g.flags ! 16;
         g.flags := g.flags ! 128;
         g.flags := g.flags ! 256;
         g.flags := g.flags ! 16#8000;
         r := g;
       end;
    4: begin
         g.flags := g.flags & ~16;
         g.flags := g.flags & ~128;
         g.flags := g.flags & ~256;
         g.flags := g.flags & 16#7FFF;
         r := g;
       end;
    5: begin wb_$run := elements(2, x, true); return; end;
    6: begin wb_$run := elements(2, x, false); return; end;
    7: begin
         if (g.flags & 128) <> 0 then wb_$run := 1 else wb_$run := 0;
         return;
       end;
    8: begin
         if (g.flags & 16#8000) <> 0 then wb_$run := 1 else wb_$run := 0;
         return;
       end;
  end;
  if (r.before <> x) or (r.after <> x) then
    wb_$run := -1
  else
    wb_$run := r.flags;
end;
