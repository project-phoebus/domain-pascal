.text
.globl BOTH
BOTH:
link.w %fp,#0
pea (%a5)
pea (%a3)
pea (%a2)
lea (.Ldata).l,%a5
movea.l (0xc,%fp),%a3
movea.l (8,%fp),%a2
move.l (0x10,%fp),-(%sp)
pea (%a3)
pea (%a2)
jsr (MOVE).l
movea.l (-0xc,%fp),%a2
movea.l (-8,%fp),%a3
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl VAL
VAL:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.l (8,%fp),-(%sp)
jsr (TAKE).l
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.ONE_STATEMENT_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
