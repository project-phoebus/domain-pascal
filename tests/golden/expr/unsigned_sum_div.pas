{ Golden: codegen-patterns 8 ("The sign"); ../source finding 787.  A
  `div' of an unsigned sum or product (of unsigned values and
  non-negative constants) is unsigned, though the sum's language type is
  a signed integer (Uncertain: 9 sites, 2 against, see codegen-patterns):
  - an unsigned sum divided: `M$DIU' (PMAP_$PURIFIER_L 0xE1404E..
    0xE1405E `(page_count + 11) div 12', `M$DIU$LLW'; here by a longword
    constant, as the word divisor's pad scheduled into a computed
    operand is best effort, codegen-patterns 12.4 R9);
  - an unsigned product divided: `M$DIU' (MST_$INIT 0xE30C9E..0xE30CAC
    `(pages * 10) div 100');
  - by a power of two: signed, `bpl; add; asr.l' (NET_IO_$COPY_PACKET
    0xE0E538 `(data_len + 1023) div 1024'), where `rshft' of the sum is
    `lsr.l' (DXM_$ADD_CALLBACK 0xE17016; bead domain-pascal-svvnl);
  - a `mod' by a power of two keeps its operands' own types: signed for
    an unsigned sum (SMD_$LOC_EVENT 0xE6E9EC..0xE6E9FE `(head + 255) mod
    256', `M$OIS$WLW'); by anything else an unsigned sum is taken
    unsigned (DIR_$OLD_RECLAIM_BLOCK 0xE54E94 `(h + 1) mod buckets',
    `M$OIU$WLW'), and a shift of an unsigned value counts as one
    (PACCT_$CLOCK_TO_COMP 0xE5AA64, `M$DIU$LLW'; bead
    domain-pascal-7he2z). }
module unsigned_sum_div;
type
  linteger = 0..2147483647;
  uword = 0..65535;
var
  count: extern linteger;
  pages: extern linteger;
  size: extern uword;
  head: extern uword;
  q: extern linteger;
  n: extern uword;
procedure purify;
begin
  q := (count + 11) div 100000;
end;
procedure ten_percent;
begin
  q := (pages * 10) div 100000;
end;
procedure words;
begin
  n := (size + 1023) div 1024;
  n := rshft(size + 3, 2);
end;
procedure previous;
begin
  q := (head + 255) mod 100000;
end;
procedure shifted;
begin
  q := (lshft(count div 4, 4) + size) div 100000;
end;
