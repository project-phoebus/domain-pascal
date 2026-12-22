{ Execution test (bead domain-pascal-cwvja): the guard of an upward
  `for' over a `linteger' index (0..2147483647; ref "For", p. 4-89),
  unsigned whatever the bounds' types: /sys/dm/dm ins_lines 0x1ED9E
  `cmp.l (40,A1),D0; bhi', PBU2_$WIRE_MAP (SAU7 0x3C46A6EA).  Empty
  ranges of values not below 0 run no pass.  Not run: `0 to 0 - 1', which
  goes to 16#FFFFFFFF on the m68k, as Apollo's code does.
  call: FLG_$RUN l:2 l:4
  call: FLG_$RUN l:4 l:4
  call: FLG_$RUN l:5 l:4
  call: FLG_$RUN l:0 l:0
  call: FLG_$DIFF l:2 l:1
  call: FLG_$DIFF l:1 l:3
  call: FLG_$DOWN l:0 l:0
  call: FLG_$DOWN l:3 l:1
  warns: best effort (not byte-identical): the guard of a `for` loop over a byte or longword index
  expect:
    mark 3
    mark 4
    mark 100
    mark 100
    mark 100
    mark 100
    mark 200
    mark 1
    mark 2
    mark 200
    mark 300
    mark 2
    mark 1
    mark 300
}
module flg;
%include 'exec.ins.pas';
type linteger = 0..2147483647;

procedure flg_$run(top: integer32; last: linteger); options(val_param);
var i: linteger;
begin
  for i := top + 1 to last do exec_$mark(integer(i));
  exec_$mark(100);
end;

procedure flg_$diff(lo: integer32; n: linteger); options(val_param);
var i: linteger;
begin
  for i := lo to n - 1 do exec_$mark(integer(i));
  exec_$mark(200);
end;

procedure flg_$down(n: integer32; last: linteger); options(val_param);
var i: linteger;
begin
  for i := n - 1 downto last do exec_$mark(integer(i));
  exec_$mark(300);
end;
