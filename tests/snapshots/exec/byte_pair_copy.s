.text
.globl SHOW
SHOW:
link.w %fp,#-4
movem.l %d2-%d3/%a2-%a3,-(%sp)
movea.l (8,%fp),%a2
movea.l (0xc,%fp),%a3
moveq #1,%d2
moveq #1,%d3
.balignw 4,0x2048
2:
clr.l %d0
move.b (-1,%a2,%d3.w),%d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
addq.w #1,%d3
dbf %d2,2b
moveq #1,%d2
moveq #1,%d3
.balignw 4,0x2048
5:
clr.l %d0
move.b (-1,%a3,%d3.w),%d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
addq.w #1,%d3
dbf %d2,5b
movem.l (-0x14,%fp),%d2-%d3/%a2-%a3
unlk %fp
rts
.globl FROM_DEV
FROM_DEV:
link.w %fp,#-4
movea.l (8,%fp),%a0
move.w (2,%a0),(-2,%fp)
movea.l (8,%fp),%a0
move.w (4,%a0),(-4,%fp)
pea (-4,%fp)
pea (-2,%fp)
bsr.s SHOW
unlk %fp
rts
.globl FROM_TAB
FROM_TAB:
link.w %fp,#-4
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
move.w (%a1),%d0
add.w %d0,%d0
move.w (0,%a0,%d0.w),(-2,%fp)
move.w (2,%a0,%d0.w),(-4,%fp)
pea (-4,%fp)
pea (-2,%fp)
bsr.w SHOW
unlk %fp
rts
.globl FROM_ODD
FROM_ODD:
link.w %fp,#-0x10
movea.l (8,%fp),%a0
move.w (2,%a0),(-0xe,%fp)
move.w (4,%a0),(-0xc,%fp)
move.b (-0xe,%fp),(-2,%fp)
move.b (-0xd,%fp),(-1,%fp)
move.b (-0xc,%fp),(-4,%fp)
move.b (-0xb,%fp),(-3,%fp)
pea (-4,%fp)
pea (-2,%fp)
bsr.w SHOW
unlk %fp
rts
.globl BYTE_PAIR_COPY
BYTE_PAIR_COPY:
link.w %fp,#-0x18
move.b #1,(-4,%fp)
move.b #2,(-3,%fp)
move.b #3,(-2,%fp)
move.b #4,(-1,%fp)
pea (-6,%fp)
bsr.w FROM_DEV
addq.w #4,%sp
move.b #5,(-0xe,%fp)
move.b #6,(-0xd,%fp)
move.b #7,(-0xc,%fp)
move.b #8,(-0xb,%fp)
pea (.Lc0,%pc)
pea (-0x10,%fp)
bsr.w FROM_TAB
addq.w #8,%sp
move.b #0xa,(-0x16,%fp)
move.b #0xb,(-0x15,%fp)
move.b #0xc,(-0x14,%fp)
move.b #0xd,(-0x13,%fp)
pea (-0x18,%fp)
bsr.w FROM_ODD
unlk %fp
rts
.Lc0:
.short 0x0001
.balignw 4,0x2048
