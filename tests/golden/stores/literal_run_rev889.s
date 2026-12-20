.text
.globl M1
M1:
link.w %fp,#0
pea (%a5)
pea (%a2)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
lea (.Lc0,%pc),%a1
movea.l %a0,%a2
move.l (%a1)+,(%a2)+
move.l (%a1)+,(%a2)+
move.l (%a1),(%a2)
movea.l (-8,%fp),%a2
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x0000,0x0000,0x0000,0x0000,0x0001
.globl M2
M2:
link.w %fp,#0
pea (%a5)
pea (%a2)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
lea (.Lc1,%pc),%a1
movea.l %a0,%a2
move.l (%a1)+,(%a2)+
move.l (%a1)+,(%a2)+
move.l (%a1)+,(%a2)+
move.l (%a1)+,(%a2)+
move.l (%a1)+,(%a2)+
move.l (%a1),(%a2)
movea.l (-8,%fp),%a2
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.Lc1:
.short 0x0000,0x0000,0x0000,0x0000,0x0000,0x0000,0x001f,0x001f,0x0000,0x0000,0x0000,0x0000
.globl M3
M3:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.l #0x1388,(%a0)
move.l #0x1770,(4,%a0)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl M4
M4:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.l #0xc8,(%a0)
move.w #-2,(4,%a0)
clr.w (6,%a0)
move.b #0x67,(8,%a0)
move.b #1,(9,%a0)
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.LITERAL_RUN_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
