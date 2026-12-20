.text
.globl SP_$SET
SP_$SET:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w %d0,%d1
muls.w #0xe4,%d1
lea (0,%a5,%d1.l),%a0
move.w #0x3e8,(-0xe2,%a0)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl SP_$BOTH
SP_$BOTH:
link.w %fp,#0
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w %d0,%d1
add.w %d1,%d1
lea (0,%a5,%d1.w),%a0
move.w (8,%fp),%d1
move.w (0x3e58,%a0),%d0
move.w %d1,%d2
mulu.w #0xe4,%d0
mulu.w #0xe4,%d2
move.l (-4,%a5,%d0.w),%d0
movea.l (0xa,%fp),%a0
add.l (-4,%a5,%d2.w),%d0
move.l %d0,(%a0)
movem.l (-8,%fp),%d2/%a5
unlk %fp
rts
INNER:
link.w %fp,#-4
movea.l (%fp),%a0
move.w (-2,%a0),%d0
mulu.w #0xe4,%d0
lea (0,%a5,%d0.w),%a1
move.w #0x3e8,(-0xe2,%a1)
unlk %fp
rts
.globl SP_$PLAIN
SP_$PLAIN:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w %d0,%d1
addq.w #1,%d1
move.w %d1,(-2,%fp)
bsr.s INNER
bsr.s INNER
move.w (-2,%fp),%d0
muls.w #0xe4,%d0
lea (0,%a5,%d0.l),%a0
move.w #2,(-0xe2,%a0)
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.SIGNED_PRODUCTS","aw",@nobits
.balign 4
.Ldata:
.space 16092
