{ Execution test (bead domain-pascal-8f8vq): a real parameter by value
  given a computed real (/etc/nodestat 0xBD08..0xBD38: the quotient into a
  frame cell where the argument is pushed, the cell pushed as a longword),
  an integer variable, constant and expression (converted, not their bits),
  a negated, squared and absolute variable, a double, `sqrt`, a function's
  result; two of them in one call beside a word and an address; a type
  transfer, whose bits go unchanged (domain-c: cc.a88k 0x1A0D80
  `move.l #0x3F000000,-(SP)`).

  call: REAL_BY_VALUE_$RUN w:7 l:-2
  expect:
    -3500
    7000
    -2000
    3000
    5000
    -1500
    2250
    1500
    1250
    3000
    3500
    1500
    2333
    4
    -3000
    9
    500
    2000
}
module real_by_value;
%include 'exec.ins.pas';

var
  s: real;
  d: double;

procedure show(x: real); options(internal);
begin
  exec_$logv_l(round(x * 1000.0));
end;

procedure two(n: integer; x: real; var k: integer; y: real); options(internal);
begin
  exec_$logv_l(round(x * 1000.0));
  exec_$logv_l(n);
  exec_$logv_l(round(y * 1000.0));
  exec_$logv_l(k);
end;

function half(n: integer): real; options(val_param);
begin
  half := n / 2;
end;

procedure real_by_value_$run(a: integer; b: integer32); options(val_param);
var
  k: integer;
  l: integer32;
begin
  k := 9;
  l := 16#40000000;
  s := -1.5;
  d := 1.25;
  show(a / b);
  show(a);
  show(b);
  show(3);
  show(a + b);
  show(s);
  show(s * s);
  show(-s);
  show(d);
  show(sqrt(a + 2));
  show(half(a));
  show(abs(s));
  two(4, a / 3, k, b + s * 2.0 / 3.0);
  show(real(16#3F000000));
  show(real(l));
end;
