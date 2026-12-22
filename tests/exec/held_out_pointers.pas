{ Execution test (bead domain-pascal-y6iri): two pointers set by a call
  through `out' parameters in a `while' condition and read in the counted
  loops of its body, beside words set by the same call that are held in
  registers: each pointer is read from its own variable.

  call: HOP_$RUN
  expect:
    3
    6
    30
    4
    20
    11
    1
}
module held_out_pointers;
%include 'exec.ins.pas';
type
  text_t = array[1..8] of char;
  text_ptr_t = ^text_t;
  var_ptr_t = ^var_t;
  var_t = record
    next: var_ptr_t;
    name_len: integer;
    text: array[1..16] of char;
  end;
define hop_$run;
var
  names, values: static text_t;
  pool: static array[1..3] of var_t;
  used: static integer;

function read_entry(out name_p: text_ptr_t; out name_len: integer;
                    out value_p: text_ptr_t; out value_len: integer): boolean;
var i: integer;
begin
  read_entry := false;
  if used >= 2 then return;
  for i := 1 to 8 do begin
    names[i] := chr(i * (used + 1));
    values[i] := chr(10 * i + used);
  end;
  name_p := addr(names);
  value_p := addr(values);
  name_len := 3 + used;
  value_len := 2 - used;
  read_entry := true;
end;

function alloc(in n: integer32): var_ptr_t;
begin
  used := used + 1;
  alloc := addr(pool[used]);
end;

procedure fill;
var
  name_p, value_p: text_ptr_t;
  p, prev: var_ptr_t;
  name_len, value_len, i: integer;
begin
  prev := addr(pool[3]);
  while read_entry(name_p, name_len, value_p, value_len) do begin
    p := alloc(value_len + name_len + 8);
    prev^.next := p;
    prev := p;
    p^.name_len := name_len;
    for i := 1 to name_len do p^.text[i] := name_p^[i];
    for i := 1 to value_len do p^.text[name_len + i] := value_p^[i];
  end;
end;

procedure show(in p: var_ptr_t; in values: integer);
var
  i: integer;
  sum: integer32;
begin
  exec_$logv_l(p^.name_len);
  sum := 0;
  for i := 1 to p^.name_len do sum := sum + ord(p^.text[i]);
  exec_$logv_l(sum);
  sum := 0;
  for i := 1 to values do sum := sum + ord(p^.text[p^.name_len + i]);
  exec_$logv_l(sum);
end;

procedure hop_$run;
begin
  used := 0;
  fill;
  show(addr(pool[1]), 2);
  show(addr(pool[2]), 1);
  exec_$logv_l(ord(pool[1].next = addr(pool[2])));
end;
