{ Execution test (bead domain-pascal-jpbco), forms of SR10.2 /lib/tfp:
  - a 2-byte record as a function's result, in D0 as a word
    (purify_mt_status 0x990A), directly and through a routine pointer;
  - bytes shifted left and added as longwords (senseinfo 0x16F0C), the
    top bits set, so that a word or signed shift would show;
  - a 2-byte set for a `univ' parameter of 4 bytes: the set's own address
    (set_label_mode 0x95A8).
  dpc: --compiler-revision=8.7.127

  call: TPF_$RUN
  expect:
    1
    0
    1
    0
    1
    -2004318072
    65280
    255
    1
    0
    1
    55
}
module tpf;
%include 'exec.ins.pas';

type
  st_t = packed record
    b15, b14, b13, b12, b11, b10, b9, b8,
    b7, b6, b5, b4, b3, b2, b1, b0: boolean;
  end;
  sense_t = packed record
    b0, b1, b2, b3: 0..255;
  end;
  modes_t = set of 0..9;
  packed_t = packed record
    a: 0..4095;
    m: modes_t;
    c: 0..1023;
  end;
  arg_t = record
    m: modes_t;
    pad: integer;
  end;
  pure_p = ^function(s: st_t): st_t; val_param;

var
  s: st_t;
  f: packed_t;

function tpf_$pure(s: st_t): st_t; val_param;
var
  p: st_t;
begin
  p := s;
  p.b13 := false;
  p.b1 := false;
  tpf_$pure := p;
end;

function info(in x: sense_t): integer32; internal;
begin
  info := lshft(x.b0, 24) + lshft(x.b1, 16) + lshft(x.b2, 8) + x.b3;
end;

procedure bit(b: boolean); internal;
begin
  exec_$logv_l(ord(b));
end;

procedure show(in x: univ arg_t);
begin
  bit(0 in x.m);
  bit(5 in x.m);
  bit(9 in x.m);
end;

procedure tpf_$run;
var
  t: st_t;
  q: pure_p;
  x: sense_t;
  guard: integer;
begin
  guard := 55;
  s.b15 := true; s.b13 := true; s.b1 := true; s.b0 := true; s.b7 := false;
  t := tpf_$pure(s);
  bit(t.b15);
  bit(t.b13);
  bit(t.b0);
  q := addr(tpf_$pure);
  t := q^(s);
  bit(t.b1);
  bit(t.b15);
  x.b0 := 16#88; x.b1 := 16#88; x.b2 := 16#88; x.b3 := 16#88;
  exec_$logv_l(info(x));
  x.b0 := 0; x.b1 := 0; x.b2 := 255; x.b3 := 0;
  exec_$logv_l(info(x));
  x.b2 := 0; x.b3 := 255;
  exec_$logv_l(info(x));
  f.a := 4095; f.c := 1023;
  f.m := [0, 9];
  show(f.m);
  exec_$logv_l(guard);
end;
