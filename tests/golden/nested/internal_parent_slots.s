.text
IN_PUB:
link.w %fp,#-4
pea (%a2)
move.l (8,%fp),%d0
movea.l (%fp),%a2
add.l %d0,(-4,%a2)
move.l (-4,%a2),-(%sp)
jsr (EXT).l
movea.l (-8,%fp),%a2
unlk %fp
rts
.globl PUB
PUB:
link.w %fp,#-4
move.l (8,%fp),%d0
move.l %d0,(-4,%fp)
pea (1).w
bsr.s IN_PUB
addq.w #4,%sp
pea (2).w
bsr.s IN_PUB
unlk %fp
rts
IN_PRIV:
link.w %fp,#-8
pea (%a2)
move.l (8,%fp),%d0
movea.l (%fp),%a2
add.l %d0,(-8,%a2)
move.l (-8,%a2),-(%sp)
jsr (EXT).l
movea.l (-0xc,%fp),%a2
unlk %fp
rts
PRIV:
link.w %fp,#-8
move.l (8,%fp),%d0
move.l %d0,(-8,%fp)
pea (1).w
bsr.s IN_PRIV
addq.w #4,%sp
pea (2).w
bsr.s IN_PRIV
unlk %fp
rts
.globl TOP
TOP:
link.w %fp,#0
pea (1).w
bsr.s PRIV
addq.w #4,%sp
pea (2).w
bsr.s PRIV
unlk %fp
rts
.balignw 4,0x2048
