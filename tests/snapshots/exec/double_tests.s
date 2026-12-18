.text
.globl SIGN
SIGN:
link.w %fp,#0
movem.l %d2-%d5/%a2,-(%sp)
movea.l (8,%fp),%a2
pea (%a2)
jsr (FPP_$).l
.short 0x0074,0xff34
bne.s 1f
pea (.Lc0,%pc)
bra.s 5f
1:
pea (%a2)
jsr (FPP_$).l
.short 0x0074,0xff34
bge.s 3f
pea (.Lc1,%pc)
bra.s 5f
3:
pea (.Lc2,%pc)
5:
jsr (EXEC_$LOG_L).l
4:
2:
movem.l (-0x14,%fp),%d2-%d5/%a2
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x0000
.Lc2:
.short 0x0000,0x0001
.Lc1:
.short 0xffff,0xffff
.globl DT_$RUN
DT_$RUN:
link.w %fp,#-0x2c
movem.l %d2-%d5,-(%sp)
move.l #0x40040000,(-8,%fp)
clr.l (-4,%fp)
clr.l (-0x10,%fp)
clr.l (-0xc,%fp)
pea (-8,%fp)
bsr.s SIGN
addq.w #4,%sp
pea (-0x10,%fp)
bsr.s SIGN
addq.w #4,%sp
pea (-0x24,%fp)
pea (-8,%fp)
pea (-0x10,%fp)
jsr (FPP_$).l
.short 0x0074,0x008c,0x0080
lea (-0x24,%fp),%a0
move.l (%a0)+,(-0x18,%fp)
move.l (%a0)+,(-0x14,%fp)
pea (-0x18,%fp)
bsr.w SIGN
addq.w #4,%sp
pea (-0x18,%fp)
jsr (FPP_$).l
.short 0x0074,0x0070,0x00a0,0x4000,0x0000,0x0000,0x0000,0x00d0
move.l %d0,(-0x2c,%fp)
pea (-0x2c,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (-0x18,%fp)
jsr (FPP_$).l
.short 0x0074,0x0070,0x00b8,0x4004,0x0000,0x0000,0x0000
sge %d0
move.b %d0,(-0x2a,%fp)
pea (-0x2a,%fp)
jsr (EXEC_$LOG_BOOL).l
addq.w #4,%sp
pea (-0x18,%fp)
jsr (FPP_$).l
.short 0x0074,0x0070,0x00b8,0x4004,0x0000,0x0000,0x0000
sgt %d0
move.b %d0,(-0x2a,%fp)
pea (-0x2a,%fp)
jsr (EXEC_$LOG_BOOL).l
addq.w #4,%sp
pea (-0x28,%fp)
pea (-0x18,%fp)
jsr (FPP_$).l
.short 0x0074,0x00d4,0xff3e
move.l (-0x28,%fp),(-0x1c,%fp)
move.l (-0x1c,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0x0070,0x0050,0x4020,0x0000
seq %d0
move.b %d0,(-0x2a,%fp)
pea (-0x2a,%fp)
jsr (EXEC_$LOG_BOOL).l
addq.w #4,%sp
move.l (-0x1c,%fp),-(%sp)
jsr (FPP_$ESLV).l
.short 0xff34
bge.s 1f
pea (.Lc1,%pc)
jsr (EXEC_$LOG_L).l
1:
movem.l (-0x3c,%fp),%d2-%d5
unlk %fp
rts
.balignw 4,0x2048
