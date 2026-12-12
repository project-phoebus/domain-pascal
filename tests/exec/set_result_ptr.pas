{ Execution test (../source's /lib/streams gap 17): a function returning
  a set of one longword or one word, called through a routine pointer,
  its result in D0 as from a direct call (ios_$inq_flags: `jsr (A4);
  addq.w #8,SP; move.l D0,D2').

  call: SET_RESULT_PTR_$RUN @w:3
  call: SET_RESULT_PTR_$RUN @w:20
  expect:
    1
    0
    1
    1
    0
    1
    1
    0
}
module set_result_ptr;
%include 'exec.ins.pas';

define set_result_ptr_$run;

type
  ls_t = set of 0..31;
  ws_t = set of 0..15;
  lf_t = ^function(in k: integer): ls_t;
  wf_t = ^function(in k: integer): ws_t;

function lmk(in k: integer): ls_t;
var
  s: ls_t;
begin
  s := [k];
  lmk := s + [30];
end;

function wmk(in k: integer): ws_t;
begin
  if k < 16 then wmk := [k] else wmk := [1];
end;

procedure set_result_ptr_$run(in k: integer);
var
  lf: lf_t;
  wf: wf_t;
  ls: ls_t;
  ws: ws_t;
begin
  lf := addr(lmk);
  wf := addr(wmk);
  ls := lf^(k);
  ws := wf^(k);
  if 3 in ls then exec_$logv_w(1) else exec_$logv_w(0);
  if 20 in ls then exec_$logv_w(1) else exec_$logv_w(0);
  if 30 in ls then exec_$logv_w(1) else exec_$logv_w(0);
  if 3 in ws then exec_$logv_w(1) else exec_$logv_w(0);
end;
