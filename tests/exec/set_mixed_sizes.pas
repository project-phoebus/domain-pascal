{ Execution test: sets of 4 bytes mixed with sets of 1 and 2 bytes in
  assignments and set operations (bead domain-pascal-8m30).  A longword
  set used as a byte or word set is its low byte or word (members 0..7
  or 0..15); a byte or word set used as a longword set is zero-extended.
  Reported by ../source: SR10.2 /lib/kslib acl (`move.b (27,A0),(135,A2)`,
  `clr.l D0; move.b (132,A3),D0; move.l D0,(24,A2)`).  Each result's
  members are logged in ascending order, then -1.

  call: SMX_$RUN
  expect:
    1
    7
    -1
    1
    3
    7
    -1
    7
    -1
    1
    7
    15
    -1
    1
    7
    -1
    3
    15
    -1
    1
    7
    -1
}
module smx;
%include 'exec.ins.pas';

type
  l_t = set of 0..31;
  w_t = set of 0..15;
  b_t = [byte] set of 0..7;
  rec_t = record
    b: b_t;
    c: b_t;
  end;

procedure show(in l: l_t);
var
  k: integer;
begin
  for k := 0 to 31 do
    if k in l then exec_$log_w(k);
  exec_$log_w(-1);
end;

procedure smx_$run;
var
  p: rec_t;
  l, l2: l_t;
  w: w_t;
begin
  l := [1, 7, 9, 15, 20, 31];
  p.b := l;                    { the low byte: 1, 7 }
  l2 := p.b;
  show(l2);
  p.c := [3];
  p.c := p.c + l;              { 1, 3, 7 }
  l2 := p.c;
  show(l2);
  w := [7, 8];
  w := p.b * l;                { a byte set * a longword's low word: 1, 7 }
  w := w * [7];                { 7 }
  l2 := w;
  show(l2);
  w := [];
  w := w + l;                  { 1, 7, 9, 15 }
  w := w - [9];
  l2 := w;
  show(l2);
  l2 := p.b;                   { zero-extended: 1, 7 }
  show(l2);
  w := [3, 15];
  l2 := w;                     { 3, 15 }
  show(l2);
  w := l;                      { 1, 7, 9, 15 }
  p.b := w;                    { 1, 7 }
  l2 := p.b;
  show(l2);
end;
