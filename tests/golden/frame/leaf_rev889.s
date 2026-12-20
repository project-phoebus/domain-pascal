.text
IS_LEAF:
movea.l (4,%sp),%a0
cmpi.w #7,(4,%a0)
seq %d0
rts
SET_KIND:
move.w (8,%sp),%d0
movea.l (4,%sp),%a0
move.w %d0,(4,%a0)
clr.l (%a0)
rts
.globl DEEPER
DEEPER:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w (%a0),%d0
add.w %d0,(%a5)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl KIND_OF
KIND_OF:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w (4,%a0),%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
UP:
link.w %fp,#-4
movea.l (%fp),%a0
addq.w #1,(-2,%a0)
unlk %fp
rts
PUT:
move.w (4,%sp),%d0
movea.l %a1,%a0
add.w %d0,(-2,%a0)
rts
PUT2:
link.w %fp,#-4
pea (%a2)
subq.l #2,%sp
movea.l (%fp),%a2
move.w (8,%fp),-(%sp)
movea.l %a2,%a1
bsr.s PUT
addq.l #2,%sp
move.w (8,%fp),-(%sp)
movea.l %a2,%a1
bsr.s PUT
movea.l (-8,%fp),%a2
unlk %fp
rts
.globl OUTER
OUTER:
link.w %fp,#-4
pea (%a5)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
move.w (0xc,%fp),%d2
move.w %d2,(-2,%fp)
bsr.s UP
subq.l #2,%sp
move.w %d2,-(%sp)
movea.l %fp,%a1
bsr.s PUT
addq.l #2,%sp
move.w %d2,-(%sp)
bsr.s PUT2
addq.w #4,%sp
move.l (8,%fp),-(%sp)
bsr.w IS_LEAF
addq.w #4,%sp
tst.b %d0
bmi.s 1f
subq.l #2,%sp
move.w (-2,%fp),-(%sp)
move.l (8,%fp),-(%sp)
bsr.w SET_KIND
1:
move.l (-0xc,%fp),%d2
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.LEAF_REV889","aw",@nobits
.balign 4
.Ldata:
.space 4
