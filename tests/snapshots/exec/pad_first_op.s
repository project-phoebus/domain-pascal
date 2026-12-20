.text
.globl F
F:
link.w %fp,#-8
movem.l %d2-%d3,-(%sp)
movea.l (8,%fp),%a1
move.l #0x3d090,-(%sp)
move.l (%a1),-(%sp)
jsr (M$DIS$LLL).l
addq.w #8,%sp
move.l %d0,%d2
move.l %d2,%d1
move.l #0x3d090,-(%sp)
swap %d1
move.l %d2,-(%sp)
clr.w %d1
jsr (M$MIS$LLL).l
addq.w #8,%sp
move.l (%a1),%d3
subq.l #2,%sp
sub.l %d0,%d3
move.w #0x3d09,-(%sp)
lsl.l #8,%d3
lsl.l #4,%d3
move.l %d3,-(%sp)
jsr (M$DIS$LLW).l
addq.w #8,%sp
add.l %d0,%d1
move.l %d1,%d0
movem.l (-0x10,%fp),%d2-%d3
unlk %fp
rts
.globl PFO_$T
PFO_$T:
link.w %fp,#-4
pea (.Lc0,%pc)
bsr.s F
addq.w #4,%sp
move.l %d0,(-4,%fp)
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (.Lc1,%pc)
bsr.s F
addq.w #4,%sp
move.l %d0,(-4,%fp)
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (.Lc2,%pc)
bsr.w F
addq.w #4,%sp
move.l %d0,(-4,%fp)
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (.Lc3,%pc)
bsr.w F
addq.w #4,%sp
move.l %d0,(-4,%fp)
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x000f,0x4240
.Lc3:
.short 0x001e,0x847f
.Lc2:
.short 0x0000,0x01f4
.Lc1:
.short 0x0012,0xd687
.balignw 4,0x2048
