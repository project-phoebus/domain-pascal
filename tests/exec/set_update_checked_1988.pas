{ Execution test (bead domain-pascal-d1yxi): a unit of 1988, whose compiler
  calls pas_$set_build for `s + [x]' (/etc/netmain_srvr 0x9918): the
  routine clamps an element to the set, so one outside it changes nothing.
  Each update must leave the words around the set alone.
  dpc: --compiler-date=1988-04-06 --program-forms
  call: SEC_$TRY w:5
  call: SEC_$TRY w:127
  call: SEC_$TRY w:128
  call: SEC_$TRY w:-1
  call: SEC_$TRY w:-121
  expect:
    1
    0
    0
    1
    0
    0
    0
    0
    0
    0
    0
    0
    0
    0
    0
}
module sec;
%include 'exec.ins.pas';

type
  s128_t = set of 0..127;
  rec_t = record
    before: integer32;
    s: s128_t;
    after: integer32;
  end;

procedure sec_$add(in out r: rec_t; in x: integer);
begin
  r.s := r.s + [x];
end;

procedure sec_$drop(in out r: rec_t; in x: integer);
begin
  r.s := r.s - [x];
end;

procedure sec_$build(in out r: rec_t; in x: integer);
begin
  r.s := [x];
end;

procedure sec_$try(x: integer); options(val_param);
var
  r: rec_t;
  k, n: integer;
begin
  r.before := 0;
  r.s := [];
  r.after := 0;
  sec_$add(r, x);
  n := 0;
  for k := 0 to 127 do
    if k in r.s then n := n + 1;
  exec_$logv_l(n);
  if (r.before <> 0) or (r.after <> 0) then exec_$logv_l(97);
  r.before := -1;
  r.after := -1;
  sec_$drop(r, x);
  if r.s = [] then exec_$logv_l(0) else exec_$logv_l(1);
  if (r.before <> -1) or (r.after <> -1) then exec_$logv_l(98);
  sec_$build(r, x);
  sec_$drop(r, x);
  if r.s = [] then exec_$logv_l(0) else exec_$logv_l(1);
  if (r.before <> -1) or (r.after <> -1) then exec_$logv_l(99);
end;
