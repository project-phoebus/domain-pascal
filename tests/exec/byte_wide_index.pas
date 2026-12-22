{ Execution test (bead domain-pascal-b6dxo): a byte as the index of an
  array whose bounds times the element size do not fit in 16 bits
  (/sys/dm/dm et_case 0x19EBE `clr.w D1; move.b (213,A5),D1; mulu.w
  #1312,D1'): a packed field, a subrange variable and a character, above
  127 too, read and written.

  call: BWI_$RUN
  dpc: --compiler-revision=8.7.127
  expect:
    200
    3
    65
    200
    7
}
module byte_wide_index;
%include 'exec.ins.pas';
type
  id_t = packed record
    gen: 0..255;
    no: 0..255;
  end;
  item_t = array[1..656] of integer;
  items_t = array[1..200] of item_t;
  chars_t = array[chr(0)..chr(255)] of item_t;
define bwi_$run;
var
  (bwi_items) items: items_t;

procedure put(in id: id_t; in out t: items_t; in v: integer);
begin
  t[id.no][1] := v;
end;

function get(in id: id_t; in t: items_t): integer;
begin
  get := t[id.no][1];
end;

function by_char(in c: char; in t: univ chars_t): integer;
begin
  by_char := t[c][656];
end;

procedure bwi_$run;
var
  id: id_t;
  i: integer;
  b: 0..255;
begin
  for i := 1 to 200 do begin
    items[i][1] := i;
    items[i][656] := i;
  end;
  id.gen := 255;
  id.no := 200;
  exec_$logv_l(get(id, items));
  id.no := 3;
  exec_$logv_l(get(id, items));
  exec_$logv_l(by_char(chr(64), items));
  b := exec_$id_w(200);
  exec_$logv_l(items[b][656]);
  id.no := 200;
  put(id, items, 7);
  exec_$logv_l(items[200][1]);
end;
