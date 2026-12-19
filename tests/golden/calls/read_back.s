.text
.globl SIZE_OF
SIZE_OF:
link.w %fp,#-4
pea (%a2)
movea.l (0xc,%fp),%a2
clr.w (%a2)
pea (-4,%fp)
move.l (8,%fp),-(%sp)
jsr (FIND).l
addq.w #8,%sp
movea.l (-4,%fp),%a0
tst.b %d0
bpl.s 1f
move.w (2,%a0),(%a2)
1:
movea.l (-8,%fp),%a2
unlk %fp
rts
.globl KIND_OF
KIND_OF:
link.w %fp,#-4
pea (%a2)
movea.l (0xc,%fp),%a2
pea (-4,%fp)
move.l (8,%fp),-(%sp)
jsr (FIND).l
addq.w #8,%sp
movea.l (-4,%fp),%a0
tst.b %d0
bmi.s 1f
clr.w (%a2)
bra.s 2f
1:
move.w (%a0),(%a2)
2:
movea.l (-8,%fp),%a2
unlk %fp
rts
.balignw 4,0x2048
