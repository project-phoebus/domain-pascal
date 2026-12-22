{ codegen-patterns 2, "Static data": a user program's statics whose order the
  source states (no --size-class-layout; bead domain-pascal-k4bhg):
  - 8 bytes or more without an initial value at a multiple of 8 (/sys/dm/dm
    main, `what' +80 after 76 bytes);
  - an initialised record too (/sys/mgrs/global/tcp +88);
  - an initialised array at its own alignment (/com/db dump +0xC);
  - an explicit `static' at its own alignment (/sys/dm/dm dmlogin). }
module stored_order_align;
type
  rec_t = record a, b, c: integer32; end;
var
  w0: integer;                                    { 0 }
  plain: array[1..5] of integer;                  { 8 }
  w1: integer;                                    { 18 }
  init_a: array[1..5] of integer := [1, 2, 3, 4, 5];  { 20 }
  init_r: rec_t := [a := 1, b := 2, c := 3];      { 32 }
  w2: integer;                                    { 44 }
  stat: static array[1..9] of char;               { 46 }
  w3: integer;                                    { 56 }

procedure p(out x: integer);
begin
  w0 := 7;
  plain[1] := x;
  w1 := 9;
  init_a[1] := x;
  init_r.a := 11;
  w2 := 13;
  stat[1] := 'a';
  w3 := 15;
end;
