{ Execution test (codegen-patterns 5.1; bead domain-pascal-5x3e4): members
  of a word and of a longword set tested one after another, the later ones
  in the register the first one loaded, with the set or its byte changed
  between in one routine.

  call: WSR_$W @w:0x0208 -> w
  call: WSR_$W @w:0x0008 -> w
  call: WSR_$W @w:0x0010 -> w
  call: WSR_$W @w:0x0018 -> w
  call: WSR_$W @w:0x0000 -> w
  call: WSR_$L @l:0x00081001 -> w
  call: WSR_$L @l:0x80000101 -> w
  call: WSR_$L @l:0x00010000 -> w
  call: WSR_$C @w:0x0100 -> w
  call: WSR_$C @w:0x0000 -> w
  expect:
    => 1
    => 2
    => 3
    => 2
    => 4
    => 13
    => 6
    => 0
    => 5
    => 4
}
module wsr;
%include 'exec.ins.pas';

type
  w_t = set of 0..15;
  l_t = set of 0..31;

function wsr_$w(in s: w_t): integer;
begin
  if 9 in s then wsr_$w := 1
  else if 3 in s then wsr_$w := 2
  else if 4 in s then wsr_$w := 3
  else wsr_$w := 4;
end;

function wsr_$l(in s: l_t): integer;
var n: integer;
begin
  n := 0;
  if 12 in s then begin
    if 0 in s then n := n + 5;
    if 19 in s then n := n + 8;
  end;
  if 31 in s then
    if 8 in s then
      if 0 in s then n := n + 6;
  wsr_$l := n;
end;

function wsr_$c(var s: w_t): integer;
var n: integer;
begin
  n := 0;
  if 8 in s then begin
    s := s + [2];
    if 2 in s then n := 1;
  end;
  if not (2 in s) then s := s + [1];
  if 1 in s then n := n + 4
  else n := n + 4;
  wsr_$c := n;
end;
