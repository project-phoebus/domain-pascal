{ Golden: codegen-patterns 7.4, "A scaled index register", the width of
  the stepped index: that of the index where the element is reached.

  - longs: an `integer' index, a longword (AREA_$GET_ASTE 0xE09C1A `clr.l
    D2'; ACL_$ADD_PROJ 0xE47EFE `moveq #8,D2; ...; lea (0,A1,D2.l),A0;
    ...; addq.l #8,D2').
  - words: a small range, a word (DOMAIN C 6.9, cc.m68k 0xD70E8 `moveq
    #4,D2; ...; lea (0,A3,D2.w),A3; ...; addq.w #4,D2'; the kernel's
    DISK_$GROW_QBLK_POOL 0xE3BDC8 `moveq #64,D0; ...; lea (0,A1,D0.w),A3;
    ...; addi.w #64,D0', an index with a constant part). }
module scaled_index_widths;
type
  small = 1..255;
  blk_ptr = ^integer32;
  ptrs_t = array[1..255] of blk_ptr;
  ptrs_ptr = ^ptrs_t;

procedure each(p: blk_ptr); options(val_param); extern;

procedure longs(var list: ptrs_ptr; n: integer); options(val_param);
var
  k: integer;
begin
  for k := 1 to n do
    each(list^[k]);
end;

procedure words(var list: ptrs_ptr; n: integer); options(val_param);
var
  k: small;
begin
  for k := 1 to n do
    each(list^[k]);
end;
