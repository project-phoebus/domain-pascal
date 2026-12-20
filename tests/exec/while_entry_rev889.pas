{ Execution test (codegen-patterns 7; bead domain-pascal-s8uke): the entry of
  a `while' whose counter was just moved into its register, Rev 8.89: `ble'
  over the loop.  No pass, one, several, a negative count; a body that
  leaves early; an inner loop.

  call: WE_$SUM w:0 l:0 -> l
  call: WE_$SUM w:0 l:-3 -> l
  call: WE_$SUM w:0 l:1 -> l
  call: WE_$SUM w:0 l:5 -> l
  call: WE_$SUM w:3 l:5 -> l
  call: WE_$NEST l:0 l:4 -> l
  call: WE_$NEST l:3 l:0 -> l
  call: WE_$NEST l:3 l:4 -> l
  dpc: --compiler-revision=8.89
  expect:
    => 0
    => 0
    => 1
    => 15
    => 12
    => 0
    => 300
    => 312
}
module while_entry_rev889;
%include 'exec.ins.pas';

{ n + (n-1) + .. + 1, stopped when the count gets to `stop'. }
function we_$sum(stop: integer; n: integer32): integer32; options(val_param);
var
  k, s: integer32;
begin
  s := 0;
  k := n;
  while k > 0 do begin
    s := s + k;
    if k = stop then
      exit;
    k := k - 1;
  end;
  we_$sum := s;
end;

function we_$nest(n, m: integer32): integer32; options(val_param);
var
  i, j, s: integer32;
begin
  s := 0;
  i := n;
  while i > 0 do begin
    s := s + 100;
    j := m;
    while j > 0 do begin
      s := s + 1;
      j := j - 1;
    end;
    i := i - 1;
  end;
  we_$nest := s;
end;
