{ codegen-patterns 7.4, "An unsigned word index: unsigned"; bead
  domain-pascal-fjg2l.  Both bounds are formed in words and compared
  unsigned before the subtraction, then a plain `dbf`:

  - from_two: SMD_$SIGNAL SAU7 0x3C48235E `addq.w #1,D0; cmpi.w #2,D0;
    bcs; subq.w #2,D0';
  - low_first: DIR_$OLD_ADD_ENTRY 0xE552E2 `addq.w #1,D3; cmpi.w #32,D3;
    bhi; moveq #32,D4; sub.w D3,D4', the index in the register of the
    bound;
  - from_one: FILE_$FW_PAGES SAU7 0x3C472020 `subq.w #1,D0; beq; subq.w
    #1,D0';
  - from_zero: AST_$TOUCH 0xE0340A `move.w D2,D6; subq.w #1,D6', no
    guard. }
module unsigned_bounds;

type
  pinteger = 0..65535;

procedure use(in i: pinteger); val_param; extern;

procedure from_two(count: pinteger); val_param;
var
  i: pinteger;
begin
  for i := 2 to count + 1 do
    use(i);
end;

procedure low_first(m: pinteger); val_param;
var
  i: pinteger;
begin
  for i := m + 1 to 32 do
    use(i);
end;

procedure from_one(n: pinteger); val_param;
var
  i: pinteger;
begin
  for i := 1 to n - 1 do
    use(i);
end;

procedure from_zero(n: pinteger); val_param;
var
  i: pinteger;
begin
  for i := 0 to n - 1 do
    use(i);
end;
