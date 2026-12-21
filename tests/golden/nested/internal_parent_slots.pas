{ Golden: codegen-patterns 6, "Frame: a 4-byte static-link slot": a
  routine nested in an internal one has two slots (cc.a88k 0x068DF4,
  0xE45122 `link #-8'), one nested in a public one has one (0xE1359C
  `link #-4'; bead domain-pascal-gvhlo). }
module internal_parent_slots;
procedure ext(v: integer32); options(val_param); extern;

procedure pub(a: integer32); options(val_param);
var k: integer32;
  procedure in_pub(b: integer32); options(val_param);
  begin
    k := k + b;
    ext(k);
  end;
begin
  k := a;
  in_pub(1);
  in_pub(2);
end;

procedure priv(a: integer32); options(val_param); internal;
var k: integer32;
  procedure in_priv(b: integer32); options(val_param);
  begin
    k := k + b;
    ext(k);
  end;
begin
  k := a;
  in_priv(1);
  in_priv(2);
end;

procedure top;
begin
  priv(1);
  priv(2);
end;
