{ include/ptrint.ins.pas - PtrInt, a signed integer the size of a
  pointer: a portable spelling for code that keeps an address in an
  integer (owner, 2026-11-12; docs/aarch64.md, "integer64 and
  PtrInt").  A type transfer between it and any pointer type is
  always of equal sizes (ref "Type Transfer Functions", p. 4-197).

  integer32 where pointers are 4 bytes (the m68k and
  aarch64_be-apollo-domainos), dpc's integer64 (a 64-bit integer, not
  in the reference) where they are 8.  _PTR__32 is a conditional
  variable dpc predeclares (owner, 2026-12-17; not in the reference;
  docs/reference-clarifications.md), like _ISP__M68K (ref 4.7,
  p. 4-46): true where pointers are 4 bytes. }

%if _PTR__32 %then
type
  PtrInt = integer32;
%else
type
  PtrInt = integer64;
%endif
