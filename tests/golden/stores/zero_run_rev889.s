.text
.globl Z12
Z12:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
movea.l %a0,%a1
clr.l (%a1)+
clr.l (%a1)+
clr.l (%a1)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl Z14
Z14:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
lea (4,%a0),%a1
clr.l (%a1)+
clr.l (%a1)+
clr.l (%a1)+
clr.w (%a1)
clr.b (0x12,%a0)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl Z8
Z8:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
clr.l (%a0)
clr.l (4,%a0)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl Z12W
Z12W:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
movea.l (4,%a0),%a0
clr.l (4,%a0)
clr.l (8,%a0)
clr.l (0xc,%a0)
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl C12W
C12W:
link.w %fp,#-4
pea (%a5)
pea (%a2)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
lea (.Lc0,%pc),%a1
movea.l (4,%a0),%a0
lea (4,%a0),%a2
move.l (%a1)+,(%a2)+
move.l (%a1)+,(%a2)+
move.l (%a1),(%a2)
movea.l (-0xc,%fp),%a2
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x0000,0x0000,0x0001,0x0000,0x0000
.balignw 4,0x2048
.section ".bss.moddata.ZERO_RUN_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
