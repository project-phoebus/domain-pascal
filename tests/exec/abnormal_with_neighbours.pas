{ Execution test (bead domain-pascal-5jq9h): a `with's address live across
  a call of an `abnormal' routine is kept in the frame; the locals and the
  other `with's beside it keep their values, whatever a pointer's size.
  dpc: --with-pointer-slots
  link: abnormal_with_neighbours_mark.mod.pas

  call: AWN_$RUN w:3
  expect:
    3
    13
    23
    33
    43
}
module awn;
%include 'exec.ins.pas';

type
  rec_t = record
    n: integer32;
    m: integer32;
  end;
  tab_t = array[1..5] of rec_t;
  tab_p = ^tab_t;

var
  tab: tab_t;

function awn_$mark: integer32; options(abnormal); extern;

procedure both(p: tab_p; k: integer); options(val_param);
var
  a, b, c: integer32;
begin
  a := k;
  b := k + 10;
  c := k + 20;
  with p^[k] do
    with p^[k + 1]: q do begin
      n := 30;
      q.n := 40;
      if awn_$mark <> 0 then n := 0;
      n := n + k;
      q.n := q.n + k;
      if awn_$mark <> 0 then q.n := 0;
      exec_$logv_l(a);
      exec_$logv_l(b);
      exec_$logv_l(c);
      exec_$logv_l(n);
      exec_$logv_l(q.n);
    end;
end;

procedure awn_$run(k: integer); options(val_param);
begin
  both(addr(tab), k);
end;
