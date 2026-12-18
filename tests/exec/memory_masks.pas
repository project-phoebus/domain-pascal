{ Execution test (beads domain-pascal-p5li, domain-pascal-tnft,
  domain-pascal-y50y, domain-pascal-psoo; ../source /lib/gprlib gaps 147,
  145, 149 and 150): `not` of a variable in memory, a transferred variable
  passed by address, a constant mask on a set in memory, and a longword's
  `!` with a word constant.
  call: MM_$RUN
  expect:
    -305419897
    -4661
    0
    1
    305419896
    7
    65540
    305430396
    1
}
module mm;
%include 'exec.ins.pas';
type
  bits_t = set of 0..31;
  rec_t = record
    x: integer32; y: integer; b: boolean; s: bits_t;
  end;
  rec_ptr_t = ^rec_t;
  desc_t = integer32;
  view_t = record case integer of 0: (s: bits_t); 1: (l: integer32); end;
var
  rec: rec_t;
  held: rec_ptr_t;

procedure flip(in out r: rec_t);
begin
  r.x := ~r.x;
  r.y := ~r.y;
  r.b := not r.b;
end;

procedure get(out p: rec_ptr_t);
begin
  p := addr(rec);
end;

procedure same(in d: univ_ptr; out ok: boolean);
begin
  ok := d = addr(rec);
end;

function passed: integer;
var
  p: rec_ptr_t;
  a, b: boolean;
begin
  get(p);
  held := p;
  same(univ_ptr(p), a);
  same(univ_ptr(held), b);
  if a and b then passed := 7 else passed := 0;
end;

procedure mask(in out r: rec_t);
begin
  r.s := r.s * [2, 16, 20];
end;

procedure both(in a: integer32; out r: integer32; out z: boolean);
begin
  r := a ! 16#4000;
  z := (a ! 128) <> 0;
end;

procedure mm_$run;
var
  v: view_t;
  r: integer32;
  z: boolean;
begin
  rec.x := 16#12345678; rec.y := 16#1234; rec.b := true;
  flip(rec);
  exec_$log_l(rec.x);
  exec_$log_w(rec.y);
  exec_$log_w(ord(rec.b));
  flip(rec);
  exec_$log_w(ord(rec.b));
  exec_$log_l(rec.x);
  exec_$log_w(passed);
  rec.s := [0, 2, 5, 16, 31];
  mask(rec);
  v.s := rec.s;
  exec_$log_l(v.l);
  both(16#12343F7C, r, z);
  exec_$log_l(r);
  exec_$log_w(ord(z));
end;
