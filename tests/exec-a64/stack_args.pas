{ aarch64 execution test (bead domain-pascal-z796; docs/aarch64.md,
  "Calls"): arguments past x7 follow Apple's arm64 convention, each on
  the stack at its natural size and alignment, so that Pascal and C call
  each other with more than eight small arguments: a call of a C routine
  with twelve value arguments of 4, 2 and 1 bytes, and a Pascal routine
  with twelve called from the C driver (its arguments typed in C).

  call: SA_$OUT
  call: SA_$IN l:1 w:-2 b:3 l:4 w:-5 b:6 l:7 w:-8 b:9 w:-10 b:11 l:-12
  expect:
    1 -2 3 4 -5 6 7 -8 9 -10 11 -12
    1 -2 3 4 -5 6 7 -8 9 -10 11 -12
}
module sa;

type byte_t = 0..255;

procedure exec_$log12(a: integer32; b: integer; c: byte_t; d: integer32; e: integer;
                      f: byte_t; g: integer32; h: integer; i: byte_t; j: integer;
                      k: byte_t; l: integer32); options(val_param); extern;

procedure sa_$out;
begin
  exec_$log12(1, -2, 3, 4, -5, 6, 7, -8, 9, -10, 11, -12);
end;

procedure sa_$in(a: integer32; b: integer; c: byte_t; d: integer32; e: integer;
                 f: byte_t; g: integer32; h: integer; i: byte_t; j: integer;
                 k: byte_t; l: integer32); options(val_param);
begin
  exec_$log12(a, b, c, d, e, f, g, h, i, j, k, l);
end;
