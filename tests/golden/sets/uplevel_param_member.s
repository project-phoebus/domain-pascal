.text
NOTE:
link.w %fp,#-4
movea.l (%fp),%a0
movea.l (8,%a0),%a1
move.w (%a1),%d0
btst #6,%d0
beq.s 1f
pea (.Lc0,%pc)
jsr (PUT).l
1:
unlk %fp
rts
.Lc0:
.short 0x0001
.globl OUTER
OUTER:
link.w %fp,#0
movea.l (8,%fp),%a0
btst #6,(1,%a0)
beq.s 1f
pea (.Lc1,%pc)
jsr (PUT).l
addq.w #4,%sp
1:
bsr.s NOTE
unlk %fp
rts
.Lc1:
.short 0x0002
.balignw 4,0x2048
