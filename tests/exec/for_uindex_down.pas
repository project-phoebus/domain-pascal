{ Execution test: `downto' from a run-time `0..65535' bound to 1, guarded
  by a test of the bound (codegen-patterns 7.4), at 0, 1 and 40000, the
  index read after the loop or not.

  call: FUD_$A w:0
  call: FUD_$A w:1
  call: FUD_$A w:40000
  call: FUD_$B w:0
  call: FUD_$B w:3
  expect:
    0
    0
    1
    1
    40000
    800020000
    0
    0
    3
    1
}
module for_uindex_down;
type
  exec_$uword = 0..65535;
var
  bound: exec_$uword;
procedure exec_$logv_l(v: integer32); options(val_param); extern;

procedure fud_$a(n: exec_$uword); options(val_param);
var
  i: exec_$uword;
  passes, sum: integer32;
begin
  passes := 0;
  sum := 0;
  bound := n;
  for i := bound downto 1 do begin
    passes := passes + 1;
    sum := sum + i;
  end;
  exec_$logv_l(passes);
  exec_$logv_l(sum);
end;

procedure fud_$b(n: exec_$uword); options(val_param);
var
  i, last: exec_$uword;
  passes: integer32;
begin
  passes := 0;
  last := 0;
  for i := n downto 1 do begin
    passes := passes + 1;
    last := i;
  end;
  exec_$logv_l(passes);
  exec_$logv_l(last);
  if n = 0 then
    bound := i;
end;
