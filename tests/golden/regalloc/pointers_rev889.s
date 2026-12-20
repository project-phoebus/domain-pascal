.text
.globl UNION_LIFETIMES
UNION_LIFETIMES:
link.w %fp,#0
pea (%a5)
pea (%a3)
pea (%a2)
lea (.Ldata).l,%a5
movea.l (0xc,%fp),%a2
movea.l (8,%fp),%a3
cmpa.l %a2,%a3
beq.s 1f
pea (%a2)
pea (%a3)
jsr (JOINED).l
addq.w #8,%sp
tst.l (4,%a3)
bne.s 2f
moveq #1,%d0
move.l %d0,(4,%a3)
2:
pea (%a3)
pea (%a2)
jsr (JOINED).l
1:
movea.l (-0xc,%fp),%a2
movea.l (-8,%fp),%a3
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.POINTERS_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
