.text
FIRST:
tst.l (%a5)
bne.s 1f
suba.l %a0,%a0
bra.s 2f
1:
movea.l (%a5),%a0
movea.l (%a0),%a0
2:
rts
SECOND:
movea.l (4,%sp),%a0
movea.l (%a0),%a1
movea.l (4,%a1),%a0
rts
.globl MARK
MARK:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.l (4,%a5),(-4,%fp)
movea.l (-4,%fp),%a0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl RUN
RUN:
link.w %fp,#0
pea (%a5)
pea (%a2)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a2
bsr.s FIRST
move.l %a0,(%a2)
pea (%a0)
bsr.s SECOND
move.l %a0,(%a2)
movea.l (-8,%fp),%a2
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.POINTER_REV889","aw",@nobits
.balign 4
.Ldata:
.space 8
