{ Golden: codegen-patterns 12.4 R8, "Rev 8.89, two branches on one compare"
  (bead domain-pascal-w1o09, reported by domain-c): the value in memory is
  loaded, compared once, and both branches read the flags (sort_ap_table,
  cc.a88k 0x26AD22). }
module one_compare_rev889;
var
  limit: extern integer32;

procedure take(v: integer32); options(val_param); extern;

procedure order(a: integer32); options(val_param);
begin
  if a <= limit then begin
    if a = limit then
      take(1)
    else
      take(2);
  end;
end;
