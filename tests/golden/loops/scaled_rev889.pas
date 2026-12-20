{ codegen-patterns 7.4, "Rev 8.89": an array through a pointer is reached by
  the scaled index, stepped (reported by domain-c; beads domain-pascal-bsw02,
  domain-pascal-kyr9w):

  - konst: add_be_eval, DOMAIN C 6.9's cc.a88k 0x05C26C `moveq #9,D0; moveq
    #4,D1; clr.l (30,A0,D1.l); addq.l #4,D1; dbf';
  - flags: 0x0925A2 `moveq #15,D0; moveq #1,D1; clr.b (-25,A6,D1.w); addq.w
    #1,D1; dbf', bytes by the index itself.

  The loops with run-time bounds (0x2A9D12, 0x077820, 0x25284C) are best
  effort: tests/exec/loops_rev889.pas. }
module scaled_rev889;

type
  eval_t = record
    kind: integer;
    w: array [1..16] of integer;
    opnd: array [1..10] of univ_ptr;
  end;
  eval_ptr_t = ^eval_t;
  bytes_t = array [1..16] of boolean;

procedure konst(p: eval_ptr_t); options(val_param);
var
  k: integer;
begin
  for k := 1 to 10 do
    p^.opnd[k] := nil;
end;

procedure clear(var f: univ bytes_t); extern;

procedure flags;
var
  f: bytes_t;
  k: integer;
begin
  for k := 1 to 16 do
    f[k] := false;
  clear(f);
end;
