.text
.globl CONSTANT
CONSTANT:
link.w %fp,#-0x10
move.l %d2,-(%sp)
move.w #0xff,%d2
.balignw 4,0x2048
2:
pea (-8,%fp)
pea (-4,%fp)
jsr (USE).l
addq.w #8,%sp
dbf %d2,2b
move.l (-0x14,%fp),%d2
unlk %fp
rts
.balignw 4,0x2048
