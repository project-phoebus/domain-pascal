{ Execution test (bead domain-pascal-ia936): Rev 8.89 addresses a static that
  ends past 32K of the unit's data absolutely, from its first byte: its
  scalars, its elements by a constant and by an index on both sides of 32K,
  in a loop, and its address, with the small statics before and after it.

  call: PAST32_$RUN
  dpc: --compiler-revision=8.89
  expect:
    3
    2
    11
    7000
    29
    0
    7058
    1
    77
}
module past_32k_rev889;
%include 'exec.ins.pas';
type
  entry_t = record v: integer32; w: array [1..8] of integer32; end;
  entryp = ^entry_t;
var
  depth: integer32 := 2;
  table: record
    next: integer;
    last: integer32;
    e: array [0..1200] of entry_t;
  end;
  tail: integer32 := 77;

procedure put(k: integer32; v: integer32); options(val_param); internal;
begin
  table.last := table.last + 1;
  table.e[k].v := v;
  table.e[k].w[8] := v + 1;
end;

procedure past32_$run;
var
  i: integer32;
  s: integer32;
  q: entryp;
begin
  table.last := 0;
  table.next := 11;
  for i := 0 to 1200 do
    table.e[i].v := 0;
  depth := depth + 1;
  put(5, 29);
  put(1150, 7000);
  exec_$logv_l(depth);
  exec_$logv_l(table.last);
  exec_$logv_l(table.next);
  exec_$logv_l(table.e[1150].v);
  exec_$logv_l(table.e[5].v);
  exec_$logv_l(table.e[1151].v);
  s := 0;
  for i := 0 to 1200 do
    s := s + table.e[i].v;
  exec_$logv_l(s + 29);
  q := addr(table.e[1150]);
  exec_$logv_l(ord(q^.w[8] = 7001));
  exec_$logv_l(tail);
end;
