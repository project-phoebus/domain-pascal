{ Execution test (bead domain-pascal-15kt; source-7e's /lib/dblib): a
  function whose result is an array of more than 4 bytes returns it
  through a hidden address passed first, as a record of that size does
  (codegen-patterns 3, "Record results over 4 bytes"; reported, not
  checked here: SR10.2 dblib's convert_name, nested in svc_name_$lookup,
  0x104B0, reads the result's address at (8,A6)).  The result assigned,
  passed by address to an `in` parameter; the
  function's own result assigned from a local.
  call: AFR_$RUN
  expect:
    mem 48 45 4c 4c 4f 21 21 21
    mem 68 65 6c 6c 6f 21 21 21
    mem 00 01 00 02 00 03 00 04 00 05 00 06
}
module afr;
%include 'exec.ins.pas';
type
  name_t = array[1..8] of char;
  six_t = array[1..6] of integer;
var g: name_t; h: six_t;

function swap_case(in n: name_t): name_t;
var i: integer; s: name_t;
begin
  for i := 1 to 8 do
    if n[i] in ['a'..'z'] then s[i] := chr(ord(n[i]) - 32)
    else if n[i] in ['A'..'Z'] then s[i] := chr(ord(n[i]) + 32)
    else s[i] := n[i];
  swap_case := s;
end;

function count_up: six_t;
var i: integer; t: six_t;
begin
  for i := 1 to 6 do t[i] := i;
  count_up := t;
end;

procedure show(in n: name_t);
begin
  exec_$log_mem(n, 8);
end;

procedure afr_$run;
begin
  g := 'hello!!!';
  g := swap_case(g);
  show(g);
  show(swap_case(g));
  h := count_up;
  exec_$log_mem(h, 12);
end;
