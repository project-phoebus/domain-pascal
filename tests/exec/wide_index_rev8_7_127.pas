{ Execution test (bead domain-pascal-40h9e; golden
  data/wide_index_rev8_7_127): under Rev 8.7.127 an unsigned word index
  into records of 262 and 38 bytes is zero-extended and scaled by shifts
  and adds; the stores land in the right elements, read back through a
  signed index (scaled with `muls.w').

  call: WIX_$RUN
  dpc: --compiler-revision=8.7.127
  expect:
    1007
    2053
    1003
    2001
    65
}
module wix;
%include 'exec.ins.pas';
type
  ent_t = record
    p: integer32;
    len: integer;
    name: array[1..256] of char;
  end;
  vs_t = record
    a: integer32;
    b: array[1..34] of char;
  end;
var
  n: 0..32767;
  i: integer;
  tab: array[1..8] of ent_t;
  vs: array[1..60] of vs_t;

procedure wix_$run;
begin
  for i := 1 to 8 do tab[i].p := 1000 + i;
  for i := 1 to 60 do vs[i].a := 2000 + i;
  n := 7;
  i := 7;
  exec_$log_l(tab[n].p);
  n := 53;
  exec_$log_l(vs[n].a);
  n := 3;
  tab[n].name[1] := 'A';
  exec_$log_l(tab[n].p);
  i := 3;
  exec_$log_l(vs[1].a);
  exec_$log_w(ord(tab[i].name[1]));
end;
