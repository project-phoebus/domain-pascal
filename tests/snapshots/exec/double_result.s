.text
.globl TRIPLE
TRIPLE:
link.w %fp,#-0x10
movem.l %d2-%d5,-(%sp)
pea (-0x10,%fp)
movea.l (0xc,%fp),%a0
move.w (%a0),-(%sp)
jsr (FPP_$).l
.short 0x00bc,0x0080
lea (-0x10,%fp),%a0
move.l (%a0)+,(-8,%fp)
move.l (%a0)+,(-4,%fp)
pea (-0x10,%fp)
pea (-8,%fp)
jsr (FPP_$).l
.short 0x0074,0x00a0,0x4008,0x0000,0x0000,0x0000,0x0080
lea (-0x10,%fp),%a0
move.l (%a0)+,(-8,%fp)
move.l (%a0)+,(-4,%fp)
lea (-8,%fp),%a0
movea.l (8,%fp),%a1
move.l (%a0)+,(%a1)
move.l (%a0)+,(4,%a1)
movem.l (-0x20,%fp),%d2-%d5
unlk %fp
rts
.globl HALF_PLUS
HALF_PLUS:
link.w %fp,#-0x10
movem.l %d2-%d5,-(%sp)
pea (-0x10,%fp)
pea (-8,%fp)
move.l (0xc,%fp),-(%sp)
pea (-8,%fp)
movea.l (0x10,%fp),%a0
move.w (%a0),-(%sp)
jsr (FPP_$).l
.short 0x00bc,0x007c,0x0074,0x00a8,0x4000,0x0000,0x0000,0x0000,0x0084,0x0080
lea (-0x10,%fp),%a0
movea.l (8,%fp),%a1
move.l (%a0)+,(%a1)
move.l (%a0)+,(4,%a1)
movem.l (-0x20,%fp),%d2-%d5
unlk %fp
rts
.globl FACT
FACT:
link.w %fp,#-0x1c
movem.l %d2-%d5/%a2-%a3,-(%sp)
movea.l (8,%fp),%a2
movea.l (0xc,%fp),%a3
cmpi.w #1,(%a3)
bgt.s 1f
move.l #0x3ff00000,(%a2)
clr.l (4,%a2)
bra.s 2f
1:
move.w (%a3),%d0
subq.w #1,%d0
move.w %d0,(-0x12,%fp)
pea (-0x12,%fp)
pea (-0x1c,%fp)
bsr.s FACT
addq.w #8,%sp
lea (-0x1c,%fp),%a0
move.l (%a0)+,(-8,%fp)
move.l (%a0)+,(-4,%fp)
pea (-0x10,%fp)
pea (-8,%fp)
move.w (%a3),-(%sp)
jsr (FPP_$).l
.short 0x00bc,0x009c,0x0080
lea (-0x10,%fp),%a0
move.l (%a0)+,(%a2)
move.l (%a0)+,(4,%a2)
2:
movem.l (-0x34,%fp),%d2-%d5/%a2-%a3
unlk %fp
rts
.globl SHOW
SHOW:
link.w %fp,#-4
movem.l %d2-%d5,-(%sp)
move.l (8,%fp),-(%sp)
jsr (FPP_$).l
.short 0x0074,0x00d0
move.w %d0,(-2,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
movem.l (-0x14,%fp),%d2-%d5
unlk %fp
rts
INNER:
link.w %fp,#-0xc
movem.l %d2-%d6/%a2,-(%sp)
move.w (0xc,%fp),%d6
movea.l (%fp),%a2
move.w %d6,%d0
move.w (8,%a2),%d1
ext.l %d0
ext.l %d1
add.l %d1,%d0
pea (-0xc,%fp)
move.l %d0,-(%sp)
jsr (FPP_$).l
.short 0x00c4,0x0080
lea (-0xc,%fp),%a0
movea.l (8,%fp),%a1
move.l (%a0)+,(%a1)
move.l (%a0)+,(4,%a1)
movem.l (-0x24,%fp),%d2-%d6/%a2
unlk %fp
rts
.globl DR_$RUN
DR_$RUN:
link.w %fp,#-0x18
pea (8,%fp)
pea (-0x18,%fp)
bsr.w TRIPLE
addq.w #8,%sp
lea (-0x18,%fp),%a0
move.l (%a0)+,(-8,%fp)
move.l (%a0)+,(-4,%fp)
pea (-8,%fp)
bsr.w SHOW
addq.w #4,%sp
pea (.Lc0,%pc)
pea (-8,%fp)
pea (-0x18,%fp)
bsr.w HALF_PLUS
lea (0xc,%sp),%sp
lea (-0x18,%fp),%a0
move.l (%a0)+,(-0x10,%fp)
move.l (%a0)+,(-0xc,%fp)
pea (-0x10,%fp)
bsr.w SHOW
addq.w #4,%sp
move.w (8,%fp),-(%sp)
pea (-0x18,%fp)
bsr.w INNER
addq.w #6,%sp
pea (-0x18,%fp)
bsr.w SHOW
addq.w #4,%sp
pea (8,%fp)
pea (-0x18,%fp)
bsr.w FACT
addq.w #8,%sp
pea (-0x18,%fp)
bsr.w SHOW
addq.w #4,%sp
move.w #2,-(%sp)
pea (-0x18,%fp)
bsr.w INNER
addq.w #6,%sp
lea (-0x18,%fp),%a0
move.l (%a0)+,(-0x10,%fp)
move.l (%a0)+,(-0xc,%fp)
pea (-0x10,%fp)
bsr.w SHOW
unlk %fp
rts
.Lc0:
.short 0x0019
.balignw 4,0x2048
