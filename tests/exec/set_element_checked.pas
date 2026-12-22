{ Execution test (bead domain-pascal-i07xd): under 8.7(127) an element that
  may lie outside a set variable of more than a longword is checked
  (/lib/awslib 0xE238 a byte, 0xEF4E a word, 0xE2E6 an update): `in' is
  false and an update changes nothing, where the kernel's compiler reads and
  writes a byte beside the set.
  dpc: --compiler-revision=8.7.127 --size-class-layout
  call: SEC_$TRY w:5
  call: SEC_$TRY w:47
  call: SEC_$TRY w:48
  call: SEC_$TRY w:127
  call: SEC_$TRY w:200
  call: SEC_$TRY w:-5
  expect:
    1
    1
    0
    0
    1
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
  levels_t = set of 0..47;
  rec_t = record
    before: integer;
    s: levels_t;
    after: integer;
  end;
  byte_t = [byte] 0..255;
  key_t = record
    pad: byte_t;
    b: byte_t;
  end;

procedure sec_$clear(out r: rec_t);
begin
  r.before := 0;
  r.s := [];
  r.after := 0;
end;

procedure sec_$add(in out r: rec_t; in level: integer);
begin
  r.s := r.s + [level];
end;

procedure sec_$drop(in out r: rec_t; in level: integer);
begin
  r.s := r.s - [level];
end;

procedure sec_$test(in r: rec_t; in level: integer; in k: key_t);
begin
  if level in r.s then exec_$logv_l(1) else exec_$logv_l(0);
  if k.b in r.s then exec_$logv_l(1) else exec_$logv_l(0);
end;

procedure sec_$try(level: integer); options(val_param);
var
  r: rec_t;
  k: key_t;
begin
  k.b := level;
  sec_$clear(r);
  sec_$add(r, level);
  sec_$test(r, level, k);
  sec_$drop(r, level);
  sec_$test(r, level, k);
  if (r.before <> 0) or (r.after <> 0) then exec_$logv_l(99);
end;
