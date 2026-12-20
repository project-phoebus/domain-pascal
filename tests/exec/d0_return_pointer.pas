{ Execution test: `d0_return` on a routine pointer type (ref 5.5.10,
  p. 5-20; domain-c's gap 121, bead domain-pascal-tm13t): the result of a
  call through it is read from D0, and a routine with the option fits a
  type without it.

  call: D0P_$RUN l:5 -> l
  call: D0P_$PLAIN l:6 -> l
  dpc: --compiler-revision=8.89
  warns: best effort
  expect:
    => 105
    => 206
}
module d0_return_pointer;
type
  r_t = record id: integer32; next: ^r_t; end;
  r_p = ^r_t;
  make_p = ^function (id: integer32): r_p; options(val_param, d0_return);
  plain_p = ^function (id: integer32): r_p; options(val_param);
var
  a: r_t;

function make(id: integer32): r_p; options(val_param, d0_return);
begin
  a.id := id;
  a.next := nil;
  make := addr(a);
end;

function through(m: make_p; id: integer32): integer32; options(val_param);
var e: r_p;
begin
  e := m^(id);
  e^.id := e^.id + 100;
  through := e^.id;
end;

function plain(m: plain_p; id: integer32): integer32; options(val_param);
var e: r_p;
begin
  e := m^(id);
  plain := e^.id + 200;
end;

function d0p_$run(id: integer32): integer32; options(val_param);
begin
  d0p_$run := through(addr(make), id);
end;

function d0p_$plain(id: integer32): integer32; options(val_param);
begin
  d0p_$plain := plain(addr(make), id);
end;
