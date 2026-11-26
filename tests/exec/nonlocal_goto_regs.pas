{ Execution test (bead domain-pascal-15kt; aarch64: owner 2026-11-26): a
  non-local `goto` ("Goto", p. 4-97) out of a nested routine that holds
  many values at once, to its enclosing routine, which is called inside
  an expression whose partial value its caller holds across the call.
  The frames left do not restore what they saved; the target routine
  must hand its caller back its registers (on aarch64 it saves every
  callee-saved register for that).

  call: NLGR_$RUN l:5 -> l
  call: NLGR_$RUN l:-3 -> l
  expect:
    => 1480
    => -8548
}
module nlgr;

function nlgr_$id(v: integer32): integer32; options(val_param);
begin
  nlgr_$id := v;
end;

function jumper(k: integer32): integer32; options(val_param);
label 9;
var r: integer32;
  procedure deep(n: integer32); options(val_param);
  var x: integer32;
  begin
    x := n * 2 + (n * 3 + (n * 4 + (n * 5 + (n * 6 + (n * 7 + nlgr_$id(n))))));
    r := x;
    if n > 0 then goto 9;
    r := r - 1;
  end;
begin
  r := 0;
  deep(k);
  r := r * 10;
9:
  jumper := r;
end;

function nlgr_$run(a: integer32): integer32; options(val_param);
begin
  nlgr_$run := a * 7 + jumper(a) * 10 + a * 11 - nlgr_$id(a) * 2;
end;
