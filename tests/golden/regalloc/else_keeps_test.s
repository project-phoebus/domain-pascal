.text
.globl STATUS
STATUS:
link.w %fp,#-4
movem.l %d2/%a2,-(%sp)
movea.l (8,%fp),%a2
move.l (4,%a2),%d2
pea (%a2)
jsr (WORK).l
addq.w #4,%sp
cmpi.l #0xf0003,%d2
beq.s 2f
cmpi.l #0xe000d,%d2
bne.s 1f
2:
pea (%a2)
jsr (WORK).l
bra.s 3f
1:
movea.l (0xc,%fp),%a0
move.l %d2,(%a0)
3:
movem.l (-0xc,%fp),%d2/%a2
unlk %fp
rts
.globl TOKEN
TOKEN:
link.w %fp,#-4
movem.l %a2/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a2
pea (%a5)
jsr (LOCK).l
addq.w #4,%sp
move.w %d0,(-2,%fp)
tst.w (%a2)
beq.s 1f
subq.l #2,%sp
move.w %d0,-(%sp)
pea (%a5)
jsr (UNLOCK).l
addq.w #8,%sp
pea (%a2)
jsr (WORK).l
bra.s 2f
1:
subq.l #2,%sp
move.w %d0,-(%sp)
pea (%a5)
jsr (UNLOCK).l
clr.w (2,%a2)
2:
movem.l (-0xc,%fp),%a2/%a5
unlk %fp
rts
.globl TESTED
TESTED:
link.w %fp,#0
pea (%a2)
movea.l (8,%fp),%a2
cmpi.w #3,(%a2)
bne.s 1f
pea (%a2)
jsr (WORK).l
bra.s 3f
1:
tst.w (%a2)
beq.s 3f
clr.w (2,%a2)
3:
movea.l (-4,%fp),%a2
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.ELSE_KEEPS_TEST","aw",@nobits
.balign 4
.Ldata:
.space 4
