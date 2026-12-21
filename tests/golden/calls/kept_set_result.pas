{ Golden: codegen-patterns 1.1, "Two calls in one statement", with set
  results: the first in the frame, `or.l (-n,A6),D0' (cc.a88k getphase
  0x0A1544; bead domain-pascal-4kg78).  Two statements share the slot
  (cc.a88k add_pn 0x0A3032, both at (-24,A6)). }
module kept_set_result;
type
  s_t = set of 0..31;
function g(x: integer32): s_t; options(val_param); extern;

var
  r, t: s_t;

procedure two(a, b: integer32); options(val_param);
begin
  r := g(a) + g(b);
  t := g(b) * g(a);
end;
