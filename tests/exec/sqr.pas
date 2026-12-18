{ Execution test (gprlib gap 64, bead domain-pascal-ieo4): `sqr'
  ("Sqr", p. 4-184: "calculates n * n") of an integer: a word, whose
  product is the longword `muls.w' gives (ctm_$find_color row 888); a
  computed longword, evaluated once and pushed twice to M$MIS$LLL (row
  907); a sum of two such calls (the first result kept across the
  second); a longword variable; a word result.  An operand holding a
  `div` by 2 (gprlib gap 76, bead domain-pascal-2z2a; gsr_wide_arc rows
  1264, 1266), negative values rounding toward zero.

  call: SQR_$W w:-3 -> l
  call: SQR_$W w:-32768 -> l
  call: SQR_$L l:10 l:3 -> l
  call: SQR_$L l:-5 l:5 -> l
  call: SQR_$SUM l:1 l:4 l:2 l:7 -> l
  call: SQR_$VAR l:-1000 -> l
  call: SQR_$WS w:-12 -> w
  call: SQR_$IN w:10 w:3 -> l
  call: SQR_$IN w:10 w:-3 -> l
  call: SQR_$OUT w:10 w:3 -> l
  call: SQR_$OUT w:10 w:-4 -> l
  call: SQR_$OUT w:0 w:-2 -> l
  expect:
    => 10
    => 1073741825
    => 49
    => 100
    => 34
    => 1000000
    => 144
    => 81
    => 121
    => 121
    => 64
    => 1
}
module sqr;
define sqr_$w, sqr_$l, sqr_$sum, sqr_$var, sqr_$ws, sqr_$in, sqr_$out;

function sqr_$w(x: integer): integer32; options(val_param);
begin
  sqr_$w := sqr(x) + 1;
end;

function sqr_$l(a, b: integer32): integer32; options(val_param);
begin
  sqr_$l := sqr(a - b);
end;

function sqr_$sum(a, b, c, d: integer32): integer32; options(val_param);
begin
  sqr_$sum := sqr(a - b) + sqr(c - d);
end;

function sqr_$var(n: integer32): integer32; options(val_param);
begin
  sqr_$var := sqr(n);
end;

function sqr_$ws(x: integer): integer; options(val_param);
begin
  sqr_$ws := sqr(x);
end;

function sqr_$in(r, width: integer): integer32; options(val_param);
begin
  sqr_$in := sqr(r - width div 2);
end;

function sqr_$out(r, width: integer): integer32; options(val_param);
begin
  sqr_$out := sqr(r + (width - 1) div 2);
end;
