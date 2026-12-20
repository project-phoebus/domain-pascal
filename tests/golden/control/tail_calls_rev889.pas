{ Golden: codegen-patterns 7.1 "A tail can have an inner join in it", its
  Rev 8.89 note (bead domain-pascal-m8q6a): three arms end in the same
  call and share the last arm's `bsr'; the first two, which also have the
  call before it in common, keep that one each (il_utils_$adjust_uc
  cc.m68k 0x7DDF4..0x7DE12 and 0x7DE86..0x7DEA4, the `bsr' at 0x7DFE0). }
module tail_calls_rev889;
type
  node_ptr_t = ^node_t;
  node_t = record
    kind: integer;
    next, left, right: node_ptr_t;
  end;

procedure adjust(p: node_ptr_t; d: integer); options(val_param);
begin
  case p^.kind of
    0: begin
        p^.kind := 7;
        adjust(p^.left, d);
        adjust(p^.right, d);
      end;
    1: begin
        adjust(p^.next, d);
        adjust(p^.left, d);
        adjust(p^.right, d);
      end;
    2: adjust(p^.next, d);
    3: p^.kind := d;
  end;
end;
