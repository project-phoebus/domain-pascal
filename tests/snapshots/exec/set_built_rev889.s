.text
.globl BOTH
BOTH:
link.w %fp,#-0x10
pea (%a5)
move.l %d3,-(%sp)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.w (0xa,%fp),%d2
move.w (8,%fp),%d0
clr.l %d1
clr.l (-0xc,%fp)
moveq #0x1f,%d3
sub.w %d0,%d3
bcs.s 1f
lsr.w #3,%d3
lea (-0xc,%fp),%a0
bset %d0,(0,%a0,%d3.w)
1:
move.l %d1,%d0
or.l (-0xc,%fp),%d0
clr.l (-0x10,%fp)
moveq #0x1f,%d1
sub.w %d2,%d1
bcs.s 2f
lsr.w #3,%d1
lea (-0x10,%fp),%a0
bset %d2,(0,%a0,%d1.w)
2:
or.l (-0x10,%fp),%d0
move.l %d0,%d1
move.l %d1,%d0
move.l (-0x1c,%fp),%d2
move.l (-0x18,%fp),%d3
movea.l (-0x14,%fp),%a5
unlk %fp
rts
.globl LESS
LESS:
link.w %fp,#-0xc
pea (%a5)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d1
moveq #-1,%d0
clr.l (-0xc,%fp)
moveq #0x1f,%d2
sub.w %d1,%d2
bcs.s 1f
lsr.w #3,%d2
lea (-0xc,%fp),%a0
bset %d1,(0,%a0,%d2.w)
1:
move.l (-0xc,%fp),%d1
not.l %d1
and.l %d1,%d0
move.l (-0x14,%fp),%d2
movea.l (-0x10,%fp),%a5
unlk %fp
rts
.globl WORDS
WORDS:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
clr.w (-8,%fp)
moveq #0xf,%d1
sub.w %d0,%d1
bcs.s 1f
lsr.w #3,%d1
lea (-8,%fp),%a0
bset %d0,(0,%a0,%d1.w)
1:
move.w (-8,%fp),%d0
ext.l %d0
andi.l #0xffff,%d0
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl MASKED
MASKED:
link.w %fp,#-0xc
pea (%a5)
lea (.Ldata).l,%a5
move.l (8,%fp),%d0
moveq #0x1f,%d1
and.w %d0,%d1
clr.l (-0xc,%fp)
moveq #0x1f,%d0
sub.w %d1,%d0
bcs.s 1f
lsr.w #3,%d0
lea (-0xc,%fp),%a0
bset %d1,(0,%a0,%d0.w)
1:
move.l (-0xc,%fp),%d0
movea.l (-0x10,%fp),%a5
unlk %fp
rts
.globl BOUNDED
BOUNDED:
link.w %fp,#-8
pea (%a5)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
clr.l %d1
bset %d0,%d1
move.l %d1,%d0
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl POSITIVE
POSITIVE:
link.w %fp,#-8
pea (%a5)
move.l %d3,-(%sp)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.l (8,%fp),%d1
clr.l %d0
moveq #0x1f,%d2
and.w %d1,%d2
clr.l %d3
bset %d2,%d3
or.l %d3,%d0
move.l (-0x14,%fp),%d2
move.l (-0x10,%fp),%d3
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.SET_BUILT_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
