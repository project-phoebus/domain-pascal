{ Golden: codegen-patterns 3, "`a and then b`, `a or else b`" as a value
  (bead domain-pascal-vgz0k): every operand but the last branches, the
  last one's value is stored; then the false exit's `clr.b` and the true
  exit's `st`, each only when reached.  RING_$POLL_STICKY_BPHERR
  0xE762AC..0xE762BE (`sne D0; bra.s; clr.b D0`); scl_cmp, cc.m68k 0x4BB6A,
  with both exits (reported by domain-c). }
module short_circuit_last;
type
  p = ^r;
  r = record
    k: integer;
    s: boolean;
    t: p;
    n: integer;
  end;

function f(q: p): boolean; options(val_param); extern;

function both(q: p): boolean; options(val_param);
begin
  both := (q^.k = 122) and then (q^.n = 4);
end;

function either(q: p): boolean; options(val_param);
begin
  either := ((q^.k = 122) and then (q^.n <> 0)) or else ((q^.k = 129) and then not q^.t^.s);
end;

function called(q: p): boolean; options(val_param);
begin
  called := f(q) or else f(q^.t);
end;

{ One variable in both comparisons: loaded once (assert_byte_reach_is_possible,
  cc.m68k 0xBA852). }
function in_byte(q: p): boolean; options(val_param);
begin
  in_byte := (q^.n >= -128) and then (q^.n <= 127);
end;

{ The innermost operator's exit comes first: `st' before `clr.b' here (cc.m68k
  0xBC21C, 0xDB070). }
function inner(q: p): boolean; options(val_param);
begin
  inner := f(q) and then (f(q^.t) or else (q^.n = 4));
end;
