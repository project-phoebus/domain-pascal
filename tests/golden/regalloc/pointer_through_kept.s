.text
.globl PTK_$ONE
PTK_$ONE:
link.w %fp,#0
pea (%a2)
movea.l (8,%fp),%a2
movea.l (%a2),%a0
tst.l (%a0)
beq.s 1f
movea.l (%a0),%a1
move.l (%a1),-(%sp)
jsr (USE_$IT).l
1:
movea.l (-4,%fp),%a2
unlk %fp
rts
.balignw 4,0x2048
