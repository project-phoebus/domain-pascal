{ Golden test: codegen-patterns 12.4 R8, a pointer loaded through a kept
  one takes a fresh register.  /sys/mgrs/uds uds_$pre_fork 0x8750: `movea.l
  (A2),A0; movea.l (A0),A1'; bead domain-pascal-t08b1. }
module pointer_through_kept;
type
  in_t = record a: integer32; b: integer end;
  in_p = ^in_t;
  out_t = record p, q: in_p end;
  out_p = ^out_t;

procedure use_$it(in i: integer32); options(val_param); extern;

procedure ptk_$one(in h: out_p);
begin
  if h^.p <> nil then use_$it(h^.p^.a);
end;
