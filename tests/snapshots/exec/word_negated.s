.text
.globl WNG_$NEG
WNG_$NEG:
link.w %fp,#-4
movem.l %d2-%d3,-(%sp)
move.w (8,%fp),%d2
move.l (0xa,%fp),%d3
move.w %d2,%d0
neg.w %d0
ext.l %d0
move.l %d0,(-4,%fp)
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.w %d2,%d0
ext.l %d0
neg.l %d0
add.l %d3,%d0
move.l %d0,(-4,%fp)
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.w %d2,%d0
ext.l %d0
add.l %d0,%d0
neg.l %d0
move.l %d0,(-4,%fp)
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0xc,%fp),%d2-%d3
unlk %fp
rts
.balignw 4,0x2048
