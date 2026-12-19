.text
.globl FWB_$RUN
FWB_$RUN:
link.w %fp,#-0x10
movem.l %d2-%d4,-(%sp)
move.l (8,%fp),%d0
move.l (0xc,%fp),%d2
clr.l %d3
tst.w %d0
bmi.s 1f
move.w %d0,%d0
clr.w %d1
.balignw 4,0x2048
2:
move.w %d1,%d4
ext.l %d4
add.l %d3,%d4
addq.w #1,%d1
addq.l #1,%d4
move.l %d4,%d3
dbf %d0,2b
1:
move.l %d3,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
clr.l %d3
move.l %d2,%d0
subq.l #1,%d0
bmi.s 4f
.balignw 4,0x2048
5:
addq.l #1,%d3
dbf %d0,5b
clr.w %d0
subq.l #1,%d0
bcc.s 5b
4:
move.l %d3,-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0x1c,%fp),%d2-%d4
unlk %fp
rts
.balignw 4,0x2048
