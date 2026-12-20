.text
.globl KONST
KONST:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
moveq #9,%d0
moveq #4,%d1
.balignw 4,0x2048
2:
clr.l (0x1e,%a0,%d1.l)
addq.l #4,%d1
dbf %d0,2b
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl FLAGS
FLAGS:
link.w %fp,#-0x14
pea (%a5)
lea (.Ldata).l,%a5
moveq #0xf,%d0
moveq #1,%d1
.balignw 4,0x2048
2:
clr.b (-0x11,%fp,%d1.w)
addq.w #1,%d1
dbf %d0,2b
pea (-0x10,%fp)
jsr (CLEAR).l
movea.l (-0x18,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.SCALED_REV889","aw",@nobits
.balign 4
.space 4
.Ldata:
