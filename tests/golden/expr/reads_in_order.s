.text
.globl ONE_BASE
ONE_BASE:
link.w %fp,#-4
move.w (8,%fp),%d0
sub.w (0xa,%fp),%d0
move.w (0xc,%fp),%d1
sub.w (0xe,%fp),%d1
muls.w %d1,%d0
unlk %fp
rts
.globl TWO_BASES
TWO_BASES:
link.w %fp,#-4
movem.l %d2/%a2,-(%sp)
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
movea.l (0x10,%fp),%a2
move.w (%a1),%d0
move.w (2,%a1),%d1
sub.w (%a0),%d0
sub.w (2,%a0),%d1
move.w %d0,%d2
add.w %d1,%d2
move.w %d2,(%a2)
move.w %d0,%d2
sub.w %d1,%d2
move.w %d2,(2,%a2)
movem.l (-0xc,%fp),%d2/%a2
unlk %fp
rts
.balignw 4,0x2048
