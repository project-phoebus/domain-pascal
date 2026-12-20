.text
.globl ISR_$INTEGER
ISR_$INTEGER:
link.w %fp,#0
pea (%a5)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.b (0xe,%fp),%d0
move.w (0xc,%fp),%d1
movea.l (8,%fp),%a0
move.w %d1,%d2
ext.l %d2
move.b %d0,(-2,%a0,%d2.l)
move.b %d0,(0,%a0,%d2.l)
move.b %d0,(-1,%a0,%d1.w)
move.l (-8,%fp),%d2
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl ISR_$SMALL
ISR_$SMALL:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.b (0xe,%fp),%d0
move.w (0xc,%fp),%d1
movea.l (8,%fp),%a0
move.b %d0,(0,%a0,%d1.w)
move.b %d0,(-1,%a0,%d1.w)
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.INDEX_SUM_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
