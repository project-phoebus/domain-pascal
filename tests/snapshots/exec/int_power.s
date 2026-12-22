.text
.globl IPW_$TRY
IPW_$TRY:
link.w %fp,#0
movem.l %d2-%d4,-(%sp)
move.w (8,%fp),%d2
move.w (0xa,%fp),%d3
move.l (0xc,%fp),%d4
move.w %d3,%d0
ext.l %d0
move.l %d0,-(%sp)
move.w %d2,%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (M$EIS$LLL).l
addq.w #8,%sp
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
pea (2).w
move.l %d4,-(%sp)
jsr (M$EIS$LLL).l
addq.w #8,%sp
move.l %d0,%d1
pea (1).w
move.w %d2,%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (M$EIS$LLL).l
addq.w #8,%sp
move.l %d0,-(%sp)
move.l %d1,-(%sp)
jsr (M$MIS$LLL).l
addq.w #8,%sp
move.l %d0,%d1
add.l %d4,%d1
move.l %d1,-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0xc,%fp),%d2-%d4
unlk %fp
rts
.globl IPW_$LOG
IPW_$LOG:
link.w %fp,#-4
movem.l %d2-%d3,-(%sp)
move.l (8,%fp),%d2
cmpi.l #0x3e8,%d2
bne.s 1f
move.l #0x10000,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
1:
clr.w %d3
bra.s 3f
.balignw 4,0x2048
2:
addq.w #1,%d3
3:
move.w %d3,%d0
ext.l %d0
move.l %d0,-(%sp)
pea (2).w
jsr (M$EIS$LLL).l
addq.w #8,%sp
cmp.l %d2,%d0
blt.s 2b
move.w %d3,%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0xc,%fp),%d2-%d3
unlk %fp
rts
.balignw 4,0x2048
