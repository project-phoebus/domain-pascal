.text
.globl BOTH
BOTH:
link.w %fp,#0
pea (%a5)
pea (%a3)
pea (%a2)
lea (.Ldata).l,%a5
movea.l (0xc,%fp),%a0
movea.l (8,%fp),%a1
addq.l #1,(%a1)
lea (4,%a1),%a2
movea.l %a0,%a3
move.l (%a2)+,(%a3)+
move.l (%a2)+,(%a3)+
move.l (%a2)+,(%a3)+
move.l (%a2)+,(%a3)+
move.l (%a2)+,(%a3)+
move.l (%a2)+,(%a3)+
move.l (%a2)+,(%a3)+
move.l (%a2),(%a3)
move.b #0x61,(%a0)
movea.l (-0xc,%fp),%a2
movea.l (-8,%fp),%a3
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl GIVEN
GIVEN:
link.w %fp,#0
pea (%a5)
pea (%a2)
lea (.Ldata).l,%a5
movea.l (0xc,%fp),%a0
movea.l (8,%fp),%a1
addq.l #1,(%a1)
lea (4,%a1),%a2
movea.l %a0,%a1
moveq #7,%d0
.balignw 4,0x2048
1:
move.b (%a2)+,(%a1)+
move.b (%a2)+,(%a1)+
move.b (%a2)+,(%a1)+
move.b (%a2)+,(%a1)+
dbf %d0,1b
move.b #0x61,(%a0)
movea.l (-8,%fp),%a2
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl SWAP
SWAP:
link.w %fp,#0
pea (%a5)
pea (%a2)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w #1,(0x3c,%a0)
lea (0x40,%a0),%a1
movea.l %a0,%a2
moveq #4,%d0
.balignw 4,0x2048
1:
move.l (%a1)+,(%a2)+
move.l (%a1)+,(%a2)+
move.l (%a1)+,(%a2)+
dbf %d0,1b
move.w (%a1),(%a2)
move.w #2,(0x7c,%a0)
movea.l (-8,%fp),%a2
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.CHAR_COPY_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
