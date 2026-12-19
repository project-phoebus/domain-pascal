.text
.globl LONGS
LONGS:
link.w %fp,#-4
movem.l %d2-%d3/%a2,-(%sp)
movea.l (8,%fp),%a2
move.w (0xc,%fp),%d0
move.w %d0,%d1
subq.w #1,%d1
bmi.s 1f
move.w %d1,%d2
moveq #4,%d3
.balignw 4,0x2048
2:
movea.l (%a2),%a0
move.l (-4,%a0,%d3.l),-(%sp)
jsr (EACH).l
addq.w #4,%sp
addq.l #4,%d3
dbf %d2,2b
1:
movem.l (-0x10,%fp),%d2-%d3/%a2
unlk %fp
rts
.globl WORDS
WORDS:
link.w %fp,#-4
movem.l %d2-%d3/%a2,-(%sp)
movea.l (8,%fp),%a2
move.w (0xc,%fp),%d0
move.w %d0,%d1
subq.w #1,%d1
bmi.s 1f
move.w %d1,%d2
moveq #4,%d3
.balignw 4,0x2048
2:
movea.l (%a2),%a0
move.l (-4,%a0,%d3.w),-(%sp)
jsr (EACH).l
addq.w #4,%sp
addq.w #4,%d3
dbf %d2,2b
1:
movem.l (-0x10,%fp),%d2-%d3/%a2
unlk %fp
rts
.balignw 4,0x2048
