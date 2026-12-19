{ codegen-patterns 12.4 R7 ("Element addresses"; bead domain-pascal-v4qg):
  Pascal Rev 8.89, the DOMAIN C compiler's, carries an element's address
  off A5 within a block and forms it again in the next, into the same
  register (Reported by domain-c: cc.a88k 0x23AA20 `lea (0,A5,D0.w),A1;
  tst.w (1728,A1); ble.w', then 0x23AA2C `lea (0,A5,D0.w),A1'). }
module elem889;

type
  idx_t = 0..63;
type
  r_t = record
    a: integer32;
    b: integer32;
    c: integer;
    d: integer;
    e: integer;
    f: integer;
  end;
var
  pad: array [0..99] of integer;
  regs: array [0..15] of r_t;

procedure merge(i: idx_t; var x: r_t); options(val_param);
begin
  if regs[i].c > x.c then
    if regs[i].d <> x.d then
      x.f := regs[i].f;
end;
