{ Cross-jumping by the peephole pass (codegen-patterns 7.1, "Identical ends
  of the two parts"; bead domain-pascal-no7s3): the `bra' to a `while'
  loop's test goes to the copy before the test, which the loop's end shares
  (MMAP_$FREE_LIST 0xE0CB40 `bra.s 0xE0CB6A'), and an arm that ends in
  another's statement and `return' shares them across the code between
  (the images' arms that stay apart there differ in a register:
  XPD_$PUT_REGISTERS 0xE5C412, 0xE5C48E). }
module shared_tails;

define walk, check;

type
  link_t = array[0..9] of integer;

procedure visit(n: integer); options(val_param); extern;

procedure walk(in first: integer; in links: link_t); options(val_param);
var n, next: integer;
begin
  next := first;
  n := next;
  while n <> 0 do begin
    visit(n);
    next := links[n];
    n := next;
  end;
end;

procedure check(a, b: integer; out s: integer32); options(val_param);
begin
  if (a > 10) or (a < 0) then begin
    s := 16#160003;
    return;
  end;
  if b = 3 then begin
    s := 16#160004;
    return;
  end;
  if b > 10 then begin
    s := 16#160003;
    return;
  end;
  s := 0;
end;
