{ Execution test (ref "For", p. 4-89): a loop whose bound is a quotient less
  one, `for i := 0 to n div 4 - 1', runs no times when the quotient is 0.
  The bound is compared at its own value: an unsigned bound of -1 would run
  it 65536 times or more (the last loop of AST_$ALLOCATE_PAGES, whose count
  may be 0).

  call: ELD_$U w:0 -> w
  call: ELD_$U w:3 -> w
  call: ELD_$U w:4 -> w
  call: ELD_$U w:11 -> w
  call: ELD_$S w:0 -> w
  call: ELD_$S w:9 -> w
  call: ELD_$L l:0 -> w
  call: ELD_$L l:3 -> w
  call: ELD_$L l:12 -> w
  call: ELD_$P @w:0 -> w
  call: ELD_$P @w:8 -> w
  expect:
    => 0
    => 0
    => 1
    => 2
    => 0
    => 2
    => 0
    => 0
    => 3
    => 0
    => 2
}
module eld;
%include 'exec.ins.pas';

type
  count_t = 0..65535;

function eld_$u(n: count_t): integer; options(val_param);
var i, k: integer;
begin
  k := 0;
  for i := 0 to n div 4 - 1 do k := k + 1;
  eld_$u := k;
end;

function eld_$s(n: integer): integer; options(val_param);
var i, k: integer;
begin
  k := 0;
  for i := 0 to n div 4 - 1 do k := k + 1;
  eld_$s := k;
end;

function eld_$l(n: integer32): integer; options(val_param);
var i: integer32; k: integer;
begin
  k := 0;
  for i := 0 to n div 4 - 1 do k := k + 1;
  eld_$l := k;
end;

function eld_$p(in n: count_t): integer;
var i, k: integer;
begin
  k := 0;
  for i := 0 to n div 4 - 1 do k := k + 1;
  eld_$p := k;
end;
