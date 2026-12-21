.text
OUTSIDE:
link.w %fp,#-8
move.w (8,%fp),%d0
clr.l %d1
bset %d0,%d1
andi.l #-0x90019,%d1
beq.s 1f
moveq #1,%d0
bra.s 2f
1:
clr.w %d0
2:
unlk %fp
rts
APART:
link.w %fp,#-8
move.l %d2,-(%sp)
move.w (8,%fp),%d0
move.w %d0,%d1
subq.w #1,%d1
clr.l %d2
bset %d1,%d2
andi.l #0x90018,%d2
bne.s 1f
moveq #1,%d0
bra.s 2f
1:
clr.w %d0
2:
move.l (-0xc,%fp),%d2
unlk %fp
rts
MEETS:
link.w %fp,#-8
move.w (8,%fp),%d0
clr.l %d1
bset %d0,%d1
andi.l #0x90018,%d1
beq.s 1f
moveq #1,%d0
bra.s 2f
1:
clr.w %d0
2:
unlk %fp
rts
.globl CCL_$RUN
CCL_$RUN:
link.w %fp,#-4
subq.l #2,%sp
move.w #0x10,-(%sp)
bsr.s OUTSIDE
addq.w #4,%sp
move.w %d0,(-2,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
subq.l #2,%sp
move.w #5,-(%sp)
bsr.w OUTSIDE
addq.w #4,%sp
move.w %d0,(-2,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
subq.l #2,%sp
move.w #0x14,-(%sp)
bsr.w APART
addq.w #4,%sp
move.w %d0,(-2,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
subq.l #2,%sp
move.w #0x13,-(%sp)
bsr.w APART
addq.w #4,%sp
move.w %d0,(-2,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
subq.l #2,%sp
move.w #0x13,-(%sp)
bsr.w MEETS
addq.w #4,%sp
move.w %d0,(-2,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
subq.l #2,%sp
move.w #0x1f,-(%sp)
bsr.w MEETS
addq.w #4,%sp
move.w %d0,(-2,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
unlk %fp
rts
.balignw 4,0x2048
