.text
.globl LOCAL
LOCAL:
link.w %fp,#-0x18
pea (%a5)
lea (.Ldata).l,%a5
lea (-0x10,%fp),%a0
clr.l (%a0)+
clr.l (%a0)+
clr.l (%a0)+
clr.l (%a0)
clr.l (-0x18,%fp)
clr.l (-0x14,%fp)
pea (-0x10,%fp)
jsr (USE).l
addq.w #4,%sp
pea (-0x18,%fp)
jsr (USE2).l
movea.l (-0x1c,%fp),%a5
unlk %fp
rts
.globl LOADED
LOADED:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
movea.l (4,%a0),%a0
clr.l (%a0)+
clr.l (%a0)+
clr.l (%a0)+
clr.l (%a0)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl COMPLEMENT
COMPLEMENT:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (0xc,%fp),%a0
movea.l (8,%fp),%a1
move.l (%a0),%d0
not.l %d0
move.l %d0,(%a1)
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.CLEARED_WALK_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
