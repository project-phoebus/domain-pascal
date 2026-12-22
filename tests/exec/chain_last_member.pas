{ Execution test (codegen-patterns 7.1; bead domain-pascal-tpvnc): the last
  member of an `and then'/`or else' chain under Rev 8.7.127, a plain
  `and'/`or' in parentheses: an `or' ending an `or else' chain is
  a value (SR10.2 /sys/sf/sf_helper leading_str 0xC572..0xC58A), the others
  jumping code (/sys/spm/spmlogin 0x905C, /lib/awslib rm_$change_order
  0xC210).  For each of the 8 inputs, which of the
  four conditions hold (a sum of 1, 2, 4 and 8) against arithmetic; the
  result counts the inputs that differ.

  dpc: --compiler-revision=8.7.127
  call: CLM_$RUN -> l
  expect:
    => 0
}
module chain_last_member;

procedure conds(in a, b, c: integer; out r: integer);
begin
  r := 0;
  if (a = 1) or else ((b = 1) or (c = 1)) then r := r + 1;
  if (a = 1) and then ((b = 1) and (c = 1)) then r := r + 2;
  if (a = 1) and then ((b = 1) or (c = 1)) then r := r + 4;
  if (a = 1) or else ((b = 1) and (c = 1)) then r := r + 8;
end;

{ The number of inputs whose sum is wrong. }
function clm_$run: integer32;
var
  a, b, c, r, w: integer;
  wrong: integer32;
begin
  wrong := 0;
  for a := 0 to 1 do
    for b := 0 to 1 do
      for c := 0 to 1 do begin
        conds(a, b, c, r);
        w := 0;
        if a + b + c > 0 then w := w + 1;
        if a + b + c = 3 then w := w + 2;
        if a * (b + c) > 0 then w := w + 4;
        if a + b * c > 0 then w := w + 8;
        if r <> w then wrong := wrong + 1;
      end;
  clm_$run := wrong;
end;
