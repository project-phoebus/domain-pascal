.text
ADD:
link.w %fp,#-8
move.w (0xc,%fp),%d0
movea.l (8,%fp),%a0
clr.l (-8,%fp)
moveq #0x1f,%d1
sub.w %d0,%d1
bcs.s 1f
lsr.w #3,%d1
lea (-8,%fp),%a1
bset %d0,(0,%a1,%d1.w)
1:
move.l (-8,%fp),%d0
or.l %d0,(%a0)
unlk %fp
rts
SUB16:
link.w %fp,#-8
move.w (0xc,%fp),%d0
movea.l (8,%fp),%a0
clr.w (-6,%fp)
moveq #0xf,%d1
sub.w %d0,%d1
bcs.s 1f
lsr.w #3,%d1
lea (-6,%fp),%a1
bset %d0,(0,%a1,%d1.w)
1:
move.w (-6,%fp),%d0
not.w %d0
and.w %d0,(%a0)
unlk %fp
rts
WORD_MASK:
link.w %fp,#-4
move.l %d2,-(%sp)
move.w (0xc,%fp),%d0
moveq #0x1f,%d1
movea.l (8,%fp),%a0
and.w %d0,%d1
clr.l %d2
bset %d1,%d2
or.l %d2,(%a0)
move.l (-8,%fp),%d2
unlk %fp
rts
.globl RUN
RUN:
link.w %fp,#0
pea (%a5)
pea (%a3)
pea (%a2)
lea (.Ldata).l,%a5
movea.l (0xc,%fp),%a3
subq.l #2,%sp
movea.l (8,%fp),%a2
move.w (0x10,%fp),-(%sp)
pea (%a2)
bsr.w ADD
addq.l #6,%sp
move.w (0x10,%fp),-(%sp)
pea (%a3)
bsr.s SUB16
addq.l #6,%sp
move.w (0x10,%fp),-(%sp)
pea (8,%a2)
bsr.s WORD_MASK
movea.l (-0xc,%fp),%a2
movea.l (-8,%fp),%a3
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.SET_BUILT_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
