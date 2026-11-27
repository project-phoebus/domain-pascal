{ Execution test: Apollo's 1988-10 record alignment rule under
  `--compiler-date` (codegen-patterns 5, "Records raised to longwords";
  Reported by ../source: /com/cmf, /com/rwmt, /com/pst).  pos_t (18 bytes,
  a longword at 0) lies 20 bytes apart in an array and in a record, and a
  copy of one element copies its 18 bytes, leaving the 2 bytes of padding
  after it alone; the element is indexed at run time (the stride 20).  A
  char array after an odd number of bytes stays at the odd offset
  (/com/rwmt's tfp_$vol_info_t.owner at +9; 'Q' logs as 81).  The
  layout is read back through word and char overlays (`univ` parameters,
  by address).

  dpc: --compiler-date=1989-07-28
  call: RULE_1988_$RUN w:3
  expect:
    18
    100
    42
    11
    22
    33
    55
    777
    11
    777
    44
    81
    10
}
module rule_1988;
%include 'exec.ins.pas';

type
  pos_t = record line: integer32; key: array[1..3] of integer32; tag: integer; end;
  out_t = record pos: pos_t; save: pos_t; strm: integer; end;
  tfp_t = record a: integer; b: array[1..6] of char; c: char; d: array[1..14] of char; end;
  words_t = array[1..100] of integer;
  chars_t = array[1..100] of char;

var
  places: array[1..5] of pos_t;
  out: out_t;
  vol: tfp_t;

procedure peek(in v: univ words_t; in k: integer);
begin
  exec_$log_w(v[k]);
end;

procedure poke(var v: univ words_t; in k: integer; in x: integer);
begin
  v[k] := x;
end;

procedure peek_c(in v: univ chars_t; in k: integer);
begin
  exec_$log_c(v[k]);
end;

procedure rule_1988_$run(n: integer); options(val_param);
var i: integer;
begin
  exec_$logv_w(sizeof(pos_t));
  exec_$logv_w(sizeof(places));
  exec_$logv_w(sizeof(out_t));
  for i := 1 to 5 do begin
    places[i].line := i;
    places[i].tag := i * 11;
  end;
  { tag of element k at byte 20 (k - 1) + 16: word 10 (k - 1) + 9 }
  peek(places, 9);
  peek(places, 19);
  peek(places, 29);
  peek(places, 49);
  { the padding after element n (3): bytes 58..59, word 30 }
  poke(places, 30, 777);
  peek(places, 30);
  places[n] := places[1];
  peek(places, 29);
  peek(places, 30);
  { out_t: save at 20, strm at 40 (word 21) }
  out.strm := 44;
  peek(out, 21);
  { tfp_t: d at byte 9 (char 10) }
  vol.d[1] := 'Q';
  peek_c(vol, 10);
  exec_$logv_w(integer(places[n].line) * 10);
end;
