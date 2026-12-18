{ Execution test: arguments converted for a by-address parameter.  A set
  taken as an integer for an `in integer32' (bead domain-pascal-epys: its
  own address was passed), in the unit's data, through a pointer and in the
  frame; an integer taken as another type of its own size, in place; and a
  real expression for a `univ' parameter of another type, the bits of its
  single (/lib/gprlib gdm_debug 0x46AF4; gap 171, bead domain-pascal-jt4w),
  an integer times a constant computed as a single (gap 172).

  call: CA_$RUN
  warns: best effort (not byte-identical)
  expect:
    5
    -32768
    5
    9
    8
    3
    1069547520
    1091567616
    1075838976
}
module converted_args;
%include 'exec.ins.pas';
type
  word_set_t = set of 0..15;
  pair_t = record s: word_set_t; after: integer; end;
var
  p: pair_t;

procedure take(in x: integer32);
begin
  exec_$log_l(x);
end;

procedure take_w(in x: integer);
begin
  exec_$log_l(x);
end;

procedure bits(in x: univ integer32);
begin
  exec_$log_l(x);
end;

procedure through(in q: pair_t);
var
  f: word_set_t;
begin
  take(integer(q.s));
  f := [0, 3];
  take(integer(f));
  f := f - [0];
  take(integer(f));
end;

procedure reals(in n: integer; in r: real);
var
  x: real;
begin
  bits(r * 0.5);
  bits(n * r);
  x := n * 0.8333333;
  bits(x);
end;

procedure ca_$run;
begin
  p.after := 77;
  p.s := [0, 2];
  take(integer(p.s));
  p.s := [15];
  take(integer(p.s));
  p.s := [0, 2];
  through(p);
  p.s := [0, 1];
  take_w(integer(p.s));
  reals(3, 3.0);
end;
