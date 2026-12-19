.text
.globl WIDE
WIDE:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w %d0,(%a5)
clr.l %d0
move.w (%a5),%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl SUM
SUM:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w %d0,(%a5)
clr.l %d0
move.w (%a5),%d0
move.l %d0,%d1
add.l %d0,%d1
move.l %d1,%d0
addq.l #2,%d0
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl PROD
PROD:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w %d0,(%a5)
clr.l %d0
move.w (%a5),%d0
move.l %d0,-(%sp)
move.l %d0,-(%sp)
jsr (M$MIS$LLL).l
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl HALF
HALF:
link.w %fp,#-4
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w %d0,(%a5)
clr.l %d1
move.w %d0,%d1
move.l %d1,%d0
addq.l #1,%d0
move.w (%a5),%d2
lsr.l #1,%d0
lsr.w #1,%d2
ext.l %d0
ext.l %d2
add.l %d2,%d0
move.l %d1,%d2
addq.l #7,%d2
lsr.l #3,%d2
ext.l %d2
add.l %d2,%d0
movem.l (-0xc,%fp),%d2/%a5
unlk %fp
rts
.globl DIFF
DIFF:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w %d0,(%a5)
clr.w %d1
clr.l %d0
move.w %d1,%d0
clr.l %d1
move.w (%a5),%d1
sub.l %d1,%d0
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.WIDEN_NONNEG_T","aw",@nobits
.balign 4
.Ldata:
.space 4
