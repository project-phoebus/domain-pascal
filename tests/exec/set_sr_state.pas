{ Execution test (bead domain-pascal-gjfx): `disable', `enable' and
  `set_sr' (ref Appendix E).  On the m68k the status register
  (PROC1_$SET_VT 0xE149B6, TIME_$GET_ADJUST 0xE16AB0); on
  aarch64_be-apollo-domainos one interrupt level, PSTATE's I bit, in the
  same word: 16#2700 with interrupts masked, 16#2000 without.
  The m68k's word has the condition codes too, masked off here.
  - the word returned is the state before, after `disable', `enable' and
    another `set_sr';
  - a level of 5 masks; on the m68k it is returned as it is, so only
    whether it is 0 is logged;
  - a saved word given back restores the state, nested;
  - `enable' forces level 0, inside two `disable's too.

  call: SET_SR_STATE_$RUN
  expect:
    0x00002700
    0x00002000
    0x00002700
    0x00002000
    true
    0x00002000
    0x00002700
    0x00002700
    0x00002000
    0x00002000
    7
}
module set_sr_state;
%include 'exec.ins.pas';

var
  entry, a, b, c, d: integer;
  n: integer;

procedure log(w: integer); options(val_param);
begin
  exec_$log_x(integer32(w & 16#2700));
end;

procedure nested;
var
  old: integer;
begin
  old := set_sr(16#2700);
  n := n + 3;
  discard(set_sr(old));
end;

procedure set_sr_state_$run;
begin
  entry := set_sr(16#2700);
  a := set_sr(16#2000);
  b := set_sr(16#2700);
  c := set_sr(16#2700);
  enable;
  d := set_sr(16#2500);
  log(a);
  log(b);
  log(c);
  log(d);
  a := set_sr(16#2000);
  exec_$log_bool((a & 16#700) <> 0);

  { nested in an unmasked and in a masked state }
  n := 1;
  nested;
  a := set_sr(16#2700);
  nested;
  b := set_sr(16#2700);
  log(a);
  log(b);

  disable;
  disable;
  a := set_sr(16#2700);
  enable;
  b := set_sr(16#2000);
  c := set_sr(16#2700);
  log(a);
  log(b);
  log(c);
  discard(set_sr(entry));
  exec_$log_w(n);
end;
