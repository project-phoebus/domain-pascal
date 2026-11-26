{ Execution test (bead domain-pascal-46wh; codegen-patterns 12.5, "A
  program's own variables"): a program's pointer variable assigned from a
  function and dereferenced, held in an address register as a pointer
  local assigned from a call is (/com/fst's `df` in A2, Reported).

  link: program_statics3.mod.pas
  call: PROGRAM_STATICS3
  call: PS3_$SUM -> l
  expect:
    => 1234
}
program program_statics3;

type rec = record a, b: integer32; end;
     rp = ^rec;

var p: rp;

function ps3_$getp: rp; extern;
procedure ps3_$use(in x: integer32); extern;

begin
  p := ps3_$getp;
  ps3_$use(p^.a);
  ps3_$use(p^.b);
end.
