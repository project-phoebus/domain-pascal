.text
.globl RIGHT
RIGHT:
link.w %fp,#0
move.l %d2,-(%sp)
move.l (8,%fp),%d2
move.l %d2,%d0
clr.w %d0
swap %d0
move.l %d0,-(%sp)
jsr (SINK).l
addq.w #4,%sp
move.l %d2,%d0
clr.w %d0
swap %d0
lsr.l #6,%d0
move.l %d0,-(%sp)
jsr (SINK).l
move.l (-4,%fp),%d2
unlk %fp
rts
.globl LEFT
LEFT:
link.w %fp,#0
move.l %d2,-(%sp)
move.l (8,%fp),%d2
move.l %d2,%d0
swap %d0
clr.w %d0
move.l %d0,-(%sp)
jsr (SINK).l
addq.w #4,%sp
move.l %d2,%d0
swap %d0
clr.w %d0
lsl.l #8,%d0
move.l %d0,-(%sp)
jsr (SINK).l
move.l (-4,%fp),%d2
unlk %fp
rts
.globl SIGNED
SIGNED:
link.w %fp,#0
move.l (8,%fp),%d0
bpl.s 1f
addi.l #0x3ffff,%d0
1:
swap %d0
ext.l %d0
asr.l #2,%d0
move.l %d0,-(%sp)
jsr (SINK).l
unlk %fp
rts
.balignw 4,0x2048
