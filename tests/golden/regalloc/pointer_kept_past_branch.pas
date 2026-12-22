{ codegen-patterns 12.4 R8: a pointer read from `(An)` for a test is used
  again from its register behind the branch, in every compiler revision
  (/sys/mgrs/dds 0x84B2 `movea.l (A2),A0; btst #0,(1,A0); beq.s; pea
  (4,A0)`; bead domain-pascal-5mr5s). }
module pointer_kept_past_branch;
define twice;
type
  sock_t = record flags: set of 0..15; port: integer; n: integer32 end;
  sock_ptr_t = ^sock_t;
procedure twice(in h: sock_ptr_t; out ok: boolean);
begin
  ok := false;
  if (h^.n <> 0) and then (h^.port = 2) then
    ok := true;
end;
