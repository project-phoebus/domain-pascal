{ Exec: a counted loop's pass counter in its word of the frame where the
  registers run out (codegen-patterns 2, "A loop's counter";
  DIR_$ALLOC_SPLIT_PAGE 0xE4ECD6 `move.w #31,(-0x7c,A6)', VTOC_$FREE_
  INDIRECT; bead domain-pascal-mc2p): two loops after each other on one
  word, a loop in a loop on the next, a bound known at run time (also 0),
  `downto', `exit' and `next', the locals beside the counters unharmed.

  call: CF_$NEST w:3 w:4 -> l
  call: CF_$SEQ w:5 -> l
  call: CF_$SEQ w:0 -> l
  call: CF_$LEAVE w:7 -> l
  warns: best effort (not byte-identical)
  expect:
    => 24017
    => 1288
    => 1268
    => 1212
}
module counter_in_frame;

procedure use(var x: integer32); options(internal);
begin
  x := x + 1;
end;

function cf_$nest(n, m: integer): integer32; options(val_param);
var
  a, b, c, d, e, f, g, h, i, j, k: integer32;
  x: array[1..4] of integer32;
  p, q: integer;
begin
  a := 1; b := 2; c := 3; d := 4; e := 5; f := 6; g := 7; h := 8;
  k := 0;
  x[1] := 10; x[2] := 20; x[3] := 30; x[4] := 40;
  for p := 1 to n do begin
    a := a + b; b := b + c; c := c + d;
    for q := 1 to m do begin
      d := d + e; e := e + f; f := f ! g; g := g + h;
      h := h & 16#FF;
      k := k + x[q] + a;
    end;
    use(k);
    h := h + a + d;
  end;
  cf_$nest := a + b + c + d + e + f + g + h + k + x[1] + x[4];
end;

function cf_$seq(n: integer): integer32; options(val_param);
var
  a, b, c, d, e, f, g, h, k: integer32;
  p, q: integer;
  near: integer;
begin
  near := 1234;
  a := 1; b := 2; c := 3; d := 4; e := 5; f := 6; g := 7; h := 8; k := 0;
  for p := 1 to n do begin
    a := a + b; b := b ! c; c := c + d; d := xor(d, e); e := e + f;
    f := f ! g; g := g + h; h := h ! a; k := k + p;
  end;
  for q := 10 downto 1 do begin
    h := h ! a; a := xor(a, b); b := b + c - d; c := c & 16#1F; d := d + 1;
    e := xor(e, f); f := f + g - h; g := g & 16#3F; k := k + 1 + q - q;
  end;
  cf_$seq := (a + b + c + d + e + f + g + h) - (a + b + c + d + e + f + g + h)
    + k + near + (d & 16#7F) + (c & 16#1F) + g;
end;

function cf_$leave(n: integer): integer32; options(val_param);
var
  a, b, c, d, e, f, g, h, k: integer32;
  p, q: integer;
begin
  a := 1; b := 2; c := 3; d := 4; e := 5; f := 6; g := 7; h := 8; k := 1000;
  for p := 0 to n do begin
    a := a + b; b := b ! c; c := c + d; d := xor(d, e); e := e + f;
    f := f ! g; g := g + h; h := h ! 1;
    if odd(p) then next;
    for q := 1 to 6 do begin
      if q > 4 then exit;
      k := k + q + p;
      a := a ! d; d := d & 16#FF; e := e + 1;
    end;
  end;
  cf_$leave := k + (a & 3) + (b & 7) + (c & 15) + (d & 31) + (e & 63)
    + (f & 3) + (g & 127) + (h & 3);
end;
