{ Golden: a word of a non-negative subrange compared with a sum computed
  in 32 bits: zero-extended, beside an `integer` and inside the sum
  (codegen-patterns 7.1, "Mixed widths and signs", and the `0..100` entry;
  gprlib gap 96, bead domain-pascal-tyuj).  /lib/gprlib 0x21740 `clr.l D3;
  move.w D0,D3 ... cmp.l D5,D3; sle`; /lib/dialoglib heap_$get 0xFB5A;
  /lib/streams pty_$putp 0x292EA. }
module nonneg_widened;

type
  plane_t = 0..31;

procedure nw_$integer(in plane: plane_t; in n: integer; out a: boolean);
begin
  a := plane <= n - 1;
end;

procedure nw_$both(in n, m: plane_t; out a: boolean);
begin
  a := m <> n + 1;
end;
