.text
.globl F
F:
link.w %fp,#0
movem.l %d2-%d5/%a2-%a4,-(%sp)
movea.l (8,%fp),%a2
movea.l (0xc,%fp),%a3
movea.l (0x10,%fp),%a4
clr.w (%a4)
move.l (%a2),-(%sp)
jsr (FPP_$ESLV).l
.short 0xff34
bge.s 1f
move.w #1,(%a4)
1:
move.l (%a2),-(%sp)
jsr (FPP_$ESLV).l
.short 0xff34
blt.s 2f
move.w #2,(%a4)
2:
pea (%a3)
jsr (FPP_$).l
.short 0x0074,0xff34
bpl.s 3f
move.w #3,(%a4)
3:
pea (%a3)
jsr (FPP_$).l
.short 0x0074,0xff34
bmi.s 4f
move.w #4,(%a4)
4:
movem.l (-0x1c,%fp),%d2-%d5/%a2-%a4
unlk %fp
rts
.balignw 4,0x2048
