{ Packed fields given more bits than they need: all of the byte or word
  holds the value (ref 3.15.5 p. 3-61; bead domain-pascal-w7kr).
  call: MM_$RUN
  expect:
    31
    31
    5
    31
    1
    1011
    0
    1010
    5
    6
}
module mm;
%include 'exec.ins.pas';
type
  d_t = packed record
    class: [byte] 0..31;
    f7, f6, f5, f4, f3, f2, f1, f0: boolean;
    b: [byte] boolean;
    s: [byte] set of 0..3;
    w: [word] 0..31;
  end;
  v_t = record
    case integer of
      1: (d: d_t);
      2: (h: array[1..6] of [byte] 0..255);
  end;
var
  v: static v_t;
  acc: static integer32 := 0;

procedure bit(b: boolean); options(val_param, internal);
begin
  acc := acc * 10;
  if b then acc := acc + 1;
end;

procedure mm_$run;
begin
  v.h[1] := 255; v.h[2] := 0; v.h[3] := 0; v.h[4] := 255; v.h[5] := 0; v.h[6] := 0;
  { all eight bits of the byte are the class's }
  v.d.class := 31;
  exec_$log_l(v.h[1]);
  { the flags beside it leave it alone, and it them }
  v.d.f7 := true; v.d.f0 := true;
  exec_$log_l(v.d.class);
  acc := 5;
  v.d.class := 0; v.d.class := v.d.class + 31;
  if not (v.d.f7 and v.d.f0) or v.d.f6 or v.d.f1 then acc := 0;
  exec_$log_l(acc);
  exec_$log_l(v.h[1]);
  v.d.class := 0;
  if not v.d.f7 then exec_$log_l(0) else exec_$log_l(1);
  acc := 0;
  v.d.class := 15; bit(v.d.class in [1..15]);
  v.d.class := 16; bit(v.d.class in [1..15]);
  v.d.class := 20; bit(v.d.class in [1, 20]);
  v.d.class := 9;  bit(v.d.class in [1, 9]);
  exec_$log_l(acc);
  { the set beside the boolean fills its byte too }
  v.d.b := true; v.d.s := [];
  exec_$log_l(v.h[4]);
  acc := 0;
  v.d.s := [1]; v.d.s := v.d.s + [3];
  bit(v.d.b); v.d.b := false; bit(v.d.b); bit(3 in v.d.s); bit(2 in v.d.s);
  exec_$log_l(acc);
  v.d.w := 5;
  exec_$log_l(v.d.w);
  exec_$log_l(sizeof(d_t));
end;
