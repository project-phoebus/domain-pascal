.text
.globl UNLINK
UNLINK:
link.w %fp,#0
pea (%a5)
pea (%a3)
pea (%a2)
lea (.Ldata).l,%a5
movea.l (0xc,%fp),%a2
subq.l #2,%sp
movea.l (8,%fp),%a3
move.w #1,-(%sp)
move.l (2,%a2),-(%sp)
jsr (RELEASE).l
move.l (2,%a2),(2,%a3)
clr.w (%a3)
movea.l (-0xc,%fp),%a2
movea.l (-8,%fp),%a3
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl MAKE
MAKE:
link.w %fp,#-8
movem.l %d2-%d3/%a2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (0xa,%fp),%d3
move.w (8,%fp),%d2
subq.l #2,%sp
move.w %d3,%d0
addq.w #2,%d0
move.w %d0,-(%sp)
jsr (ALLOC).l
addq.w #4,%sp
movea.l %a0,%a2
subq.l #2,%sp
move.w #2,-(%sp)
pea (%a2)
jsr (RELEASE).l
move.w %d3,%d0
add.w %d0,%d0
move.w %d0,(6,%a2)
move.w %d2,(%a2)
movea.l %a2,%a0
movem.l (-0x18,%fp),%d2-%d3/%a2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.ENTRY_ORDER_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
