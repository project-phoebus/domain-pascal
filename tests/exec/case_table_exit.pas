{ Execution test (bead domain-pascal-abw3r; Reported by ../source, its
  boot shell): a loop with no condition left by `exit` and by `goto` from
  an arm of a jump-table `case`, a parameter used before and after the
  loop but not in it.  The table's entry goes straight to the way out.

  call: CTE_$RUN w:1 -> l
  call: CTE_$RUN w:2 -> l
  warns: best effort
  expect:
    => 1112
    => 1112
}
module cte;
type
  rec_ptr_t = ^rec_t;
  rec_t = record
    kind, count: integer;
    next: rec_ptr_t;
    cell: array[1..1] of ^integer32;
  end;

procedure by_exit(first: rec_ptr_t; base: integer32; out handle: rec_ptr_t);
var
  i: integer;
  rec: rec_ptr_t;
  cell: ^integer32;
begin
  handle := nil;
  rec := first;
  while true do begin
    case rec^.kind of
      0: rec := rec^.next;
      1: begin base := base + 1; rec := rec^.next; end;
      2: begin
        for i := 1 to rec^.count do begin
          cell := rec^.cell[i];
          cell^ := cell^ + base;
        end;
        rec := rec^.next;
      end;
      3: exit;
      otherwise base := 0;
    end;
  end;
  handle := first;
end;

procedure by_goto(first: rec_ptr_t; base: integer32; out handle: rec_ptr_t);
label
  done;
var
  i: integer;
  rec: rec_ptr_t;
  cell: ^integer32;
begin
  handle := nil;
  rec := first;
  repeat
    case rec^.kind of
      0: rec := rec^.next;
      1: begin base := base + 1; rec := rec^.next; end;
      2: begin
        for i := 1 to rec^.count do begin
          cell := rec^.cell[i];
          cell^ := cell^ + base;
        end;
        rec := rec^.next;
      end;
      3: goto done;
      otherwise base := 0;
    end;
  until false;
done:
  handle := first;
end;

function cte_$run(how: integer): integer32; options(val_param);
var
  r: array[0..3] of rec_t;
  i: integer;
  x, t: integer32;
  h: rec_ptr_t;
begin
  x := 100;
  for i := 0 to 3 do begin
    r[i].kind := i;
    r[i].count := 1;
    r[i].next := nil;
    r[i].cell[1] := addr(x);
  end;
  for i := 0 to 2 do
    r[i].next := addr(r[i + 1]);
  h := nil;
  if how = 1 then by_exit(addr(r[0]), 11, h)
  else by_goto(addr(r[0]), 11, h);
  t := x;                               { 112 }
  if h = addr(r[0]) then t := t + 1000;
  cte_$run := t;
end;
