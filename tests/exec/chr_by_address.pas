{ Execution test: `chr' of a word or longword variable passed to a larger
  `univ in' array is the address of the variable's low byte (domain-c's gap
  123, cc.a88k 0x7B1A0 `pea (11,A6)'; bead domain-pascal-pre45): a value
  parameter, a local that is otherwise held in a register, and a field
  through a pointer.

  call: CBA_$T w:321 w:7
  expect:
    65
    72
    66
    8
}
module chr_by_address;
%include 'exec.ins.pas';

type
  text_t = array[1..500] of char;
  r_t = record a: integer32; b: integer32; end;
  p_t = ^r_t;

var
  r: r_t;

procedure first(in t: univ text_t); options(val_param, internal);
begin
  exec_$log_c(t[1]);
end;

procedure field(p: p_t); options(val_param, internal);
begin
  first(chr(p^.b));
end;

procedure cba_$t(w: integer; k: integer); options(val_param);
var
  v: integer;
begin
  first(chr(w));
  v := k + 1;
  v := v + 64;
  first(chr(v));
  r.b := 16#142;
  field(addr(r));
  v := v - 64;
  exec_$log_w(v);
end;
