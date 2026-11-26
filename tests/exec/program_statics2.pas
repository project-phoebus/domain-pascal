{ Execution test (bead domain-pascal-46wh; codegen-patterns 12.5, "A
  program's own variables"): more of a program's variables held in
  registers.  `i` is only a `for` loop's index (the loop's own register,
  /com/fst's `i`, rldev's `unit`).  `u` is assigned only on one path and
  read under a test of the same condition (/com/fst's `unit`).  `len`,
  written through an `out` parameter by the `while` test's call, is read
  back only there; after the first call, before the loop, its value is
  dead (/com/args's `arg_len`, no read-back after `cl_$get_flag`).  `len`
  is read widened, which holds it as /com/args does.

  link: program_statics2.mod.pas
  call: PROGRAM_STATICS2
  call: PS2_$SUM -> l
  call: PS2_$WIDE_TOTAL -> l
  expect:
    => 623
    => 20
}
program program_statics2;

var i, n, u, len: integer;
    p: boolean;

procedure ps2_$add(in x: integer); extern;
procedure ps2_$wide(in x: integer32); extern;
function ps2_$next(out l: integer): boolean; extern;

begin
  p := false;
  discard(ps2_$next(len));
  n := 3;
  for i := 1 to n do ps2_$add(i * 100);
  if n = 3 then begin
    p := true;
    u := 0;
    u := u * 10 + n;
  end;
  if p then ps2_$add(u * 7 + 2);
  while ps2_$next(len) do ps2_$wide(len);
end.
