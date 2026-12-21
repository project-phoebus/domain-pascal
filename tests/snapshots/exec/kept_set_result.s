.text
.globl G
G:
link.w %fp,#-4
move.w (8,%fp),%d0
bne.s 1f
moveq #2,%d0
bra.s 4f
1:
cmpi.w #1,%d0
bne.s 3f
moveq #0x12,%d0
bra.s 4f
3:
moveq #4,%d0
4:
unlk %fp
rts
.globl KSR_$RUN
KSR_$RUN:
link.w %fp,#-0xc
move.l %d2,-(%sp)
subq.l #2,%sp
clr.w -(%sp)
bsr.s G
addq.w #4,%sp
move.l %d0,(-0xc,%fp)
subq.l #2,%sp
move.w #1,-(%sp)
bsr.s G
addq.w #4,%sp
or.l (-0xc,%fp),%d0
move.l %d0,(-4,%fp)
move.l %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
subq.l #2,%sp
clr.w -(%sp)
bsr.s G
addq.w #4,%sp
move.l %d0,(-0xc,%fp)
subq.l #2,%sp
move.w #1,-(%sp)
bsr.s G
addq.w #4,%sp
and.l (-0xc,%fp),%d0
move.l %d0,(-4,%fp)
move.l %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
subq.l #2,%sp
clr.w -(%sp)
bsr.w G
addq.w #4,%sp
move.l %d0,%d2
subq.l #2,%sp
not.l %d2
move.w #1,-(%sp)
bsr.w G
addq.w #4,%sp
and.l %d0,%d2
move.l %d2,(-4,%fp)
move.l %d2,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
subq.l #2,%sp
clr.w -(%sp)
bsr.w G
addq.w #4,%sp
move.l %d0,(-0xc,%fp)
subq.l #2,%sp
move.w #1,-(%sp)
bsr.w G
addq.w #4,%sp
or.l (-0xc,%fp),%d0
move.l %d0,(-0xc,%fp)
subq.l #2,%sp
move.w #2,-(%sp)
bsr.w G
addq.w #4,%sp
or.l (-0xc,%fp),%d0
move.l %d0,(-4,%fp)
move.l %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
subq.l #2,%sp
clr.w -(%sp)
bsr.w G
addq.w #4,%sp
move.l %d0,(-0xc,%fp)
subq.l #2,%sp
move.w #2,-(%sp)
bsr.w G
addq.w #4,%sp
and.l (-0xc,%fp),%d0
bne.s 1f
pea (.Lc0,%pc)
bra.s 3f
1:
pea (.Lc1,%pc)
3:
jsr (EXEC_$LOG_L).l
move.l (-0x10,%fp),%d2
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x0001
.Lc1:
.short 0x0000,0x0000
.balignw 4,0x2048
