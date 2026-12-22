{ Execution test (bead domain-pascal-91zm): a word that a function returns
  times (div, mod) a computed longword, on either side (/lib/ftnlib
  ftn_array_el_size 0x11584..0x1159A: the call first, the pad after the
  longword's first load).
  call: MCW_$TRY w:3
  call: MCW_$TRY w:-2
  expect:
    1200072
    1200072
    8333
    9
    3600016
    -800048
    -800048
    -12500
    5
    -2400004
}
module mcw;
%include 'exec.ins.pas';

type
  bounds_t = record
    lo: integer32;
    hi: integer32;
  end;

function mcw_$size(n: integer): integer; options(val_param);
begin
  mcw_$size := n * 4;
end;

function mcw_$long(n: integer; in b: bounds_t): integer32; options(val_param);
begin
  mcw_$long := (b.hi - b.lo + 1) * mcw_$size(n);
end;

procedure mcw_$try(n: integer); options(val_param);
var
  b: bounds_t;
  k: integer32;
begin
  b.lo := -5;
  b.hi := 100000;
  k := mcw_$size(n) * (b.hi - b.lo + 1);
  exec_$logv_l(k);
  exec_$logv_l(mcw_$long(n, b));
  k := (b.hi - b.lo) div mcw_$size(n);
  exec_$logv_l(k);
  k := (b.hi - b.lo) mod mcw_$size(n);
  exec_$logv_l(k);
  k := (b.hi * 3 + 1) * mcw_$size(n) + mcw_$size(1);
  exec_$logv_l(k);
end;
