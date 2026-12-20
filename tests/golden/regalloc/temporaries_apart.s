.text
.globl IN_RANGE
IN_RANGE:
link.w %fp,#-4
movem.l %d2-%d4/%a5,-(%sp)
lea (.Ldata).l,%a5
move.l (0x10,%fp),%d2
move.l (0xc,%fp),%d0
move.l (8,%fp),%d1
cmp.l %d1,%d0
sle %d3
cmp.l %d2,%d1
sle %d4
and.b %d4,%d3
move.b %d3,%d0
movem.l (-0x14,%fp),%d2-%d4/%a5
unlk %fp
rts
.globl THROUGH
THROUGH:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w #1,(4,%a0)
movea.l (%a0),%a1
move.w #2,(4,%a1)
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.TEMPORARIES_APART","aw",@nobits
.balign 4
.space 4
.Ldata:
