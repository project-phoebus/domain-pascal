{ Execution test (bead domain-pascal-0z7jx, a program's forms): which operands of a
  plain `and'/`or' are evaluated when the right one calls (codegen-patterns
  7.1; ref "And", p. 4-18, "Or", p. 4-134; /etc/netmain 0xB104 and 0xA83C,
  /sys/vtserver 0x83E0).  Each number is the calls made, and 100 more when
  the condition held: first with `on' false, then true.

  dpc: --program-forms
  call: AND_OR_EVALUATED_PROG_$RUN b:0
  call: AND_OR_EVALUATED_PROG_$RUN b:255
  expect:
    0
    0
    1
    100
    0
    0
    0
    0
    1
    100
    1
    1
    1
    1
    1
    101
    101
    101
    1
    101
    101
    101
    101
    100
    1
    101
    102
    102
    101
    101
}
module and_or_evaluated_prog;
%include 'exec.ins.pas';

var
  calls: static integer;
  flag: static boolean;

function yes(k: integer): boolean; options(val_param);
begin
  calls := calls + 1;
  yes := k > 0;
end;

function same(b: boolean): boolean; options(val_param);
begin
  calls := calls + 1;
  same := b;
end;

function num: integer;
begin
  calls := calls + 1;
  num := 3;
end;

{ clears the variable that is the left operand }
function spoil: boolean;
begin
  calls := calls + 1;
  flag := false;
  spoil := true;
end;

procedure note(b: boolean); options(val_param);
begin
  if b then calls := calls + 100;
  exec_$log_w(calls);
  calls := 0;
end;

procedure and_or_evaluated_prog_$run(on: boolean); options(val_param);
var
  r: boolean;
  held: boolean;
begin
  calls := 0;
  { a variable and a boolean function's own result }
  r := false; if on and yes(1) then r := true; note(r);
  r := false; if on and not yes(0) then r := true; note(r);
  r := false; if on or yes(0) then r := true; note(r);
  r := false; if not (on and yes(1)) then r := true; note(r);
  flag := on;
  r := false; if flag and yes(1) then r := true; note(r);
  { the call changes the variable }
  flag := on;
  r := false; if flag and spoil then r := true; note(r);
  held := on;
  r := false;
  while held and yes(1) do begin
    r := true;
    held := false;
  end;
  note(r);
  { a comparison that holds a call }
  r := false; if on and (num >= 3) then r := true; note(r);
  r := false; if on or (num > 3) then r := true; note(r);
  r := false; if not (on and (num = 3)) then r := true; note(r);
  r := false; if (on and (num >= 3)) or else yes(0) then r := true; note(r);
  { both operands call }
  r := false; if same(on) and (num >= 3) then r := true; note(r);
  r := false; if same(on) and yes(1) then r := true; note(r);
  { values }
  r := on and (num >= 3); note(r);
  r := on and yes(1); note(r);
end;
