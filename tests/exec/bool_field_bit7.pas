{ Execution test (bead domain-pascal-z0rnc): a boolean stored in a one-bit
  packed field takes bit 7 of its byte, the bit a condition tests; a byte
  of 1, as a C caller may pass it, is false in both, 128 true in both.  An
  integer's one-bit field takes bit 0.

  call: BOOL_FIELD_$RUN b:0
  call: BOOL_FIELD_$RUN b:1
  call: BOOL_FIELD_$RUN b:128
  call: BOOL_FIELD_$RUN b:255
  expect:
    2
    false
    false
    false
    false
    false
    1
    2
    false
    false
    false
    false
    false
    1
    1
    true
    true
    false
    false
    false
    1
    1
    true
    true
    false
    false
    false
    1
}
module bool_field_bit7;
%include 'exec.ins.pas';
type
  m_t = packed record a, b, c: boolean; n: 0..1; r: 0..4095; end;
  v_t = [volatile] m_t;
var
  g: static m_t;
  h: static v_t;

procedure bool_field_$run(in v: boolean); options(val_param);
var
  k: integer;
begin
  if v then exec_$log_l(1) else exec_$log_l(2);
  g := m_t(0); h := v_t(0);
  g.b := v;
  h.b := v;
  exec_$log_bool(g.b);
  exec_$log_bool(h.b);
  exec_$log_bool(g.a or g.c);
  exec_$log_bool(h.a or h.c);
  exec_$log_bool((g.n <> 0) or (h.n <> 0));
  k := 1;
  g.n := k;
  exec_$log_l(ord(g.n));
end;
