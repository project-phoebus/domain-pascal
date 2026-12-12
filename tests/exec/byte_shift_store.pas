{ Execution test: `rshft' and `lshft' of one-byte `0..255' elements,
  combined with `!' and stored into a byte (bead domain-pascal-a7sv).
  The m68k code shifts at the byte's width (`lsr.b', `lsl.b', `add.b' for
  a shift by one), as Apollo's deslib cipher_function does (Reported by
  ../source: SR10.2 /lib/swtlib 0x1ED24); the byte stored is the low byte
  of the 32-bit result (owner's ruling, reference-clarifications "Lshft
  of a 16-bit operand").  a = 16#AB, 16#CD, 16#EF, 16#81:
  rshft(a[1], 3) ! lshft(a[4], 5) = 16#15 ! 16#20 = 53;
  lshft(a[1], 1) ! rshft(a[2], 7) = 16#56 ! 1 = 87;
  lshft(a[3], 4) = 16#F0 = 240.

  call: BSS_$RUN
  expect:
    53
    87
    240
}
module bss;
%include 'exec.ins.pas';

type
  b4_t = packed array[1..4] of 0..255;

procedure bss_$run;
var
  a, b: b4_t;
begin
  a[1] := 16#AB;
  a[2] := 16#CD;
  a[3] := 16#EF;
  a[4] := 16#81;
  b[1] := rshft(a[1], 3) ! lshft(a[4], 5);
  b[2] := lshft(a[1], 1) ! rshft(a[2], 7);
  b[3] := lshft(a[3], 4);
  exec_$log_w(b[1]);
  exec_$log_w(b[2]);
  exec_$log_w(b[3]);
end;
