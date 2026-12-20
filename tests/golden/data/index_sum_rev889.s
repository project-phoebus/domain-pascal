.text
.globl ISR_$INTEGER
ISR_$INTEGER:
link.w %fp,#0
move.l %d2,-(%sp)
movea.l (8,%fp),%a0
move.w (0xc,%fp),%d0
move.b (0xe,%fp),%d1
move.w %d0,%d2
ext.l %d2
move.b %d1,(-2,%a0,%d2.l)
move.b %d1,(0,%a0,%d2.l)
move.b %d1,(-1,%a0,%d0.w)
move.l (-4,%fp),%d2
unlk %fp
rts
.globl ISR_$SMALL
ISR_$SMALL:
link.w %fp,#0
movea.l (8,%fp),%a0
move.w (0xc,%fp),%d0
move.b (0xe,%fp),%d1
move.b %d1,(0,%a0,%d0.w)
move.b %d1,(-1,%a0,%d0.w)
unlk %fp
rts
.balignw 4,0x2048
