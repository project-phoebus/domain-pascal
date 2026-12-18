{ Execution test (/lib/gprlib gap 118, bead domain-pascal-4f1m): pointers
  stepped in statements of their own after an access through them, made
  `(An)+`: a longword copy with both steps, a byte read and a store, a
  clear; and steps that must stay apart: another size than the access, the
  pointer read again in the access, a second step.

  call: PS_$RUN
  warns: best effort (not byte-identical)
  expect:
    11
    22
    33
    104
    101
    0
    0
    33
    22
    44
}
module pointer_steps;
%include 'exec.ins.pas';
%if _ISP__M68K %then
type
  PtrInt = integer32;
%else
%include 'ptrint.ins.pas';
%endif
type
  lp_t = ^integer32;
  cp_t = ^char;
var
  a, b: array[1..4] of integer32;
  s: array[1..4] of char;

procedure copy(src, dst: univ_ptr; n: integer); options(val_param);
var
  p, q: lp_t;
  i: integer;
begin
  p := src;
  q := dst;
  for i := 1 to n do begin
    q^ := p^;
    p := univ_ptr(PtrInt(p) + 4);
    q := univ_ptr(PtrInt(q) + 4);
  end;
end;

procedure chars(src: univ_ptr; n: integer); options(val_param);
var
  p: cp_t;
  c: char;
  i: integer;
begin
  p := src;
  for i := 1 to n do begin
    c := p^;
    p := cp_t(PtrInt(p) + 1);
    exec_$log_l(ord(c));
    p := cp_t(PtrInt(p) + 1);
  end;
end;

procedure clear(dst: univ_ptr; n: integer); options(val_param);
var
  q: lp_t;
  i: integer;
begin
  q := dst;
  for i := 1 to n do begin
    q^ := 0;
    q := univ_ptr(PtrInt(q) + 4);
  end;
end;

{ every second longword: the step is not the access's size }
procedure sparse(src: univ_ptr; n: integer); options(val_param);
var
  p: lp_t;
  l: integer32;
  i: integer;
begin
  p := src;
  for i := 1 to n do begin
    l := p^;
    p := univ_ptr(PtrInt(p) + 8);
    exec_$log_l(l);
  end;
end;

procedure ps_$run;
begin
  a[1] := 11;  a[2] := 22;  a[3] := 33;  a[4] := 44;
  copy(addr(a), addr(b), 3);
  exec_$log_l(b[1]);
  exec_$log_l(b[2]);
  exec_$log_l(b[3]);
  s[1] := 'h';  s[2] := '-';  s[3] := 'e';  s[4] := '-';
  chars(addr(s), 2);
  clear(addr(b), 2);
  exec_$log_l(b[1]);
  exec_$log_l(b[2]);
  exec_$log_l(b[3]);
  sparse(addr(a[2]), 2);
end;
