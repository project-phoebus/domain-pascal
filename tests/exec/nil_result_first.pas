{ A function's pointer result set to nil and set again before any path or
  use: both stores are made in the result's frame slot
  (/usr/apollo/bin/lbr2ar fsm_$alloc_data_rec 0x11244 `clr.l (-16,A6)`,
  0x11296, 0x112A4; codegen-patterns 3, bead domain-pascal-se6xu).

  call: NIL_RESULT_FIRST -> l
  expect:
    => 111
}
module nil_result_first;

type
  rec_ptr_t = ^rec_t;
  rec_t = record
    next: rec_ptr_t;
    data: array[1..8] of integer;
  end;

var
  a, b: rec_t;
  calls: integer;

function check(p: rec_ptr_t): rec_ptr_t; options(val_param);
begin
  calls := calls + 1;
  check := p^.next;
end;

{ The address of a field, after a call. }
function first_data(h: rec_ptr_t): univ_ptr; options(val_param);
var
  p: rec_ptr_t;
begin
  first_data := nil;
  p := check(h);
  first_data := addr(p^.data);
  calls := calls + 1;
end;

{ A variable, and a third value on one path only. }
function pick(h: rec_ptr_t; again: boolean): rec_ptr_t; options(val_param);
begin
  pick := nil;
  pick := h^.next;
  if again then begin
    calls := calls + 1;
    pick := nil;
  end;
end;

function nil_result_first: integer32;
var
  n: integer32;
begin
  a.next := addr(b);
  b.next := nil;
  calls := 0;
  n := 0;
  if first_data(addr(a)) = addr(b.data) then
    n := n + 1;
  if calls = 2 then
    n := n + 10;
  if (pick(addr(a), false) = addr(b)) and then (pick(addr(a), true) = nil) then
    n := n + 100;
  nil_result_first := n;
end;
