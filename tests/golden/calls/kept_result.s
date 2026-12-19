.text
.globl BLOCKED
BLOCKED:
link.w %fp,#-4
subq.l #2,%sp
move.w #0x12,-(%sp)
jsr (TST).l
addq.w #4,%sp
move.b %d0,(-4,%fp)
subq.l #2,%sp
move.w #0x14,-(%sp)
jsr (TST).l
or.b (-4,%fp),%d0
unlk %fp
rts
.globl VALID
VALID:
link.w %fp,#-4
move.l (8,%fp),-(%sp)
jsr (OK).l
addq.w #4,%sp
move.b %d0,(-4,%fp)
move.l (0xc,%fp),-(%sp)
jsr (OK).l
and.b (-4,%fp),%d0
unlk %fp
rts
.globl AREA
AREA:
link.w %fp,#-8
movem.l %d2-%d4,-(%sp)
move.l (8,%fp),%d1
move.l (0xc,%fp),%d3
move.l (0x10,%fp),%d4
move.l (0x14,%fp),%d2
move.l %d4,-(%sp)
move.l %d3,-(%sp)
jsr (M$MIS$LLL).l
addq.w #8,%sp
move.l %d0,(-8,%fp)
move.l %d2,-(%sp)
move.l %d1,-(%sp)
jsr (M$MIS$LLL).l
sub.l (-8,%fp),%d0
movem.l (-0x14,%fp),%d2-%d4
unlk %fp
rts
.globl DIST
DIST:
link.w %fp,#-8
movem.l %d2-%d3,-(%sp)
move.l (8,%fp),%d3
move.l (0xc,%fp),%d2
move.l (0x10,%fp),%d1
move.l %d3,-(%sp)
move.l (%sp),-(%sp)
jsr (M$MIS$LLL).l
addq.w #8,%sp
move.l %d0,(-8,%fp)
move.l %d2,-(%sp)
move.l (%sp),-(%sp)
jsr (M$MIS$LLL).l
addq.w #8,%sp
add.l (-8,%fp),%d0
move.l %d0,(-8,%fp)
move.l %d1,-(%sp)
move.l (%sp),-(%sp)
jsr (M$MIS$LLL).l
add.l (-8,%fp),%d0
movem.l (-0x10,%fp),%d2-%d3
unlk %fp
rts
.balignw 4,0x2048
