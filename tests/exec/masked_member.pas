{ A masked element of an `in`: bytes, words and longwords, negative and
  above the set, the mask within the members or not (bead
  domain-pascal-r15z).
  call: MM_$RUN
  expect:
    1010
    1010
    10001
    110
    1000
    1011
}
module mm;
%include 'exec.ins.pas';
type
  w16 = 0..65535;
  r_t = record
    a: w16;
    i: integer;
    l: integer32;
    s: set of 0..31;
  end;
  pk_t = packed record
    u, v: 0..255;
  end;
var
  acc: static integer32 := 0;

procedure bit(b: boolean); options(val_param, internal);
begin
  acc := acc * 10;
  if b then acc := acc + 1;
end;

procedure done; internal;
begin
  exec_$log_l(acc);
  acc := 0;
end;

procedure words(a1, a2, a3, a4: integer32);
var
  r: r_t;
  n: integer;
begin
  r.s := [1, 9, 31];
  for n := 1 to 4 do begin
    case n of
      1: r.l := a1;
      2: r.l := a2;
      3: r.l := a3;
      4: r.l := a4;
    end;
    r.a := r.l & 65535;
    bit((r.a & 31) in r.s);
  end;
  done;
  for n := 1 to 4 do begin
    case n of
      1: r.l := a1;
      2: r.l := a2;
      3: r.l := a3;
      4: r.l := a4;
    end;
    if (r.l & 31) in r.s then bit(true) else bit(false);
  end;
  done;
end;

procedure mm_$run;
var
  r: r_t;
  k: pk_t;
  n: integer;
begin
  { 16#F0009 has member 9 in its low bits, 70000 member 16, -1 member 31 }
  words(16#F0009, 70000, -1, 32);
  r.s := [1, 9, 31];
  for n := 1 to 5 do begin
    r.i := n * 8 - 7 - 64;
    { -63, -55, -47, -39, -31: members 1, 9, 17, 25, 1 }
    if n = 2 then r.i := 16;
    if (r.i & 31) in r.s then bit(true) else bit(false);
  end;
  done;
  for n := 1 to 4 do begin
    k.u := 13;
    k.v := n * 16 + n + 3;
    { low bits 4, 5, 6, 7 }
    if (k.v & 15) in [5, 6, 13] then bit(true) else bit(false);
  end;
  done;
  { beyond the members: 41 is none, though 9 is }
  r.i := 9;
  bit((r.i & 63) in r.s);
  r.i := 41;
  bit((r.i & 63) in r.s);
  bit((r.i & 63) in r.s);
  bit(false);
  done;
  r.l := 41;
  bit((r.l & 31) in r.s);
  bit((r.l & 63) in r.s);
  r.l := 16#10001;
  bit((r.l & 63) in r.s);
  bit((r.l & 15) in r.s);
  done;
end;
