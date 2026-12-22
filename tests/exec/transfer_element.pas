{ Execution test (codegen-patterns 1.2; bead domain-pascal-5sdxk): an array
  element under a type transfer of the same size (ref p. 4-197), passed to an
  `in' parameter by address: the element's own address, at a run-time index
  as at a constant one, of an array in the unit's data and of one behind a
  pointer (/sys/spm/spm 0xA530 `lsl.l #2,D4; lea (0,A5,D4.l),A0; pea
  (2196,A0)').  The callee keeps the address; the caller compares it with
  addr's and reads the element it changed afterwards.

  call: TRANSFER_ELEMENT_$RUN
  expect:
    1
    1
    1
    1
    77
    88
}
module transfer_element;

%include 'exec.ins.pas';

type
  long_p = ^integer32;
  p_t = record p: univ_ptr; end;
  p_p = ^p_t;
  arr_t = array[1..33] of long_p;
  arr_p = ^arr_t;

var
  a: arr_t;
  x, y: integer32;
  kept: p_p;

procedure keep(in p: p_t);
begin
  kept := addr(p);
end;

function same(in q: long_p): integer;
var
  l: long_p;
begin
  l := long_p(kept^.p);
  if (l = q) and then (l <> nil) then same := 1 else same := 0;
end;

procedure run_at(i: integer; ap: arr_p); options(val_param);
var
  l: long_p;
begin
  a[i] := addr(x);
  a[i + 1] := addr(y);
  keep(p_t(a[i]));
  exec_$logv_w(same(a[i]));
  a[i] := addr(y);
  exec_$logv_w(same(addr(y)));
  keep(p_t(ap^[i + 1]));
  exec_$logv_w(same(addr(y)));
  ap^[i + 1] := addr(x);
  exec_$logv_w(same(addr(x)));
  a[i]^ := 88;
  l := long_p(kept^.p);
  l^ := 77;
  exec_$logv_l(x);
  exec_$logv_l(y);
end;

procedure transfer_element_$run;
begin
  x := 0;
  y := 0;
  run_at(3, addr(a));
end;
