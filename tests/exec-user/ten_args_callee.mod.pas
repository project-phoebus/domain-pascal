{ The other unit of ten_args.pas. }
module ten_args_callee;
type
  pair_t = record a, b: integer32 end;
procedure exec_$logv_l(in v: integer32); options(val_param); extern;

procedure ten(a: integer32; b: integer; c: integer32; d: integer; e, f, g, h: integer32;
  i: integer; j: char; k: integer32; in out l: integer32); options(val_param);
begin
  exec_$logv_l(a);
  exec_$logv_l(b);
  exec_$logv_l(c);
  exec_$logv_l(d);
  exec_$logv_l(e);
  exec_$logv_l(f);
  exec_$logv_l(g);
  exec_$logv_l(h);
  exec_$logv_l(i);
  exec_$logv_l(ord(j));
  exec_$logv_l(k);
  l := l + 1;
end;

function ten_pair(a, b, c, d, e, f, g, h: integer32; i: integer; j: integer32): pair_t;
  options(val_param);
var r: pair_t;
begin
  r.a := a + b + c + d + e + f + g + h + j;
  r.b := i;
  ten_pair := r;
end;
