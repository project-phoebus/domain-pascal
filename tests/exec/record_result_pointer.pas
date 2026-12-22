{ Execution test (bead domain-pascal-2vncs): a 4-byte record as the result
  of a call through a routine pointer comes back in D0, as from a direct
  call (/sys/hardcopy/prsvr 0xA014, a `status_$t'): stored in an `out'
  parameter and a local, by both argument conventions.

  call: RRP_$RUN l:0x00120035
  expect:
    1179701
    18
    53
    77
}
module rrp;
%include 'exec.ins.pas';

type
  status_$t = packed record case integer of
    1: (fail: boolean; subsys: 0..127; modc: 0..255; code: integer);
    2: (all: integer32);
  end;
  val_p = ^function(in v: integer32): status_$t; val_param;
  ref_p = ^function(in v: integer32): status_$t;

var
  by_val: val_p;
  by_ref: ref_p;

function rrp_$val(in v: integer32): status_$t; val_param;
var
  st: status_$t;
begin
  st.all := v;
  rrp_$val := st;
end;

function rrp_$ref(in v: integer32): status_$t;
var
  st: status_$t;
begin
  st.all := v;
  st.modc := 18;
  st.code := 53;
  rrp_$ref := st;
end;

procedure get(v: integer32; out status: status_$t);
begin
  status := by_val^(v);
end;

procedure rrp_$run(v: integer32); options(val_param);
var
  s, t: status_$t;
  guard: integer32;
begin
  guard := 77;
  by_val := addr(rrp_$val);
  by_ref := addr(rrp_$ref);
  get(v, s);
  exec_$logv_l(s.all);
  t := by_ref^(v);
  exec_$logv_l(t.modc);
  exec_$logv_l(t.code);
  exec_$logv_l(guard);
end;
