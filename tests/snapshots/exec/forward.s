.text
.globl TWICE_PLUS_ONE
TWICE_PLUS_ONE:
link.w %fp,#-4
movea.l (8,%fp),%a0
move.w (%a0),%d0
move.w %d0,%d1
add.w %d0,%d1
move.w %d1,%d0
addq.w #1,%d0
move.w %d0,(%a0)
unlk %fp
rts
.globl FORWARD_$MAIN
FORWARD_$MAIN:
link.w %fp,#-8
movem.l %d2-%d3,-(%sp)
move.w (8,%fp),%d0
move.w %d0,%d1
move.w %d1,%d0
move.w %d0,%d2
add.w %d2,%d2
add.w %d2,%d0
move.w %d0,(-2,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
move.w (-2,%fp),%d2
subq.l #2,%sp
addq.w #1,%d2
move.w %d2,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
move.w %d2,%d3
ext.l %d3
move.l %d3,%d0
swap %d0
clr.w %d0
move.l %d0,%d3
move.l %d3,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.w %d2,(-2,%fp)
pea (-2,%fp)
bsr.s TWICE_PLUS_ONE
addq.w #4,%sp
subq.l #2,%sp
move.w (-2,%fp),-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
movem.l (-0x10,%fp),%d2-%d3
unlk %fp
rts
.globl FORWARD_$BOOL
FORWARD_$BOOL:
link.w %fp,#-4
move.l %d2,-(%sp)
move.w (8,%fp),%d0
cmpi.w #0xa,%d0
ble.s 1f
st %d2
bra.s 2f
1:
clr.b %d2
2:
move.b %d2,(-2,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_BOOL).l
addq.w #4,%sp
tst.b %d2
bpl.s 3f
clr.b (-2,%fp)
bra.s 4f
3:
st (-2,%fp)
4:
pea (-2,%fp)
jsr (EXEC_$LOG_BOOL).l
move.l (-8,%fp),%d2
unlk %fp
rts
.balignw 4,0x2048
