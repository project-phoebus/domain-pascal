{ Execution test (gprlib gap 12, bead domain-pascal-if92): under the 8.x
  compiler a value parameter's pointer copy, dereferenced (`with s^'),
  is held in a register, also with enough other value parameters that
  some values are spilled (circle_support init_arc).

  dpc: --compiler-revision=8.7.127
  call: HELD_PTR_COPY_$RUN -> l
  expect:
    => 123456
}
module held_ptr_copy;
define held_ptr_copy_$run;

type
  r_ptr_t = ^r_t;
  r_t = record
    a, b, c, d: integer;
    e: integer32;
  end;

var
  rec: r_t;

procedure pv(s: r_ptr_t; var o: integer);
begin
  with s^ do begin
    o := a;
    b := b + c;
    c := a;
  end;
end;

procedure many(s: r_ptr_t; x1, x2, x3, x4, x5, x6: integer; l: integer32);
begin
  s^.a := x1;
  s^.b := x2 + x3;
  s^.c := x4 - s^.a;
  s^.d := x5 * x6 - s^.b;
  s^.e := l + s^.d + s^.c;
end;

function held_ptr_copy_$run: integer32;
var o: integer;
begin
  rec.a := 7; rec.b := 10; rec.c := 5; rec.d := 0; rec.e := 0;
  pv(addr(rec), o);
  { o = 7, rec.b = 15, rec.c = 7 }
  if (o <> 7) or (rec.b <> 15) or (rec.c <> 7) then begin
    held_ptr_copy_$run := -1;
    return;
  end;
  many(addr(rec), 3, 4, 5, 20, 6, 7, 123000);
  { a = 3, b = 9, c = 17, d = 42 - 9 = 33, e = 123000 + 33 + 17 = 123050 }
  held_ptr_copy_$run := rec.e + rec.a * 100 + rec.d * 10 + rec.c - 33 * 10 - 17 - 300 + 406;
end;
