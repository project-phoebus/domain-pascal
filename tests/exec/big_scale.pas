{ Execution test: an index scaled by a power of two of 2^16 or more,
  `swap; clr.w' and the rest shifted (Reported by ../source: SR10.2
  /com/pst, `clr.l D0; move.w cur,D0; swap D0; clr.w D0; lsl.l #3,D0').
  Computed as the distance between two elements' addresses, so no array
  that large is allocated.
  call: BIG_SCALE_$DIST @w:3 -> l
  call: BIG_SCALE_$DIST @w:1 -> l
  expect:
    => 786432
    => 262144
}
module big_scale;
%include 'exec.ins.pas';

{ The address as an integer32 on the m68k; PtrInt where a pointer is wider
  (tests/exec/aarch64.txt). }
%if _ISP__M68K %then
type
  addr32 = integer32;
%else
%include 'ptrint.ins.pas';
type
  addr32 = PtrInt;
%endif

type
  row = array[0..65535] of integer32;
  big = array[0..7] of row;
  bigp = ^big;

var
  p: bigp;

function big_scale_$dist(in c: integer): integer32;
var a, b: addr32;
begin
  p := nil;
  a := addr32(addr(p^[c]));
  b := addr32(addr(p^[0]));
  big_scale_$dist := a - b;
end;
