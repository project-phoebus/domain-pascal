{ Execution test: comparisons with products of constants, done in 32 bits
  (bead domain-pascal-v6xl2): a signed and an unsigned word, either side,
  and a product passed as an argument.

  call: CONST_PRODUCTS_$S w:7 -> l
  call: CONST_PRODUCTS_$S w:8 -> l
  call: CONST_PRODUCTS_$S w:-1 -> l
  call: CONST_PRODUCTS_$U w:65535 -> l
  call: CONST_PRODUCTS_$U w:3 -> l
  call: CONST_PRODUCTS_$A -> l
  expect:
    => 1
    => 6
    => 1
    => 0
    => 1
    => 12
}
module const_products;
const
  board = 4;
type
  word_t = 0..65535;

function const_products_$s(x: integer): integer32; options(val_param);
var
  n: integer32;
begin
  n := 0;
  if x < 2 * board then
    n := n + 1;
  if x = 2 * board then
    n := n + 2;
  if 2 * board <= x then
    n := n + 4;
  const_products_$s := n;
end;

function const_products_$u(x: word_t): integer32; options(val_param);
begin
  const_products_$u := 0;
  if x < 2 * board then
    const_products_$u := 1;
end;

function twice(a: univ integer): integer32; internal;
begin
  twice := a;
end;

function by_address(in a: univ integer): integer32;
begin
  by_address := a;
end;

function const_products_$a: integer32;
begin
  const_products_$a := by_address(2 * board) + twice(board);
end;
