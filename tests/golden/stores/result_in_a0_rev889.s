.text
.globl MAKE
MAKE:
link.w %fp,#-8
pea (%a5)
pea (%a2)
move.l %d2,-(%sp)
lea (.Ldata).l,%a5
subq.l #2,%sp
move.w (8,%fp),%d2
move.w #0x14,-(%sp)
jsr (ALLOC).l
move.w %d2,(%a0)
movea.l %a5,%a1
lea (4,%a0),%a2
move.l (%a1)+,(%a2)+
move.l (%a1)+,(%a2)+
move.l (%a1),(%a2)
move.w #2,(2,%a0)
move.l (-0x14,%fp),%d2
movea.l (-0x10,%fp),%a2
movea.l (-0xc,%fp),%a5
unlk %fp
rts
.globl FOLLOWS
FOLLOWS:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
movea.l (0xc,%fp),%a1
movea.l (8,%fp),%a0
clr.b %d0
cmpa.l (0x10,%a0),%a1
bne.s 2f
cmpa.l (0x10,%a1),%a0
beq.s 2f
st %d0
2:
movea.l (-8,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.RESULT_IN_A0_REV889","aw",@nobits
.balign 4
.Ldata:
.space 12
