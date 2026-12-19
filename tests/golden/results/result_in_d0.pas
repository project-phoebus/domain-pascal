{ Arithmetic on a function's result is done in D0 (codegen-patterns 3,
  "Function calls in expressions"; bead domain-pascal-vzr0):
  - next: XPD_$RESTART 0xE5B6AC `jsr; addq.w #4,SP; addq.l #1,D0; move.l
    D0,(-12,A6)`;
  - signed_long: /com/db 0x290F4 `ext.l D0; move.l D0,..`;
  - unsigned_long: /lib/clib unix_fio_$get_umask 0xDBB2 `clr.l D1; move.w
    D0,D1`, a new register;
  - entry: 0xE01BA4 `move.w D0,D1; lsl.w #2,D1`, an index: a copy;
  - plus: /lib/swtlib swtu_$mkuniq `add.w D0,Dn`, the result on the right. }
module result_in_d0;
type
  uword = 0..65535;
  table = array[0..99] of integer32;
define next, signed_long, unsigned_long, entry, plus;
var
  l: integer32;
  w: integer;
  t: table;
function g(a: integer): integer32; extern; options(val_param);
function f(a: integer): integer; extern; options(val_param);
function u(a: integer): uword; extern; options(val_param);
procedure next;
begin
  l := g(1) + 1;
end;
procedure signed_long;
begin
  l := f(1);
end;
procedure unsigned_long;
begin
  l := u(1);
end;
procedure entry;
begin
  t[f(1)] := 0;
end;
procedure plus;
begin
  w := w + f(1);
end;
