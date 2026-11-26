{ Execution test: a set constructor `[k]` with a run-time member passed
  by address (the default convention, ref 5.2) to an `in` set parameter
  of register size.  The constructor's own type is a `set of 0..1023`
  (128 bytes); it takes the parameter's type, as by value: built in a
  register, stored in a frame temporary whose address is passed.
  Reported, not the kernel: SR10.2 /com/subs 0x858A `clr.l D0; bset
  D3,D0; move.l D0,(-8,A6); pea (-8,A6)` for `cl_$set_options([opt])`,
  an `in set of 0..31`.

  call: SET_ARG_BY_ADDRESS_$LONG w:4
  call: SET_ARG_BY_ADDRESS_$LONG w:31
  call: SET_ARG_BY_ADDRESS_$WORD w:2
  expect:
    true
    false
    false
    false
    false
    false
    true
}
module set_arg_by_address;
%include 'exec.ins.pas';
type
  opt_t = 0..31;
  opt_set_t = set of opt_t;
  col_t = (red, green, blue, cyan);
  col_set_t = set of col_t;

procedure show_long(in s: opt_set_t);
begin
  exec_$log_bool(4 in s);
  exec_$log_bool(3 in s);
  exec_$log_bool(30 in s);
end;

procedure show_word(in s: col_set_t);
begin
  exec_$log_bool(blue in s);
end;

procedure set_arg_by_address_$long(k: integer); options(val_param);
var opt: opt_t;
begin
  opt := k;
  show_long([opt]);
end;

procedure set_arg_by_address_$word(k: integer); options(val_param);
begin
  show_word([col_t(k)]);
end;
