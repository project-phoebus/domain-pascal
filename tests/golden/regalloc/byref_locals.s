.text
.globl LATE
LATE:
link.w %fp,#-4
move.l %d2,-(%sp)
pea (-4,%fp)
pea (-2,%fp)
jsr (GETW).l
addq.w #8,%sp
move.w (-4,%fp),%d0
move.w (-2,%fp),%d1
cmpi.w #3,%d1
bne.s 1f
move.w %d0,%d2
movea.l (8,%fp),%a0
add.w %d1,%d2
move.w %d2,(%a0)
1:
move.l (-8,%fp),%d2
unlk %fp
rts
.globl AFTER_RESULT
AFTER_RESULT:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
pea (-2,%fp)
jsr (GETF).l
move.b %d0,(%a5)
move.w (-2,%fp),%d0
movea.l (8,%fp),%a0
addq.w #2,%d0
move.w %d0,(%a0)
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl TAKEN_OVER
TAKEN_OVER:
link.w %fp,#-4
pea (-4,%fp)
jsr (GETL).l
move.l (-4,%fp),%d0
movea.l (8,%fp),%a0
lsl.l #8,%d0
lsl.l #2,%d0
move.l %d0,(%a0)
unlk %fp
rts
.globl STORED
STORED:
link.w %fp,#0
movem.l %d2/%a2,-(%sp)
move.l (8,%fp),%d2
movea.l (0xc,%fp),%a2
andi.l #0xfffff,%d2
move.l %d2,(%a2)
move.l %d2,(8,%fp)
pea (8,%fp)
jsr (GETL).l
move.l (8,%fp),%d0
addq.l #1,%d0
move.l %d0,(%a2)
movem.l (-8,%fp),%d2/%a2
unlk %fp
rts
.globl IN_PLACE
IN_PLACE:
link.w %fp,#-4
pea (%a2)
move.w (8,%fp),%d0
movea.l (0xa,%fp),%a2
beq.s 1f
move.l (%a2),(-4,%fp)
bra.s 2f
1:
clr.l (-4,%fp)
2:
pea (-4,%fp)
jsr (GETL).l
move.l (-4,%fp),%d0
addq.l #1,%d0
move.l %d0,(%a2)
movea.l (-8,%fp),%a2
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.BYREF_LOCALS","aw",@nobits
.balign 4
.Ldata:
.space 4
