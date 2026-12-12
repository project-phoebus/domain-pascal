.text
.globl LMK
LMK:
link.w %fp,#-8
movea.l (8,%fp),%a0
clr.l %d0
move.w (%a0),%d1
bset %d1,%d0
ori.l #0x40000000,%d0
unlk %fp
rts
.globl WMK
WMK:
link.w %fp,#-4
movea.l (8,%fp),%a0
cmpi.w #0x10,(%a0)
bge.s 1f
clr.w %d0
move.w (%a0),%d1
bset %d1,%d0
bra.s 2f
1:
moveq #2,%d0
2:
unlk %fp
rts
.globl SET_RESULT_PTR_$RUN
SET_RESULT_PTR_$RUN:
link.w %fp,#-0x10
movem.l %d2-%d3/%a2,-(%sp)
movea.l (8,%fp),%a2
move.l #LMK,%d2
move.l #WMK,%d3
pea (%a2)
movea.l %d2,%a0
jsr (%a0)
addq.w #4,%sp
move.l %d0,%d2
pea (%a2)
movea.l %d3,%a0
jsr (%a0)
addq.w #4,%sp
move.w %d0,%d3
btst #3,%d2
beq.s 1f
subq.l #2,%sp
move.w #1,-(%sp)
bra.s 9f
1:
subq.l #2,%sp
clr.w -(%sp)
9:
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
2:
btst #20,%d2
beq.s 3f
subq.l #2,%sp
move.w #1,-(%sp)
bra.s 10f
3:
subq.l #2,%sp
clr.w -(%sp)
10:
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
4:
btst #30,%d2
beq.s 5f
subq.l #2,%sp
move.w #1,-(%sp)
bra.s 11f
5:
subq.l #2,%sp
clr.w -(%sp)
11:
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
6:
btst #3,%d3
beq.s 7f
subq.l #2,%sp
move.w #1,-(%sp)
bra.s 12f
7:
subq.l #2,%sp
clr.w -(%sp)
12:
jsr (EXEC_$LOGV_W).l
8:
movem.l (-0x1c,%fp),%d2-%d3/%a2
unlk %fp
rts
.balignw 4,0x2048
