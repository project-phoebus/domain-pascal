{ Execution test (bead domain-pascal-45v): a set of boolean, `true' member
  1 whatever byte holds it (ref 3.5.3, p. 3-11).

  call: BOOLEAN_SET_$RUN b:0 w:4
  call: BOOLEAN_SET_$RUN b:255 w:4
  call: BOOLEAN_SET_$RUN b:255 w:9
  expect:
    0
    1
    0
    1
    1
    0
    1
    0
    0
    1
    0
    0
    1
    1
    1
    1
    1
    0
    4
    11
    1
    0
    0
    1
    1
    0
    1
    1
    1
    0
    1
    1
    0
    2
    0
    1
    0
    0
    1
    4
    11
    1
    0
    0
    1
    1
    0
    1
    0
    1
    0
    1
    1
    0
    2
    1
    1
    1
    0
    1
    9
    12
}
module boolean_set;
%include 'exec.ins.pas';

type
  bs = set of boolean;

var
  t1, f1, e1, a1, m: bs;

procedure bit(x: boolean);
begin
  if x then exec_$log_l(1) else exec_$log_l(0);
end;

procedure boolean_set_$run(b: boolean; w: integer); options(val_param);
var
  k: integer;
  p: ^boolean;

  procedure n1;

    procedure n2;
    begin
      k := k + w;
    end;

  begin
    n2;
  end;

begin
  t1 := [true]; f1 := [false]; e1 := []; a1 := [false, true]; m := [b];
  p := addr(b);
  bit(b in t1); bit(b in f1); bit(b in e1); bit(b in a1);
  bit(b in m); bit(not b in m); bit(p^ in m); bit((w = 4) in m);
  bit(b in [true]); bit(b in [false]);
  bit(b in t1 + e1); bit(m = t1); bit(m = f1);
  if b in t1 then exec_$log_l(2);
  m := [b, w = 4]; bit(m = a1); bit(true in m); bit(false in m);
  m := a1 - [b]; bit(true in m);
  m := [false..b]; bit(true in m);
  k := 0; n1; exec_$log_l(k);
  case w div 4 of
    0: exec_$log_l(10);
    1: exec_$log_l(11);
    2: exec_$log_l(12);
  end;
end;
