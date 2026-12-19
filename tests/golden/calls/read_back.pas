{ codegen-patterns 12.1, "Read back before the test": a local passed by
  address to a function is read back between the call and the test of its
  result, DIR_$DO_OP_CREATE_DIR 0xE526D2 `lea (24,SP),SP; movea.l
  (-132,A6),A0; tst.b D0; bpl.s'.  Bead domain-pascal-kgah. }
module read_back;

type
  ent_t = record kind: integer; size: integer; end;
  ent_p = ^ent_t;

function find(in key: integer; out e: ent_p): boolean; extern;

define size_of, kind_of;

procedure size_of(in key: integer; out n: integer);
var e: ent_p;
begin
  n := 0;
  if find(key, e) then n := e^.size;
end;

{ The branch's arm reads it. }
procedure kind_of(in key: integer; out n: integer);
var e: ent_p;
begin
  if not find(key, e) then n := 0 else n := e^.kind;
end;
