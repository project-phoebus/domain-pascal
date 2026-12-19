{ An enumeration of more than 32 members tested in a constant set of its
  first 32: false for the members beyond; the element evaluated once, a
  function's result too (bead domain-pascal-nzrh).
  call: MM_$RUN
  expect:
    110000
    10100
    1
    0
    3
}
module mm;
%include 'exec.ins.pas';
type
  e_t = (a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15,
         a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28, a29,
         a30, a31, a32, a33, a34, a35, a36, a37);
  s_t = record n: integer; op: e_t; end;
var
  v: static s_t;
  acc: static integer32 := 0;
  calls: static integer := 0;

procedure bit(b: boolean); options(val_param, internal);
begin
  acc := acc * 10;
  if b then acc := acc + 1;
end;

function next_op(k: e_t): e_t; options(val_param, internal);
begin
  calls := calls + 1;
  next_op := succ(k);
end;

procedure probe(k: e_t); options(val_param, internal);
begin
  v.op := k;
  if v.op in [a4, a27..a30] then bit(true) else bit(false);
end;

procedure small(k: e_t); options(val_param, internal);
begin
  v.op := k;
  bit(not (v.op in [a2, a5]));
end;

procedure mm_$run;
begin
  { a36 is member 4 and a37 member 5 of a longword taken modulo 32 }
  probe(a4); probe(a30); probe(a31); probe(a36); probe(a0); probe(a37);
  exec_$log_l(acc);
  acc := 0;
  small(a3); small(a2); small(a34); small(a5); bit(v.op in [a3, a6]);
  exec_$log_l(acc);
  if next_op(a3) in [a4, a30] then exec_$log_l(1) else exec_$log_l(0);
  if next_op(a35) in [a4, a30] then exec_$log_l(1) else exec_$log_l(0);
  if next_op(a29) in [a4, a30] then calls := calls * 1;
  exec_$log_l(calls);
end;
