{ Locals and parameters passed by address, held in registers between the
  calls (codegen-patterns 12.5, "Locals passed by address"; bead
  domain-pascal-cjlr4).

  - `late`: read back right after the call, in the order of the pushes,
    before the result is tested (NAME_$DROP 0xE4A2E8 `move.w (-12,A6),D2;
    tst.b D0`); `after_result`: but after a result's own store
    (KBD_$GET_CHAR_AND_MODE 0xE724F6 `move.b D0,D2; move.w (-6,A6),D0`).
  - `taken_over`: a read-back copied once gives its register to the copy
    (NETWORK_$GETHDR 0xE0F3B0 `move.l (-4,A6),D0; lsl.l #8,D0`).
  - `stored`: an assigned one is stored before the pushes (AST_$PURIFY
    0xE05B28 `move.w D5,(12,A6)`).
  - `in_place`: a value only passed on is stored in the slot itself, the
    one that comes back read into a register (RING_$RCV_FROM_UNIT_PRIV
    0xE7624A `clr.l (-28,A6)`, 0xE7626C `move.l (-28,A6),D0`). }
module byref_locals;

procedure getw(out a, b: integer); extern;
function getf(out a: integer): boolean; val_param; extern;
procedure getl(var a: integer32); extern;

var
  ch: boolean;

procedure late(var r: integer);
var
  a, b: integer;
begin
  getw(a, b);
  if a = 3 then r := b + a;
end;

procedure after_result(var r: integer);
var
  b: integer;
begin
  ch := getf(b);
  r := b + 2;
end;

procedure taken_over(out r: integer32);
var
  x: integer32;
begin
  getl(x);
  r := lshft(x, 10);
end;

procedure stored(w: integer32; var r: integer32); val_param;
begin
  w := w & 16#fffff;
  r := w;
  getl(w);
  r := w + 1;
end;

procedure in_place(k: integer; var n: integer32); val_param;
var
  x: integer32;
begin
  if k <> 0 then x := n else x := 0;
  getl(x);
  n := x + 1;
end;
