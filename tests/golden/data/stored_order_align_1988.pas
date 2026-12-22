{ codegen-patterns 2, "Static data": the rule of `stored_order_align' in a
  unit of April 1988 (/etc/netmain get_data, `rec_times' +272 after +266;
  bead domain-pascal-p2wdt). }
module stored_order_align_1988;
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
