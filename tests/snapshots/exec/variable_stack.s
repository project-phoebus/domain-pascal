.text
.globl MSG
MSG:
rts
.globl MSGV
MSGV:
rts
.globl KEEP
KEEP:
link.w %fp,#-0x10
movem.l %d2-%d3,-(%sp)
move.l (8,%fp),%d2
move.l (0xc,%fp),%d0
move.l (0x10,%fp),%d1
move.l (0x14,%fp),%d3
move.l %d2,(-0x10,%fp)
move.l %d0,(-0xc,%fp)
move.l %d1,(-8,%fp)
move.l %d3,(-4,%fp)
pea (0xc,%fp)
pea (8,%fp)
bsr.s MSG
addq.w #8,%sp
move.l %d2,-(%sp)
bsr.s MSGV
addq.w #4,%sp
pea (-0x10,%fp)
bsr.s MSG
move.l (-0x10,%fp),%d0
add.l (-0xc,%fp),%d0
add.l (-8,%fp),%d0
add.l (-4,%fp),%d0
movea.l (0x18,%fp),%a0
move.l %d0,(%a0)
movem.l (-0x18,%fp),%d2-%d3
unlk %fp
rts
.globl KEPT
KEPT:
link.w %fp,#-4
movem.l %d2-%d3,-(%sp)
move.l (8,%fp),%d2
move.l (0xc,%fp),%d3
pea (0xc,%fp)
pea (8,%fp)
bsr.s MSG
move.l %d2,%d0
add.l %d3,%d0
movem.l (-0xc,%fp),%d2-%d3
unlk %fp
rts
.globl VSTK_$SHORT
VSTK_$SHORT:
link.w %fp,#-0x24
movem.l %d2-%d4,-(%sp)
moveq #3,%d2
moveq #1,%d3
.balignw 4,0x2048
2:
subq.l #2,%sp
move.w #0x2710,-(%sp)
move.l %d3,-(%sp)
jsr (M$MIS$LLW).l
addq.w #8,%sp
move.l %d0,(-0x24,%fp)
pea (0xa).w
move.l %d3,-(%sp)
bsr.s KEPT
addq.w #8,%sp
add.l (-0x24,%fp),%d0
move.l %d0,(-0x24,%fp)
move.l %d3,%d4
move.l %d4,%d0
neg.l %d4
lsl.l #3,%d0
move.l %d3,-(%sp)
add.l %d0,%d4
pea (1).w
bsr.s KEPT
addq.w #8,%sp
add.l %d0,%d4
move.l %d3,%d0
add.l (-0x24,%fp),%d4
lsl.l #2,%d0
move.l %d4,(-0x1c,%fp,%d0.l)
addq.l #1,%d3
dbf %d2,2b
pea (-4,%fp)
pea (0x3e8).w
pea (0x64).w
pea (0xa).w
pea (1).w
bsr.w KEEP
move.l (-4,%fp),%d0
add.l (-0x18,%fp),%d0
add.l (-0x14,%fp),%d0
add.l (-0x10,%fp),%d0
add.l (-0xc,%fp),%d0
movem.l (-0x30,%fp),%d2-%d4
unlk %fp
rts
.globl MIXED
MIXED:
link.w %fp,#-4
movem.l %d2-%d6,-(%sp)
move.l (8,%fp),%d0
move.l (0x24,%fp),%d2
move.b (0x28,%fp),%d3
move.w (0x2a,%fp),%d4
move.b (0x2c,%fp),%d1
move.l (0x2e,%fp),%d5
move.b (0x32,%fp),%d6
addq.w #1,%d4
add.l %d5,%d5
tst.b %d1
bpl.s 1f
add.l %d2,%d0
clr.w %d1
move.b %d3,%d1
ext.l %d1
add.l %d1,%d0
move.w %d4,%d1
ext.l %d1
add.l %d1,%d0
clr.w %d1
add.l %d5,%d0
move.b %d6,%d1
ext.l %d1
add.l %d1,%d0
bra.s 2f
1:
clr.l %d0
2:
movem.l (-0x18,%fp),%d2-%d6
unlk %fp
rts
.globl VSTK_$FULL
VSTK_$FULL:
link.w %fp,#-4
move.w #0x3c00,-(%sp)
pea (0x14).w
st -(%sp)
move.w #0xa,-(%sp)
move.w #0x900,-(%sp)
pea (8).w
pea (7).w
pea (6).w
pea (5).w
pea (4).w
pea (3).w
pea (2).w
pea (1).w
bsr.w MIXED
unlk %fp
rts
ADD:
link.w %fp,#-4
movea.l (%fp),%a0
movea.l (0x28,%a0),%a1
move.l (-4,%a0),%d0
add.l (%a1),%d0
movea.l (0x2c,%a0),%a1
add.l (%a1),%d0
movea.l (0x30,%a0),%a1
add.l (%a1),%d0
movea.l (0x34,%a0),%a1
add.l (%a1),%d0
move.l %d0,(-4,%a0)
unlk %fp
rts
.globl OUTER
OUTER:
link.w %fp,#-8
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
move.l (%a0),%d0
movea.l (0x10,%fp),%a0
add.l (%a1),%d0
add.l (%a0),%d0
movea.l (0x14,%fp),%a0
add.l (%a0),%d0
movea.l (0x18,%fp),%a0
add.l (%a0),%d0
movea.l (0x1c,%fp),%a0
add.l (%a0),%d0
movea.l (0x20,%fp),%a0
add.l (%a0),%d0
movea.l (0x24,%fp),%a0
add.l (%a0),%d0
move.l %d0,(-4,%fp)
bsr.s ADD
move.l (-4,%fp),%d0
unlk %fp
rts
.globl VSTK_$NESTED
VSTK_$NESTED:
link.w %fp,#-4
pea (.Lc0,%pc)
pea (.Lc1,%pc)
pea (.Lc2,%pc)
pea (.Lc3,%pc)
pea (.Lc4,%pc)
pea (.Lc5,%pc)
pea (.Lc6,%pc)
pea (.Lc7,%pc)
pea (.Lc8,%pc)
pea (.Lc9,%pc)
pea (.Lc10,%pc)
pea (.Lc11,%pc)
bsr.s OUTER
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x000c
.Lc11:
.short 0x0000,0x0001
.Lc10:
.short 0x0000,0x0002
.Lc9:
.short 0x0000,0x0003
.Lc8:
.short 0x0000,0x0004
.Lc7:
.short 0x0000,0x0005
.Lc6:
.short 0x0000,0x0006
.Lc5:
.short 0x0000,0x0007
.Lc4:
.short 0x0000,0x0008
.Lc3:
.short 0x0000,0x0009
.Lc2:
.short 0x0000,0x000a
.Lc1:
.short 0x0000,0x000b
.balignw 4,0x2048
