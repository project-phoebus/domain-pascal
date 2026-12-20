.text
.globl SLOT
SLOT:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
pea (4,%a0)
jsr (V).l
addq.w #4,%sp
moveq #1,%d0
movea.l (8,%fp),%a0
move.l %d0,(4,%a0)
pea (%a0)
jsr (V).l
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl KEEP
KEEP:
link.w %fp,#0
pea (%a5)
pea (%a2)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a2
pea (4,%a2)
jsr (Q).l
addq.w #4,%sp
moveq #1,%d0
move.l %d0,(4,%a2)
pea (%a2)
jsr (Q).l
movea.l (-8,%fp),%a2
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.ADDR_BYREF_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
