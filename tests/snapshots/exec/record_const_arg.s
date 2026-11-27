.text
SHOW:
link.w %fp,#-4
move.l (8,%fp),%d0
cmpi.l #0xcc0001,%d0
bne.s 1f
subq.l #2,%sp
move.w #1,-(%sp)
bra.s 5f
1:
tst.l %d0
bne.s 3f
subq.l #2,%sp
move.w #3,-(%sp)
bra.s 5f
3:
subq.l #2,%sp
move.w #2,-(%sp)
5:
jsr (EXEC_$MARK).l
4:
2:
unlk %fp
rts
.globl RECORD_CONST_ARG
RECORD_CONST_ARG:
link.w %fp,#0
move.l #0xcc0001,-(%sp)
bsr.s SHOW
addq.w #4,%sp
clr.l -(%sp)
bsr.s SHOW
unlk %fp
rts
.balignw 4,0x2048
