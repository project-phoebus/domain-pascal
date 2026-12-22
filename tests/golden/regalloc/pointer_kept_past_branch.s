.text
.globl TWICE
TWICE:
link.w %fp,#0
pea (%a2)
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
clr.b (%a1)
movea.l (%a0),%a2
tst.l (4,%a2)
beq.s 1f
cmpi.w #2,(2,%a2)
bne.s 1f
st (%a1)
1:
movea.l (-4,%fp),%a2
unlk %fp
rts
.balignw 4,0x2048
