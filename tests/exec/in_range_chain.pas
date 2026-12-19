{ Execution test (codegen-patterns 10.1; bead domain-pascal-yyh0): an
  unsigned word of a record tested against several ranges in one chain is
  widened once, each test taking its own copy; under `or else', `and then'
  and `not'.

  call: IRC_$OR w:139
  call: IRC_$OR w:140
  call: IRC_$OR w:153
  call: IRC_$OR w:160
  call: IRC_$OR w:168
  call: IRC_$OR w:441
  call: IRC_$OR w:442
  call: IRC_$OR w:-1
  call: IRC_$AND w:139
  call: IRC_$AND w:150
  call: IRC_$AND w:160
  call: IRC_$AND w:1
  expect:
    mark 0
    mark 1
    mark 1
    mark 1
    mark 0
    mark 1
    mark 0
    mark 0
    mark 139
    mark 0
    mark 0
    mark 1
}
module in_range_chain;
%include 'exec.ins.pas';

type
  pinteger = 0..65535;
  n_t = record
    x: integer32;
    op: pinteger;
  end;
  n_ptr_t = ^n_t;
  a_t = 140..153;
  b_t = 154..167;
  c_t = 436..441;

procedure any(c: n_ptr_t; out r: integer); options(val_param);
begin
  if in_range(a_t(c^.op)) or else in_range(b_t(c^.op)) or else in_range(c_t(c^.op)) then
    r := 1
  else
    r := 0;
end;

procedure none(c: n_ptr_t; out r: integer); options(val_param);
begin
  if not in_range(a_t(c^.op)) and then not in_range(b_t(c^.op)) then
    r := c^.op
  else
    r := 0;
end;

procedure irc_$or(v: integer); options(val_param);
var
  n: n_t;
  r: integer;
begin
  n.x := 0; n.op := v;
  any(addr(n), r);
  exec_$mark(r);
end;

procedure irc_$and(v: integer); options(val_param);
var
  n: n_t;
  r: integer;
begin
  n.x := 0; n.op := v;
  none(addr(n), r);
  exec_$mark(r);
end;
