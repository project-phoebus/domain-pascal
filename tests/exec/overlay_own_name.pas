{ Execution test (bead domain-pascal-28zy): an overlay section named as
  its variable, which a `define' gives its data (ref 3.14, p. 3-52;
  7.2.2), as DOMAIN C 6.9's `var (instruction_assembly)
  instruction_assembly: ...' (domain-c's gap 32).  The variable is the
  section itself, at offset 0: the section's symbol is its only label.
  A second variable in the section, with a label of its own, and a
  section of the same form without initial values.

  call: OVERLAY_OWN_NAME_$RUN
  expect:
    1 2 30
    2 2 31
    0 5
}
module overlay_own_name;
%include 'exec.ins.pas';

var (tab)
  tab: array [0..1] of integer;
  tab_len: integer;
var (bare)
  bare: array [1..2] of integer;
define
  tab := [1, 2];
  tab_len := 30;
  bare;

procedure show(a, b, c: integer); options(val_param);
begin
  writeln(a:1, ' ', b:1, ' ', c:1);
end;

procedure overlay_own_name_$run;
begin
  show(tab[0], tab[1], tab_len);
  tab[0] := tab[1];
  tab_len := tab_len + 1;
  show(tab[0], tab[1], tab_len);
  bare[2] := 5;
  writeln(bare[1]:1, ' ', bare[2]:1);
end;
