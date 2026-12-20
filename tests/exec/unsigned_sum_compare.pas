{ Execution test: a longword sum of unsigned values past 16#7FFFFFFF is
  ordered unsigned (codegen-patterns 5, "Signedness of results";
  DIR_$DO_OP_DIR_READU 0xE4DA88; bead domain-pascal-o0h7y).

  call: USC_$LONG l:1073741824 l:2147483647 w:0
  call: USC_$LONG l:5 l:2147483647 w:3
  call: USC_$LONG l:5 l:12 w:3
  call: USC_$NESTED w:65535 w:65535 w:65535
  call: USC_$NESTED w:1 w:2 w:8
  expect:
    mark 1
    mark 2
    mark 1
    mark 3
    mark 4
}
module unsigned_sum_compare;
%include 'exec.ins.pas';

type
  pinteger = 0..65535;
  linteger = 0..16#7FFFFFFF;

procedure usc_$long(l, m: linteger; a: pinteger); options(val_param);
begin
  if l * 2 + a > m then exec_$mark(1) else exec_$mark(2);
end;

procedure usc_$nested(a, b, c: pinteger); options(val_param);
begin
  if a + b + 4 > c then exec_$mark(3) else exec_$mark(4);
end;
