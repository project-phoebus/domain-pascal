.text
BUMP:
movea.l (4,%sp),%a0
addq.l #1,(%a0)
rts
WORK:
link.w %fp,#-4
pea (%a2)
move.l (8,%fp),-(%sp)
bsr.s BUMP
addq.w #4,%sp
movea.l (8,%fp),%a0
movea.l %a0,%a1
move.l (%a0),(4,%a1)
movea.l %a0,%a2
pea (4,%a2)
bsr.s BUMP
addq.l #2,%sp
movea.l (8,%fp),%a0
move.w (2,%a0),-(%sp)
jsr (EXEC_$MARK).l
addq.l #2,%sp
movea.l (8,%fp),%a0
move.w (6,%a0),-(%sp)
jsr (EXEC_$MARK).l
movea.l (-8,%fp),%a2
unlk %fp
rts
.globl AB_$RUN
AB_$RUN:
link.w %fp,#-0xc
pea (%a5)
lea (.Ldata).l,%a5
move.l (8,%fp),%d0
move.l %d0,%d1
addq.l #1,%d1
move.l %d1,(-8,%fp)
clr.l (-4,%fp)
pea (-8,%fp)
bsr.s WORK
move.l (-4,%fp),%d0
add.l %d0,%d0
add.l (-8,%fp),%d0
movea.l (-0x10,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.ADDR_BYREF_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
