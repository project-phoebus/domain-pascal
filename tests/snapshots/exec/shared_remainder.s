.text
.globl COUNT_OR
COUNT_OR:
link.w %fp,#-8
movem.l %d2-%d4,-(%sp)
move.l (8,%fp),%d1
move.l (0xc,%fp),%d0
clr.w %d2
move.l %d1,%d3
move.l %d0,%d1
sub.l %d3,%d1
blt.s 1f
.balignw 4,0x2048
2:
subq.l #2,%sp
move.w #4,-(%sp)
move.l %d3,-(%sp)
jsr (M$OIS$WLW).l
addq.w #8,%sp
move.w %d0,%d4
cmpi.w #1,%d4
beq.s 5f
cmpi.w #2,%d4
bne.s 4f
5:
addq.w #1,%d2
4:
addq.l #1,%d3
dbf %d1,2b
clr.w %d1
subq.l #1,%d1
bcc.s 2b
1:
move.w %d2,%d0
movem.l (-0x14,%fp),%d2-%d4
unlk %fp
rts
.globl COUNT_AND
COUNT_AND:
link.w %fp,#-8
movem.l %d2-%d4,-(%sp)
move.l (8,%fp),%d1
move.l (0xc,%fp),%d0
clr.w %d2
move.l %d1,%d3
move.l %d0,%d1
sub.l %d3,%d1
blt.s 1f
.balignw 4,0x2048
2:
subq.l #2,%sp
move.w #5,-(%sp)
move.l %d3,-(%sp)
jsr (M$OIS$WLW).l
addq.w #8,%sp
move.w %d0,%d4
cmpi.w #-3,%d4
ble.s 4f
cmpi.w #1,%d4
bge.s 4f
cmpi.w #-1,%d4
beq.s 4f
addq.w #1,%d2
4:
addq.l #1,%d3
dbf %d1,2b
clr.w %d1
subq.l #1,%d1
bcc.s 2b
1:
move.w %d2,%d0
movem.l (-0x14,%fp),%d2-%d4
unlk %fp
rts
.globl COUNT_NOT
COUNT_NOT:
link.w %fp,#-0xc
movem.l %d2-%d6,-(%sp)
move.l (8,%fp),%d2
move.l (0xc,%fp),%d0
move.w (0x10,%fp),%d1
clr.w %d3
move.l %d2,%d4
move.l %d0,%d2
sub.l %d4,%d2
blt.s 1f
.balignw 4,0x2048
2:
subq.l #2,%sp
move.w %d1,-(%sp)
move.l %d4,-(%sp)
jsr (M$OIS$WLW).l
addq.w #8,%sp
move.l %d0,%d5
subq.l #2,%sp
cmpi.w #1,%d5
seq %d5
move.w %d1,-(%sp)
move.l %d4,-(%sp)
jsr (M$OIS$WLW).l
addq.w #8,%sp
move.l %d0,%d6
cmpi.w #2,%d6
seq %d6
subq.l #2,%sp
or.b %d6,%d5
move.w %d1,-(%sp)
move.b %d5,%d6
move.l %d4,-(%sp)
jsr (M$OIS$WLW).l
addq.w #8,%sp
move.w %d0,%d5
cmpi.w #1,%d5
beq.s 4f
cmpi.w #2,%d5
beq.s 4f
addq.w #1,%d3
4:
tst.b %d6
bpl.s 5f
subq.l #2,%sp
move.w %d1,-(%sp)
move.l %d4,-(%sp)
jsr (M$OIS$WLW).l
addq.w #8,%sp
move.w %d0,%d5
cmpi.w #3,%d5
beq.s 6f
cmpi.w #4,%d5
bne.s 5f
6:
moveq #0x64,%d3
5:
addq.l #1,%d4
dbf %d2,2b
clr.w %d2
subq.l #1,%d2
bcc.s 2b
1:
move.w %d3,%d0
movem.l (-0x20,%fp),%d2-%d6
unlk %fp
rts
.globl SR_$RUN
SR_$RUN:
link.w %fp,#-8
move.l %d2,-(%sp)
move.l #0x186a4,-(%sp)
move.l #0x186a1,-(%sp)
bsr.w COUNT_OR
addq.w #8,%sp
move.w %d0,%d1
ext.l %d1
move.l %d1,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
move.l #0x186a5,-(%sp)
move.l #0x186a1,-(%sp)
bsr.w COUNT_OR
addq.w #8,%sp
move.w %d0,%d1
ext.l %d1
move.l %d1,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
move.l #-0x186a1,-(%sp)
move.l #-0x186a4,-(%sp)
bsr.w COUNT_AND
addq.w #8,%sp
move.w %d0,%d1
ext.l %d1
move.l %d1,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (5).w
pea (-5).w
bsr.w COUNT_AND
addq.w #8,%sp
move.w %d0,%d1
ext.l %d1
move.l %d1,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
subq.l #2,%sp
move.w #4,-(%sp)
move.l #0x11173,-(%sp)
move.l #0x11170,-(%sp)
bsr.w COUNT_NOT
lea (0xc,%sp),%sp
move.w %d0,%d1
ext.l %d1
move.l %d1,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
subq.l #2,%sp
move.w #3,-(%sp)
pea (5).w
clr.l -(%sp)
bsr.w COUNT_NOT
lea (0xc,%sp),%sp
move.w %d0,%d1
ext.l %d1
addq.l #2,%d1
move.l %d1,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
move.l #0x11173,%d2
bra.s 2f
.balignw 4,0x2048
1:
subq.l #1,%d2
2:
subq.l #2,%sp
move.w #7,-(%sp)
move.l %d2,-(%sp)
jsr (M$OIS$WLW).l
addq.w #8,%sp
move.w %d0,%d1
cmpi.w #1,%d1
beq.s 4f
cmpi.w #5,%d1
bne.s 1b
4:
move.l %d2,%d0
subi.l #0x1116f,%d0
move.l %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
move.l (-0xc,%fp),%d2
unlk %fp
rts
.balignw 4,0x2048
