.text
.globl LOOK
LOOK:
link.w %fp,#-0x90
movem.l %d2-%d4,-(%sp)
movea.l (0xc,%fp),%a0
lea (-0x88,%fp),%a1
move.w (%a0),%d2
movea.l (8,%fp),%a0
move.w (%a0),%d0
addq.w #2,%d0
lsr.w #2,%d0
.balignw 4,0x2048
1:
move.l (%a0)+,(%a1)+
dbf %d0,1b
moveq #0x15,%d3
move.w (-0x88,%fp),%d4
move.w %d4,%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
lea (0,%fp,%d2.w),%a0
clr.w %d0
move.b (-0x87,%a0),%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
move.w #1,(-0x88,%fp)
move.b #0x78,(-0x86,%fp)
move.w %d3,%d0
movem.l (-0x9c,%fp),%d2-%d4
unlk %fp
rts
.globl VVP_$RUN
VVP_$RUN:
link.w %fp,#-0x90
movem.l %d2-%d3,-(%sp)
move.w (8,%fp),%d2
pea (.Lc0,%pc)
pea (.Lc1,%pc)
bsr.s LOOK
addq.w #8,%sp
move.w %d0,%d3
cmpi.w #0x15,%d3
beq.s 1f
pea (0x61).w
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
1:
move.w #0x80,(-0x88,%fp)
moveq #0x7f,%d0
moveq #1,%d1
.balignw 4,0x2048
3:
lea (0,%fp,%d1.w),%a0
move.b #0x7a,(-0x87,%a0)
addq.w #1,%d1
dbf %d0,3b
pea (3).w
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
pea (.Lc2,%pc)
pea (-0x88,%fp)
bsr.w LOOK
addq.w #8,%sp
move.w %d0,%d3
move.w %d3,%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
cmpi.w #0x80,(-0x88,%fp)
sne %d0
cmpi.b #0x7a,(-0x86,%fp)
sne %d1
or.b %d1,%d0
bpl.s 5f
pea (0x62).w
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
5:
move.w %d2,%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0x98,%fp),%d2-%d3
unlk %fp
rts
.Lc0:
.short 0x0002
.Lc2:
.short 0x0080
.Lc1:
.short 0x0006,0x2d66,0x6f72,0x6365,0x0000
.balignw 4,0x2048
