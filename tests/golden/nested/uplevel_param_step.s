.text
NOTE:
link.w %fp,#-4
movea.l (%fp),%a0
movea.l (8,%a0),%a1
move.w (%a1),%d0
movea.l (8,%a0),%a1
addq.w #1,%d0
move.w %d0,(%a1)
unlk %fp
rts
.globl OUTER
OUTER:
link.w %fp,#0
movea.l (8,%fp),%a0
clr.w (%a0)
bsr.s NOTE
unlk %fp
rts
.balignw 4,0x2048
