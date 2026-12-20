{ Cross-jumping past an inner join (codegen-patterns 7.1 "Identical ends
  of the two parts"; bead domain-pascal-dl92m): the shared tail has the
  end of an `if' inside.  AUDIT_$CONTROL 0xE71640..0xE71666: the first
  arm's inner `then' part ends in `bra.s 0xE71662', the second arm's last
  store. }
module cross_jump_inner;
procedure control(in on: boolean; in n: integer; var s: integer; out status: integer32);
begin
  if on then begin
    if n > 1 then
      s := n - 1;
  end
  else
    s := n + 1;
  status := 0;
end;

procedure round(in wide: boolean; in n: integer32; var q: integer32; var w: integer);
var
  k: integer32;
begin
  k := n;
  if wide then begin
    w := 1;
    if k < 0 then
      k := k + 3;
    q := k;
  end
  else begin
    w := 2;
    if k < 0 then
      k := k + 3;
    q := k;
  end;
end;
