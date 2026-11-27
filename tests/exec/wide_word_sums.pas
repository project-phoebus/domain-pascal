{ Execution test: Apollo's 8.7(10) compiler computes a word variable plus
  or minus a constant in 32 bits, the word widened by its sign (`move.w;
  ext.l; addq.l; move.w`) or with zeros when unsigned (`clr.l; move.w;
  addq.l; move.w`), and the store keeps the low word (codegen-patterns 8,
  "8.7(10) word sums"; Reported by ../source: /com/rwmt 0x9B52, /com/wbak
  0xC222, /etc/chuvol 0x158A2).  The values are the word sums': 65535 + 1
  stores 0, -32768 - 1 stores 32767.  `ord(c) - k` is widened too
  (`clr.l; move.b; subi.l`), except for a char an enclosing or following
  `if` compares (a word operation, `clr.w; move.b; subi.w`).

  dpc: --compiler-revision=8.7.10
  call: WIDE_WORD_SUMS
  expect:
    mark 0
    mark 32767
    mark 12
    mark 7
    mark 5
}
program wide_word_sums;
%include 'exec.ins.pas';

type pinteger = 0..65535;

var u: pinteger := 65535;
    i: integer := -32768;
    n: integer;
    c: char := '7';

begin
  u := u + 1;
  exec_$mark(u);
  i := i - 1;
  exec_$mark(i);
  n := u + 12;
  exec_$mark(n);
  n := ord(c) - ord('0');
  exec_$mark(n);
  c := '5';
  if (c >= '0') and (c <= '9') then n := ord(c) - ord('0');
  exec_$mark(n);
end.
