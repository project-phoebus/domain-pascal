.text
.globl TWICE
TWICE:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (%a5),%a0
move.l (4,%a0),-(%sp)
move.l (%a0),-(%sp)
jsr (V).l
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl STORED
STORED:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.l (0x14,%fp),%d0
move.l (0x10,%fp),%d1
movea.l (0xc,%fp),%a0
movea.l (8,%fp),%a1
move.l %a1,(%a0)
move.l %d1,(%a1)
movea.l (%a0),%a0
move.l %d0,(4,%a0)
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.HELD_POINTER_REV889","aw",@nobits
.balign 4
.Ldata:
.space 4
