.text
.globl DOUBLE_UNSIGNED
DOUBLE_UNSIGNED:
link.w %fp,#-0x10
movem.l %d2-%d5,-(%sp)
pea (-0x10,%fp)
move.l (8,%fp),-(%sp)
jsr (FPP_$).l
.short 0x01d8,0x0080
lea (-0x10,%fp),%a0
move.l (%a0)+,(-8,%fp)
move.l (%a0)+,(-4,%fp)
pea (-8,%fp)
jsr (FPP_$).l
.short 0x0074,0x00a8,0x408f,0x4000,0x0000,0x0000,0x00d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
pea (-0x10,%fp)
move.l (0xc,%fp),-(%sp)
jsr (FPP_$).l
.short 0x00c4,0x0080
lea (-0x10,%fp),%a0
move.l (%a0)+,(-8,%fp)
move.l (%a0)+,(-4,%fp)
pea (-8,%fp)
jsr (FPP_$).l
.short 0x0074,0x00a8,0x4008,0x0000,0x0000,0x0000,0x00d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
pea (-0x10,%fp)
move.l (8,%fp),-(%sp)
jsr (FPP_$).l
.short 0x01d8,0x0080
lea (-0x10,%fp),%a0
move.l (%a0)+,(-8,%fp)
move.l (%a0)+,(-4,%fp)
pea (-8,%fp)
jsr (FPP_$).l
.short 0x0074,0xff34
ble.s 1f
pea (1).w
bra.s 3f
1:
clr.l -(%sp)
3:
jsr (EXEC_$LOGV_L).l
movem.l (-0x20,%fp),%d2-%d5
unlk %fp
rts
.balignw 4,0x2048
