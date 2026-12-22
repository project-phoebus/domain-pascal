.text
.globl LHC_$LT
LHC_$LT:
link.w %fp,#0
movem.l %d2-%d3,-(%sp)
move.l (8,%fp),%d2
move.l (0xc,%fp),%d3
cmpi.l #-0x10,%d2
bcc.s 1f
subq.l #2,%sp
move.w #1,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
1:
cmpi.l #-0x10,%d2
bcs.s 2f
subq.l #2,%sp
move.w #2,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
2:
cmpi.l #-0x10,%d2
bhi.s 3f
subq.l #2,%sp
move.w #3,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
3:
cmpi.l #-0x10,%d2
bls.s 4f
subq.l #2,%sp
move.w #4,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
4:
cmpi.l #-0x10,%d2
bcc.s 5f
subq.l #2,%sp
move.w #5,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
5:
cmpi.l #-0x10,%d3
sgt %d0
tst.l %d3
slt %d1
and.b %d1,%d0
bpl.s 6f
subq.l #2,%sp
move.w #6,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
6:
cmpi.l #-0x10,%d3
bge.s 7f
subq.l #2,%sp
move.w #7,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
7:
cmpi.l #-1,%d2
ble.s 8f
subq.l #2,%sp
move.w #8,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
8:
subq.l #2,%sp
move.w #9,-(%sp)
jsr (EXEC_$MARK).l
movem.l (-8,%fp),%d2-%d3
unlk %fp
rts
.balignw 4,0x2048
