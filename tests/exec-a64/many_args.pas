{ aarch64 execution test (docs/aarch64.md, "Calls"): calls whose
  arguments outnumber the evaluation stack's ten registers.  Eight
  integers and three reals all go in registers (x0-x7, v0-v2): they are
  staged in the stack area and loaded right before the call, to C, to
  Pascal and through a routine pointer; pmany's own arithmetic, real
  words with more than ten operands, stages them the same way.  Nine
  integers, the ninth on the stack, in an expression that holds three
  values already: the evaluation stack rotates, its values kept in the
  frame, so that sp stays at the stack argument.

  call: MA_$RUN
  expect:
    1754.000
    1754.000
    1754.000
    1755.000
    -18065
    -18065
}
module ma;

type
  many_t = ^function (a, b, c, d, e, f, g, h: integer32; x: double; y: real;
                      z: double): double; options(val_param);

function exec_$many(a, b, c, d, e, f, g, h: integer32; x: double; y: real;
                    z: double): double; options(val_param); extern;
function exec_$nine(a, b, c, d, e, f, g, h, i: integer32): integer32; options(val_param); extern;

function pmany(a, b, c, d, e, f, g, h: integer32; x: double; y: real;
               z: double): double; options(val_param);
begin
  pmany := a + 2 * b + 3 * c + 4 * d + 5 * e + 6 * f + 7 * g + 8 * h + x * 100.0 + y * 1000.0
           + z * 10000.0;
end;

function pnine(a, b, c, d, e, f, g, h, i: integer32): integer32; options(val_param);
begin
  pnine := a + b + c + d + e + f + g + h + i * 1000;
end;

procedure ma_$run;
var
  m: many_t;
  a, b, c, x: integer32;
begin
  writeln(exec_$many(1, 2, 3, 4, 5, 6, 7, 8, 0.5, 0.25, 0.125):1:3);
  writeln(pmany(1, 2, 3, 4, 5, 6, 7, 8, 0.5, 0.25, 0.125):1:3);
  m := addr(exec_$many);
  writeln(m^(1, 2, 3, 4, 5, 6, 7, 8, 0.5, 0.25, 0.125):1:3);
  m := addr(pmany);
  writeln(1.0 + m^(1, 2, 3, 4, 5, 6, 7, 8, 0.5, 0.25, 0.125):1:3);
  a := 1;
  b := 2;
  c := 3;
  x := a + (b * (c - exec_$nine(1, 2, 3, 4, 5, 6, 7, 8, 9)));
  writeln(x:1);
  x := a + (b * (c - pnine(1, 2, 3, 4, 5, 6, 7, 8, 9)));
  writeln(x:1);
end;
