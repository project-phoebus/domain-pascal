{ Member 7 of a set held in a register is tested as its byte's sign (/lib/
  gprlib 0x48F80, gap 183; bead domain-pascal-nxs6): the members beside it,
  the byte above and the members of a longword set do not change the answer.
  call: MS_$RUN
  expect:
    101010
    101010
    10
}
module ms;
%include 'exec.ins.pas';
type
  w_t = set of 0..15;
  l_t = set of 0..31;

function member(s: w_t): boolean; options(val_param);
begin
  member := 7 in s;
end;

procedure ms_$run;
var
  k, f: integer;
  a, b, c: integer32;
  l: l_t;
begin
  a := 0;
  b := 0;
  c := 0;
  for k := 1 to 6 do begin
    case k of
      1: f := 16#80;
      2: f := -129;
      3: f := -1;
      4: f := -32767;
      5: f := 16#180;
      6: f := 0;
    end;
    a := a * 10;
    if 7 in w_t(f) then
      a := a + 1;
    b := b * 10;
    if member(w_t(f)) then
      b := b + 1;
  end;
  for k := 0 to 1 do begin
    l := [23, 15, 31];
    if k = 0 then
      l := l + [7];
    c := c * 10;
    if 7 in l then
      c := c + 1;
  end;
  exec_$log_l(a);
  exec_$log_l(b);
  exec_$log_l(c);
end;
