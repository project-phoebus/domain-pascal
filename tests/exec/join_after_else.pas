{ Execution test: a value the `else' part still has from the test before it,
  and the `then' part has overwritten, is read again after both
  (docs/register-model.md F4; MMAP_$INIT; bead domain-pascal-se7wk).

  call: JAE_$T
  expect:
    2
    3
    4
    1
}
module join_after_else;
%include 'exec.ins.pas';

type
  page_t = record
    probe: set of 0..15;
    wsl: integer;
  end;
  table_t = array[1..14] of integer32;

var
  pages: static array[0..7] of page_t := [* of [[], 0]];
  table: table_t;
  n_real: static integer32 := 0;
  n_free: static integer32 := 0;

procedure count(out table: table_t); options(internal);
var
  i: integer32;
  in_range: boolean;
begin
  in_range := false;
  for i := 512 to 519 do
    with pages[i - 512]: p do begin
      if (14 in p.probe) or else (15 in p.probe) then begin
        if not in_range then begin
          in_range := true;
          n_real := n_real + 1;
        end;
        table[((i - 512) * 16) div 4096 + 1] := 0;
      end
      else
        in_range := false;
      if 14 in p.probe then
        n_free := n_free + 1;
    end;
end;

{ The value stays in the register on both ways, or on one. }
procedure ways(in a: integer; in b: integer; out r: integer); options(internal);
begin
  if a = 3 then
    r := b
  else
    r := a + 1;
  if a = 3 then
    r := r + 1;
end;

procedure jae_$t;
var
  r: integer;
begin
  pages[1].probe := [14];
  pages[2].probe := [14, 3];
  pages[4].probe := [15];
  pages[5].probe := [14];
  count(table);
  exec_$log_l(n_real);
  exec_$log_l(n_free);
  ways(3, 3, r);
  exec_$log_w(r);
  ways(0, 7, r);
  exec_$log_w(r);
end;
