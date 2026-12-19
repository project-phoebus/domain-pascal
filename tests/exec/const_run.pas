{ Execution test (codegen-patterns 7.1, "One constant compared several
  times"; bead domain-pascal-f7tw): a constant that neighbouring comparisons
  take from one register, with every relation, signed and unsigned, words
  and longwords, under `not', and where the second comparison runs without
  the first; over an `if' and the `if's its parts begin with (bead
  domain-pascal-y6fe).

  call: CRX_$EQ w:7 w:7 w:7
  call: CRX_$EQ w:7 w:7 w:8
  call: CRX_$EQ w:8 w:7 w:7
  call: CRX_$REL w:299 w:301
  call: CRX_$REL w:300 w:300
  call: CRX_$REL w:-2 w:300
  call: CRX_$UNS w:-1 w:5
  call: CRX_$UNS w:40000 w:5
  call: CRX_$UNS w:5 w:7
  call: CRX_$SKIP w:0 w:1 w:300
  call: CRX_$SKIP w:1 w:300 w:300
  call: CRX_$SKIP w:1 w:1 w:300
  call: CRX_$SKIP w:0 w:1 w:1
  call: CRX_$LONG l:100000 l:100001
  call: CRX_$LONG l:100001 l:100000
  call: CRX_$NEST w:-1 w:-1 w:-1
  call: CRX_$NEST w:-1 w:-1 w:7
  call: CRX_$NEST w:-1 w:4 w:-1
  call: CRX_$NEST w:-1 w:4 w:7
  call: CRX_$NEST w:4 w:-1 w:-1
  call: CRX_$NEST w:4 w:-1 w:7
  call: CRX_$NEST w:4 w:4 w:-1
  call: CRX_$NEST w:4 w:4 w:7
  call: CRX_$BOTH w:4 w:4
  call: CRX_$BOTH w:4 w:0
  call: CRX_$BOTH w:4 w:1
  call: CRX_$BOTH w:1 w:4
  call: CRX_$BOTH w:1 w:1
  expect:
    mark 1
    mark 0
    mark 0
    mark 3
    mark 12
    mark 11
    mark 1
    mark 1
    mark 0
    mark 1
    mark 1
    mark 0
    mark 0
    mark 1
    mark 2
    mark 2
    mark 1
    mark 3
    mark 3
    mark 5
    mark 5
    mark 4
    mark 4
    mark 1
    mark 4
    mark 2
    mark 3
    mark 4 }
module const_run;
%include 'exec.ins.pas';

type
  pinteger = 0..65535;
  r3 = record a, b, c: integer; end;
  u2 = record a, b: pinteger; end;
  l2 = record a, b: integer32; end;

procedure eq(in x: r3; out r: integer);
begin
  r := 0;
  if (x.a = 7) and then (x.b = 7) and then (x.c = 7) then
    r := 1;
end;

procedure crx_$eq(a, b, c: integer); options(val_param);
var
  x: r3;
  r: integer;
begin
  x.a := a; x.b := b; x.c := c;
  eq(x, r);
  exec_$mark(r);
end;

procedure rel(in x: r3; out r: integer);
begin
  r := 0;
  if (x.a < 300) and then (x.b > 300) then
    r := r + 1;
  if (x.a <= 300) and then (x.b >= 300) then
    r := r + 2;
  if (x.a >= 300) or else not (x.b <> 300) then
    r := r + 10;
  if not ((x.a < 300) or else (x.b > 300)) then
    r := r
  else if x.a < 0 then
    r := r - 1;
end;

procedure crx_$rel(a, b: integer); options(val_param);
var
  x: r3;
  r: integer;
begin
  x.a := a; x.b := b; x.c := 0;
  rel(x, r);
  exec_$mark(r);
end;

procedure uns(in x: u2; out r: integer);
begin
  r := 0;
  if (x.a > 1000) or else (x.b > 1000) then
    r := 1;
end;

procedure crx_$uns(a, b: pinteger); options(val_param);
var
  x: u2;
  r: integer;
begin
  x.a := a; x.b := b;
  uns(x, r);
  exec_$mark(r);
end;

{ the third comparison runs without the second when a = 0 }
procedure skip(in x: r3; out r: integer);
begin
  r := 0;
  if ((x.a = 0) or else (x.b = 300)) and then (x.c = 300) then
    r := 1;
end;

procedure crx_$skip(a, b, c: integer); options(val_param);
var
  x: r3;
  r: integer;
begin
  x.a := a; x.b := b; x.c := c;
  skip(x, r);
  exec_$mark(r);
end;

procedure long(in x: l2; out r: integer);
begin
  if (x.a <= 100000) and then (x.b > 100000) then
    r := 1
  else
    r := 2;
end;

procedure crx_$long(a, b: integer32); options(val_param);
var
  x: l2;
  r: integer;
begin
  x.a := a; x.b := b;
  long(x, r);
  exec_$mark(r);
end;

procedure nest(in x, y: r3; out r: integer);
begin
  if x.a = -1 then begin
    if y.a = -1 then begin
      if y.b = -1 then r := 2 else r := 1;
    end
    else r := 3;
  end
  else if y.a <> -1 then r := 4
  else r := 5;
end;

procedure crx_$nest(a, b, c: integer); options(val_param);
var
  x, y: r3;
  r: integer;
begin
  x.a := a; y.a := b; y.b := c;
  nest(x, y, r);
  exec_$mark(r);
end;

procedure both(in x: r3; out r: integer);
begin
  if (x.b <> 0) and then (x.a = 4) then begin
    if x.b = 4 then r := 1 else r := 2;
  end
  else if x.b = 4 then r := 3
  else r := 4;
end;

procedure crx_$both(a, b: integer); options(val_param);
var
  x: r3;
  r: integer;
begin
  x.a := a; x.b := b;
  both(x, r);
  exec_$mark(r);
end;
