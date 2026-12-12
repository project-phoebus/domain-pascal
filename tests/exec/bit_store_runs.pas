{ Execution test: with --merge-constant-stores, consecutive stores of
  `false' (or `true') into one-bit fields of one byte are one `andi.b'
  (or `ori.b') of the byte (bead domain-pascal-jegn; Reported by
  ../source: SR10.2 /lib/swtlib wild_$names 0x13C1A `andi.b
  #3,(-3906,A2)', 0x13D12 `ori.b #48,(-3906,A2)').  The other bits of
  the byte keep their values; a pointer stepped with `univ_ptr(
  integer32(p) + 1)' (`addq.l #1,An', wild_$strcmp 0x12EA6) reads the
  next byte.  r starts with every flag true; a, b, c, d are cleared and
  b, c set again: a, b, c, d, e = 0, 1, 1, 0, 1 (e untouched).  Then the
  count of '/' in 'a/b//c' read through the stepped pointer: 3.

  dpc: --merge-constant-stores
  call: BSR_$RUN
  expect:
    0
    1
    1
    0
    1
    3
}
module bsr;
%include 'exec.ins.pas';

{ addr32: an integer that holds an address, integer32 on the m68k as at
  the image's site; PtrInt (dpc's include/ptrint.ins.pas) elsewhere. }
%if _ISP__M68K %then
type
  addr32 = integer32;
%else
%include 'ptrint.ins.pas';
type
  addr32 = PtrInt;
%endif

type
  r_t = packed record
    n: integer;
    a, b, c, d, e: boolean;
  end;
  str_t = array[1..6] of char;

procedure clear(in out r: r_t);
begin
  r.a := false; r.b := false; r.c := false; r.d := false;
  r.b := true; r.c := true;
end;

function slashes(in s: univ str_t; n: integer): integer;
var
  p: ^char;
  i, k: integer;
begin
  p := addr(s);
  k := 0;
  for i := 1 to n do begin
    if p^ = '/' then k := k + 1;
    p := univ_ptr(addr32(p) + 1);
  end;
  slashes := k;
end;

procedure bsr_$run;
var
  r: r_t;
  s: str_t;
begin
  r.n := 7;
  r.a := true; r.b := true; r.c := true; r.d := true; r.e := true;
  clear(r);
  exec_$log_w(ord(r.a));
  exec_$log_w(ord(r.b));
  exec_$log_w(ord(r.c));
  exec_$log_w(ord(r.d));
  exec_$log_w(ord(r.e));
  s := 'a/b//c';
  exec_$log_w(slashes(s, 6));
end;
