{ Rev 8.89 holds pointer parameters in address registers whatever their
  uses, `b' here only compared and passed on (codegen-patterns 12.2, "Pointers in
  data registers"; bead domain-pascal-xhhv9): life_$union_lifetimes,
  cc.a88k 0x242002 `movea.l (12,A6),A3; movea.l (8,A6),A2; cmpa.l A3,A2;
  beq; pea (A2); bsr'. }
module pointers_rev889;

define union_lifetimes;

type
  life_ptr_t = ^life_t;
  life_t = record
    root: life_ptr_t;
    size: integer32;
  end;

procedure joined(a, b: life_ptr_t); options(val_param); extern;

procedure union_lifetimes(a, b: life_ptr_t); options(val_param);
begin
  if a <> b then begin
    joined(a, b);
    if a^.size = 0 then
      a^.size := 1;
    joined(b, a);
  end;
end;
