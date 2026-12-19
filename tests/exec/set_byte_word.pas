{ Exec: operations on a one-byte set and a word set of the same elements
  (codegen-patterns 5.1, "One-byte sets"; bead domain-pascal-gme0): into
  either, compared, and members taken away with a `moveq' mask.  The word
  set's members above 7 do not reach the byte set, and count in a
  comparison.

  call: SBW_$RUN w:1 w:10 w:-253 -> w
  call: SBW_$RUN w:2 w:11 w:256 -> w
  call: SBW_$RUN w:3 w:8 w:259 -> w
  call: SBW_$RUN w:4 w:255 w:0 -> w
  call: SBW_$RUN w:5 w:3 w:-1 -> w
  call: SBW_$RUN w:6 w:3 w:259 -> w
  call: SBW_$RUN w:6 w:3 w:3 -> w
  call: SBW_$RUN w:7 w:3 w:259 -> w
  call: SBW_$RUN w:7 w:7 w:259 -> w
  call: SBW_$RUN w:8 w:243 w:0 -> w
  call: SBW_$RUN w:8 w:4 w:0 -> w
  call: SBW_$RUN w:9 w:5 w:518 -> w
  warns: best effort (not byte-identical)
  expect:
    => -245
    => 259
    => 11
    => 252
    => -16
    => 0
    => 1
    => 1
    => 0
    => 0
    => 1
    => 4 }
module sbw;

type
  w_t = set of 0..15;
  b_t = [byte] set of 0..7;
  opd_t = record
    num: [byte] 0..255;
    r: b_t;
  end;
  opd_p = ^opd_t;
  w_p = ^w_t;

function op(what: integer; o: opd_p; l: w_p): integer; options(val_param);
begin
  op := 0;
  case what of
    1: begin l^ := l^ + o^.r; op := integer(l^); end;
    2: begin l^ := l^ + o^.r * [0, 1]; op := integer(l^); end;
    3: begin o^.r := o^.r + l^ * [0, 1]; l^ := o^.r; op := integer(l^); end;
    4: begin o^.r := o^.r - [0, 1]; l^ := o^.r; op := integer(l^); end;
    5: begin l^ := l^ - [0..3]; op := integer(l^); end;
    6: if o^.r = l^ then op := 1;
    7: if o^.r <= l^ then op := 1;
    8: if o^.r * [2, 3] <> [] then op := 1;
    9: begin o^.r := o^.r * l^; l^ := o^.r; op := integer(l^); end;
  end;
  if o^.num <> 85 then
    op := -1;
end;

function sbw_$run(what, b, w: integer): integer; options(val_param);
var
  o: opd_t;
  l: w_t;
  k: integer;
begin
  o.num := 85;
  o.r := [];
  for k := 0 to 7 do
    if (b & lshft(1, k)) <> 0 then
      o.r := o.r + [k];
  l := w_t(w);
  sbw_$run := op(what, addr(o), addr(l));
end;
