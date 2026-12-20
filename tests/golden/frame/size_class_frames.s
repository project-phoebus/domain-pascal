.text
.globl P
P:
link.w %fp,#-0x10
pea (%a2)
movea.l (8,%fp),%a0
move.w (%a0),(-0xa,%fp)
movea.l (0xc,%fp),%a1
move.b (%a1),(-0xe,%fp)
movea.l (0x10,%fp),%a2
move.w (%a2),(-8,%fp)
pea (-4,%fp)
pea (-6,%fp)
pea (-0xc,%fp)
jsr (USE).l
lea (0xc,%sp),%sp
pea (-4,%fp)
pea (-0xa,%fp)
pea (-0xe,%fp)
jsr (USE).l
lea (0xc,%sp),%sp
pea (-4,%fp)
pea (-8,%fp)
pea (-0xc,%fp)
jsr (USE).l
movea.l (-0x14,%fp),%a2
unlk %fp
rts
.balignw 4,0x2048
