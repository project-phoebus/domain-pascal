{ Execution test (beads domain-pascal-z46u, domain-pascal-0udo; ../source
  /lib/gprlib gaps 119 and 123): conditions of plain `and' and `or' under
  8.7(127)'s program forms, over every value of their tests; branches both
  ways and a loop's end.
  dpc: --program-forms --compiler-revision=8.7.127
  call: POF_$RUN
  expect:
    -1912
    -1912
    -1912
    -30592
    -30592
    -30592
    -2297
    -2297
    -2297
    -8947
    -8947
    -8947
    8946
    8946
    8946
    -32640
    -32640
    -32640
    -2
    -2
    -2
    -274
    -274
    -274
    273
    273
    273
    30591
    30591
    30591
}
module pof;
%include 'exec.ins.pas';

procedure pof_$run;
label 90, 91, 92, 93, 94, 95, 96, 97, 98, 99;
var i, a, b, c, d, r, s, u, n: integer;
begin
  n := 0;
  r := 0; s := 0; u := 0;
  for i := 0 to 15 do begin
    a := i & 1; b := rshft(i, 1) & 1; c := rshft(i, 2) & 1; d := rshft(i, 3) & 1;
    if (a = 1) and (b = 1) or (c = 1) and (d = 1) then r := r ! lshft(1, i);
    if (a = 1) and (b = 1) or (c = 1) and (d = 1) then else goto 90;
    s := s ! lshft(1, i);
90:
    repeat
      if odd(a + b) then a := a;
      n := n + 1;
      if n > 1 then begin u := u ! lshft(1, i); exit end;
    until not ((a = 1) and (b = 1) or (c = 1) and (d = 1));
    n := 0;
  end;
  exec_$log_w(r); exec_$log_w(s); exec_$log_w(u);
  r := 0; s := 0; u := 0;
  for i := 0 to 15 do begin
    a := i & 1; b := rshft(i, 1) & 1; c := rshft(i, 2) & 1; d := rshft(i, 3) & 1;
    if ((a = 1) and (b = 1)) and ((c = 1) or (d = 1)) then r := r ! lshft(1, i);
    if ((a = 1) and (b = 1)) and ((c = 1) or (d = 1)) then else goto 91;
    s := s ! lshft(1, i);
91:
    repeat
      if odd(a + b) then a := a;
      n := n + 1;
      if n > 1 then begin u := u ! lshft(1, i); exit end;
    until not (((a = 1) and (b = 1)) and ((c = 1) or (d = 1)));
    n := 0;
  end;
  exec_$log_w(r); exec_$log_w(s); exec_$log_w(u);
  r := 0; s := 0; u := 0;
  for i := 0 to 15 do begin
    a := i & 1; b := rshft(i, 1) & 1; c := rshft(i, 2) & 1; d := rshft(i, 3) & 1;
    if not ((a = 1) and (b = 1) or (c = 1)) or (c = 1) and (d = 1) then r := r ! lshft(1, i);
    if not ((a = 1) and (b = 1) or (c = 1)) or (c = 1) and (d = 1) then else goto 92;
    s := s ! lshft(1, i);
92:
    repeat
      if odd(a + b) then a := a;
      n := n + 1;
      if n > 1 then begin u := u ! lshft(1, i); exit end;
    until not (not ((a = 1) and (b = 1) or (c = 1)) or (c = 1) and (d = 1));
    n := 0;
  end;
  exec_$log_w(r); exec_$log_w(s); exec_$log_w(u);
  r := 0; s := 0; u := 0;
  for i := 0 to 15 do begin
    a := i & 1; b := rshft(i, 1) & 1; c := rshft(i, 2) & 1; d := rshft(i, 3) & 1;
    if (not (a = 1) or (b = 1)) and (not (c = 1) or (d = 1)) then r := r ! lshft(1, i);
    if (not (a = 1) or (b = 1)) and (not (c = 1) or (d = 1)) then else goto 93;
    s := s ! lshft(1, i);
93:
    repeat
      if odd(a + b) then a := a;
      n := n + 1;
      if n > 1 then begin u := u ! lshft(1, i); exit end;
    until not ((not (a = 1) or (b = 1)) and (not (c = 1) or (d = 1)));
    n := 0;
  end;
  exec_$log_w(r); exec_$log_w(s); exec_$log_w(u);
  r := 0; s := 0; u := 0;
  for i := 0 to 15 do begin
    a := i & 1; b := rshft(i, 1) & 1; c := rshft(i, 2) & 1; d := rshft(i, 3) & 1;
    if (a = 1) and not (b in [1]) or (c = 1) and not (d in [1]) then r := r ! lshft(1, i);
    if (a = 1) and not (b in [1]) or (c = 1) and not (d in [1]) then else goto 94;
    s := s ! lshft(1, i);
94:
    repeat
      if odd(a + b) then a := a;
      n := n + 1;
      if n > 1 then begin u := u ! lshft(1, i); exit end;
    until not ((a = 1) and not (b in [1]) or (c = 1) and not (d in [1]));
    n := 0;
  end;
  exec_$log_w(r); exec_$log_w(s); exec_$log_w(u);
  r := 0; s := 0; u := 0;
  for i := 0 to 15 do begin
    a := i & 1; b := rshft(i, 1) & 1; c := rshft(i, 2) & 1; d := rshft(i, 3) & 1;
    if (a = 1) and (b = 1) and (c = 1) then r := r ! lshft(1, i);
    if (a = 1) and (b = 1) and (c = 1) then else goto 95;
    s := s ! lshft(1, i);
95:
    repeat
      if odd(a + b) then a := a;
      n := n + 1;
      if n > 1 then begin u := u ! lshft(1, i); exit end;
    until not ((a = 1) and (b = 1) and (c = 1));
    n := 0;
  end;
  exec_$log_w(r); exec_$log_w(s); exec_$log_w(u);
  r := 0; s := 0; u := 0;
  for i := 0 to 15 do begin
    a := i & 1; b := rshft(i, 1) & 1; c := rshft(i, 2) & 1; d := rshft(i, 3) & 1;
    if (a = 1) or (b = 1) or (c = 1) or (d = 1) then r := r ! lshft(1, i);
    if (a = 1) or (b = 1) or (c = 1) or (d = 1) then else goto 96;
    s := s ! lshft(1, i);
96:
    repeat
      if odd(a + b) then a := a;
      n := n + 1;
      if n > 1 then begin u := u ! lshft(1, i); exit end;
    until not ((a = 1) or (b = 1) or (c = 1) or (d = 1));
    n := 0;
  end;
  exec_$log_w(r); exec_$log_w(s); exec_$log_w(u);
  r := 0; s := 0; u := 0;
  for i := 0 to 15 do begin
    a := i & 1; b := rshft(i, 1) & 1; c := rshft(i, 2) & 1; d := rshft(i, 3) & 1;
    if (a = 1) or (b = 1) or ((c = 1) and (d = 1)) then r := r ! lshft(1, i);
    if (a = 1) or (b = 1) or ((c = 1) and (d = 1)) then else goto 97;
    s := s ! lshft(1, i);
97:
    repeat
      if odd(a + b) then a := a;
      n := n + 1;
      if n > 1 then begin u := u ! lshft(1, i); exit end;
    until not ((a = 1) or (b = 1) or ((c = 1) and (d = 1)));
    n := 0;
  end;
  exec_$log_w(r); exec_$log_w(s); exec_$log_w(u);
  r := 0; s := 0; u := 0;
  for i := 0 to 15 do begin
    a := i & 1; b := rshft(i, 1) & 1; c := rshft(i, 2) & 1; d := rshft(i, 3) & 1;
    if not ((a = 1) or (b = 1)) and not ((c = 1) and (d = 1)) then r := r ! lshft(1, i);
    if not ((a = 1) or (b = 1)) and not ((c = 1) and (d = 1)) then else goto 98;
    s := s ! lshft(1, i);
98:
    repeat
      if odd(a + b) then a := a;
      n := n + 1;
      if n > 1 then begin u := u ! lshft(1, i); exit end;
    until not (not ((a = 1) or (b = 1)) and not ((c = 1) and (d = 1)));
    n := 0;
  end;
  exec_$log_w(r); exec_$log_w(s); exec_$log_w(u);
  r := 0; s := 0; u := 0;
  for i := 0 to 15 do begin
    a := i & 1; b := rshft(i, 1) & 1; c := rshft(i, 2) & 1; d := rshft(i, 3) & 1;
    if not (((a = 1) and (b = 1)) and ((c = 1) or (d = 1))) then r := r ! lshft(1, i);
    if not (((a = 1) and (b = 1)) and ((c = 1) or (d = 1))) then else goto 99;
    s := s ! lshft(1, i);
99:
    repeat
      if odd(a + b) then a := a;
      n := n + 1;
      if n > 1 then begin u := u ! lshft(1, i); exit end;
    until not (not (((a = 1) and (b = 1)) and ((c = 1) or (d = 1))));
    n := 0;
  end;
  exec_$log_w(r); exec_$log_w(s); exec_$log_w(u);
end;
