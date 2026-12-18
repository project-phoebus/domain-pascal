{ Execution test (bead domain-pascal-y175): a record function result of 4
  bytes assigned in several places, whole and by fields (gprlib gap 99:
  /lib/gprlib text.pas gpr_status 0x130D0..0x1312E stores the result's
  slot in every arm and loads D0 once after the join, 0x13128 `move.l
  (-8,A6),D0').
  - a field in one arm, the whole in another, in a case and in an if;
  - a `return' after a field assignment, and after a whole one;
  - a whole assignment changed by a field one, and the other way;
  - a call between the assignment and the end;
  - the result assigned by a nested routine; in a loop.

  call: RECORD_RESULT_ARMS_$RUN w:3
  expect:
    101
    102
    7
    11
    7
    201
    0
    202
    9
    1
    3
    3
    2
    5
    40
    303
    8
    0
    6
}
module record_result_arms;
%include 'exec.ins.pas';

type
  st_t = record
    case integer of
      0: (all: integer32);
      1: (hi, lo: integer);
    end;
var
  count: integer32;

function by_case(st: st_t): st_t; options(val_param, internal);
begin
  case st.all of
    1: by_case.all := 101;
    2: by_case.all := 102;
    otherwise by_case := st;
  end;
end;

function by_if(st: st_t): st_t; options(val_param, internal);
begin
  if st.all = 1 then by_if.all := 11
  else by_if := st;
end;

function with_return(st: st_t): st_t; options(val_param, internal);
begin
  if st.all = 1 then begin
    with_return.all := 201;
    return;
  end;
  if st.lo = 2 then begin
    with_return.hi := 0;
    with_return.lo := 202;
    return;
  end;
  with_return := st;
end;

function field_after(st: st_t): st_t; options(val_param, internal);
begin
  field_after := st;
  field_after.hi := 1;
end;

function whole_after(st: st_t): st_t; options(val_param, internal);
begin
  whole_after.hi := 1;
  whole_after := st;
  if st.lo = 2 then whole_after.hi := 3;
end;

procedure tick(n: integer32); options(val_param, internal);
begin
  count := count * 3 + n;
end;

function call_after(st: st_t): st_t; options(val_param, internal);
begin
  call_after := st;
  if st.all = 4 then call_after.all := 40;
  tick(st.all);
end;

function nested(st: st_t): st_t; options(val_param, internal);

  procedure set_it(n: integer32); options(val_param);
  begin
    nested.all := n;
  end;

begin
  nested := st;
  if st.all = 3 then set_it(303);
  tick(1);
end;

function looped(n: integer): st_t; options(val_param, internal);
var
  k: integer;
begin
  looped.all := 0;
  for k := 1 to n do
    if k = 3 then looped.lo := 6;
  tick(2);
end;

procedure show(st: st_t); options(val_param, internal);
begin
  exec_$log_l(st.all);
end;

procedure show2(st: st_t); options(val_param, internal);
begin
  exec_$log_w(st.hi);
  exec_$log_w(st.lo);
end;

procedure record_result_arms_$run(n: integer); options(val_param);
var
  s: st_t;
begin
  count := 0;
  s.all := 1; show(by_case(s));
  s.all := 2; show(by_case(s));
  s.all := 7; show(by_case(s));
  s.all := 1; show(by_if(s));
  s.all := 7; show(by_if(s));
  s.all := 1; show(with_return(s));
  s.hi := 0; s.lo := 2; show2(with_return(s));
  s.all := 9; show(with_return(s));
  s.hi := 0; s.lo := 3; show2(field_after(s));
  s.lo := 2; show2(whole_after(s));
  s.all := 5; show(call_after(s));
  s.all := 4; show(call_after(s));
  s.all := 3; show(nested(s));
  s.all := 8; show(nested(s));
  show2(looped(n));
end;
