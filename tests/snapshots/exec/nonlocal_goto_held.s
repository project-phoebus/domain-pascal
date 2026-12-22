.text
.globl BUSY
BUSY:
link.w %fp,#-8
movem.l %d2-%d5,-(%sp)
pea (.Lc0,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d2
pea (.Lc1,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d3
pea (.Lc2,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d4
pea (.Lc3,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d5
jsr (EXEC_$CLOBBER).l
move.w %d2,%d0
move.w %d3,%d1
ext.l %d0
ext.l %d1
add.l %d1,%d0
move.w %d4,%d1
ext.l %d1
add.l %d1,%d0
move.w %d5,%d1
ext.l %d1
add.l %d1,%d0
move.w %d2,%d1
muls.w %d3,%d1
add.l %d1,%d0
move.w %d4,%d1
muls.w %d5,%d1
add.l %d1,%d0
bpl.s 1f
subq.l #2,%sp
move.w #-1,-(%sp)
jsr (EXEC_$LOGV_W).l
1:
movem.l (-0x18,%fp),%d2-%d5
unlk %fp
rts
.Lc0:
.short 0x0001
.Lc3:
.short 0x0004
.Lc2:
.short 0x0003
.Lc1:
.short 0x0002
BAD:
link.w %fp,#-0xc
movem.l %d2-%d5/%a2,-(%sp)
movea.l (%fp),%a2
pea (.Lc0,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d2
pea (.Lc1,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d3
pea (.Lc2,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d4
pea (.Lc3,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d5
jsr (EXEC_$CLOBBER).l
move.w %d2,%d0
move.w %d3,%d1
ext.l %d0
ext.l %d1
add.l %d1,%d0
move.w %d4,%d1
ext.l %d1
add.l %d1,%d0
move.w %d5,%d1
ext.l %d1
add.l %d1,%d0
move.w %d2,%d1
muls.w %d3,%d1
add.l %d1,%d0
move.w %d4,%d1
muls.w %d5,%d1
add.l %d1,%d0
tst.l %d0
ble.s 1f
pea (.Lnlg.ELEMENT.0,%pc)
pea (%a2)
jsr (PAS_$NLG2).l
1:
movem.l (-0x20,%fp),%d2-%d5/%a2
unlk %fp
rts
.globl ELEMENT
ELEMENT:
link.w %fp,#-8
movem.l %d2-%d7/%a2-%a4,-(%sp)
move.l %a5,(-6,%fp)
movea.l (8,%fp),%a0
move.w (%a0),(-2,%fp)
move.w (-2,%fp),%d0
movea.l #NGH_TAB,%a0
ext.l %d0
lsl.l #2,%d0
addq.w #1,(-2,%a0,%d0.l)
tst.w (-4,%a0,%d0.l)
ble.s 1f
bsr.w BAD
1:
subq.l #2,%sp
move.w (-2,%fp),-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
.Lnlg.ELEMENT.0:
.short 0x2a6e,0xfffa
subq.l #2,%sp
move.w (-2,%fp),%d0
movea.l #NGH_TAB,%a0
ext.l %d0
lsl.l #2,%d0
move.w (-2,%a0,%d0.l),%d0
subq.w #1,%d0
move.w %d0,-(%sp)
jsr (EXEC_$LOGV_W).l
movem.l (-0x2c,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
BAD.2:
link.w %fp,#-4
pea (%a2)
movea.l (%fp),%a2
bsr.w BUSY
pea (.Lnlg.GIVEN.0,%pc)
pea (%a2)
jsr (PAS_$NLG2).l
movea.l (-8,%fp),%a2
unlk %fp
rts
.globl GIVEN
GIVEN:
link.w %fp,#-0xc
movem.l %d2-%d7/%a2-%a4,-(%sp)
move.l %a5,(-0xc,%fp)
movea.l (8,%fp),%a0
move.l (%a0),(-8,%fp)
move.l (-8,%fp),(-4,%fp)
movea.l (-4,%fp),%a0
cmpi.w #4,(%a0)
ble.s 2f
bsr.s BAD.2
bra.s 2f
.Lnlg.GIVEN.0:
.short 0x2a6e,0xfff4
subq.l #2,%sp
movea.l (-4,%fp),%a0
move.w (2,%a0),-(%sp)
jsr (EXEC_$LOGV_W).l
2:
movem.l (-0x30,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
.globl GET
GET:
link.w %fp,#-8
movea.l (8,%fp),%a0
move.w (%a0),%d0
movea.l #NGH_TAB,%a0
move.w %d0,%d1
ext.l %d1
lsl.l #2,%d1
lea (-4,%a0,%d1.l),%a0
unlk %fp
rts
BAD.3:
link.w %fp,#-4
pea (%a2)
movea.l (%fp),%a2
bsr.w BUSY
pea (.Lnlg.CALLED.0,%pc)
pea (%a2)
jsr (PAS_$NLG2).l
movea.l (-8,%fp),%a2
unlk %fp
rts
.globl CALLED
CALLED:
link.w %fp,#-0xc
movem.l %d2-%d7/%a2-%a4,-(%sp)
move.l %a5,(-0xa,%fp)
movea.l (8,%fp),%a0
move.w (%a0),(-6,%fp)
pea (-6,%fp)
bsr.s GET
addq.w #4,%sp
move.l %a0,(-4,%fp)
cmpi.w #4,(%a0)
ble.s 2f
bsr.s BAD.3
bra.s 2f
.Lnlg.CALLED.0:
.short 0x2a6e,0xfff6
subq.l #2,%sp
movea.l (-4,%fp),%a0
move.w (2,%a0),-(%sp)
jsr (EXEC_$LOGV_W).l
2:
movem.l (-0x30,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
BAD.4:
link.w %fp,#-0xc
movem.l %d2-%d5/%a2,-(%sp)
movea.l (%fp),%a2
pea (.Lc0,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d2
pea (.Lc1,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d3
pea (.Lc2,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d4
pea (.Lc3,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d5
jsr (EXEC_$CLOBBER).l
move.w %d2,%d0
move.w %d3,%d1
ext.l %d0
ext.l %d1
add.l %d1,%d0
move.w %d4,%d1
ext.l %d1
add.l %d1,%d0
move.w %d5,%d1
ext.l %d1
add.l %d1,%d0
move.w %d2,%d1
muls.w %d3,%d1
add.l %d1,%d0
move.w %d4,%d1
muls.w %d5,%d1
add.l %d1,%d0
tst.l %d0
ble.s 1f
pea (.Lnlg.AGAIN.1,%pc)
pea (%a2)
jsr (PAS_$NLG2).l
1:
movem.l (-0x20,%fp),%d2-%d5/%a2
unlk %fp
rts
.globl AGAIN
AGAIN:
link.w %fp,#-8
movem.l %d2-%d7/%a2-%a4,-(%sp)
move.l %a5,(-8,%fp)
movea.l (8,%fp),%a0
move.w (%a0),(-4,%fp)
clr.w (-2,%fp)
.balignw 4,0x2048
1:
move.w (-4,%fp),%d0
movea.l #NGH_TAB,%a0
ext.l %d0
lsl.l #2,%d0
addq.w #1,(-2,%a0,%d0.l)
cmpi.w #2,(-2,%fp)
bge.s 2f
bsr.w BAD.4
2:
subq.l #2,%sp
move.w (-4,%fp),%d0
movea.l #NGH_TAB,%a0
ext.l %d0
lsl.l #2,%d0
move.w (-2,%a0,%d0.l),%d0
subq.w #1,%d0
move.w %d0,-(%sp)
jsr (EXEC_$LOGV_W).l
bra.s 3f
.Lnlg.AGAIN.1:
.short 0x2a6e,0xfff8
addq.w #1,(-2,%fp)
bra.s 1b
3:
movem.l (-0x2c,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
BAD.5:
link.w %fp,#-0xc
movem.l %d2-%d5/%a2,-(%sp)
movea.l (%fp),%a2
pea (.Lc0,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d2
pea (.Lc1,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d3
pea (.Lc2,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d4
pea (.Lc3,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d5
jsr (EXEC_$CLOBBER).l
move.w %d2,%d0
move.w %d3,%d1
ext.l %d0
ext.l %d1
add.l %d1,%d0
move.w %d4,%d1
ext.l %d1
add.l %d1,%d0
move.w %d5,%d1
ext.l %d1
add.l %d1,%d0
move.w %d2,%d1
muls.w %d3,%d1
add.l %d1,%d0
move.w %d4,%d1
muls.w %d5,%d1
add.l %d1,%d0
tst.l %d0
ble.s 1f
pea (.Lnlg.RESULT.0,%pc)
pea (%a2)
jsr (PAS_$NLG2).l
1:
movem.l (-0x20,%fp),%d2-%d5/%a2
unlk %fp
rts
.globl RESULT
RESULT:
link.w %fp,#-8
movem.l %d2-%d7/%a2-%a4,-(%sp)
move.l %a5,(-8,%fp)
movea.l (8,%fp),%a0
move.w (%a0),%d2
move.w #-1,(-4,%fp)
cmpi.w #5,%d2
ble.s 1f
bsr.w BAD.5
1:
move.w %d2,(-4,%fp)
.Lnlg.RESULT.0:
.short 0x2a6e,0xfff8
bsr.w BUSY
move.w (-4,%fp),%d0
movem.l (-0x2c,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
BAD.6:
link.w %fp,#-0x10
movem.l %d2-%d5/%a2,-(%sp)
movea.l (%fp),%a2
pea (.Lc0,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d2
pea (.Lc1,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d3
pea (.Lc2,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d4
pea (.Lc3,%pc)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
move.w %d0,%d5
jsr (EXEC_$CLOBBER).l
move.w %d2,%d0
move.w %d3,%d1
ext.l %d0
ext.l %d1
add.l %d1,%d0
move.w %d4,%d1
ext.l %d1
add.l %d1,%d0
move.w %d5,%d1
ext.l %d1
add.l %d1,%d0
move.w %d2,%d1
muls.w %d3,%d1
add.l %d1,%d0
move.w %d4,%d1
muls.w %d5,%d1
add.l %d1,%d0
tst.l %d0
ble.s 1f
pea (.Lnlg.MIDDLE.0,%pc)
pea (%a2)
jsr (PAS_$NLG2).l
1:
movem.l (-0x24,%fp),%d2-%d5/%a2
unlk %fp
rts
MIDDLE:
link.w %fp,#-8
movem.l %d2-%d7/%a2-%a4,-(%sp)
move.l %a5,(-8,%fp)
move.w (8,%fp),%d0
movea.l (0,%fp),%a0
add.w %d0,(-2,%a0)
movea.l (0,%fp),%a0
tst.w (-2,%a0)
ble.s 1f
bsr.w BAD.6
1:
movea.l (0,%fp),%a0
clr.w (-2,%a0)
.Lnlg.MIDDLE.0:
.short 0x2a6e,0xfff8
subq.l #2,%sp
movea.l (0,%fp),%a0
move.w (-2,%a0),-(%sp)
jsr (EXEC_$LOGV_W).l
movea.l (0,%fp),%a0
addq.w #1,(-2,%a0)
movem.l (-0x2c,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
.globl OUTER
OUTER:
link.w %fp,#-4
movea.l (8,%fp),%a0
move.w (%a0),%d0
move.w %d0,(-2,%fp)
subq.l #2,%sp
move.w #1,-(%sp)
bsr.s MIDDLE
addq.w #4,%sp
subq.l #2,%sp
move.w (-2,%fp),-(%sp)
jsr (EXEC_$LOGV_W).l
unlk %fp
rts
.globl NGH_$RUN
NGH_$RUN:
link.w %fp,#-8
movem.l %d2-%d3,-(%sp)
moveq #9,%d0
movea.l #NGH_TAB,%a0
moveq #1,%d1
addq.l #4,%a0
.balignw 4,0x2048
2:
move.w %d1,(-4,%a0)
move.w %d1,%d2
add.w %d2,%d2
move.w %d2,%d3
lsl.w #2,%d3
add.w %d3,%d2
move.w %d2,(-2,%a0)
addq.w #1,%d1
addq.l #4,%a0
dbf %d0,2b
pea (.Lc4,%pc)
bsr.w ELEMENT
addq.w #4,%sp
move.w #9,(NGH_TAB+0x1c).l
move.w #5,(NGH_TAB+0x1e).l
lea (NGH_TAB+0x1c).l,%a0
move.l %a0,(-8,%fp)
pea (-8,%fp)
bsr.w GIVEN
addq.w #4,%sp
move.w #6,(NGH_TAB+0x22).l
pea (.Lc5,%pc)
bsr.w CALLED
addq.w #4,%sp
pea (.Lc6,%pc)
bsr.w AGAIN
addq.w #4,%sp
subq.l #2,%sp
pea (.Lc7,%pc)
bsr.w RESULT
addq.w #4,%sp
move.w %d0,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
subq.l #2,%sp
pea (.Lc2,%pc)
bsr.w RESULT
addq.w #4,%sp
move.w %d0,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
pea (.Lc8,%pc)
bsr.w OUTER
movem.l (-0x10,%fp),%d2-%d3
unlk %fp
rts
.Lc4:
.short 0x0005
.Lc8:
.short 0x0028
.Lc7:
.short 0x0006
.Lc6:
.short 0x0007
.Lc5:
.short 0x0009
.balignw 4,0x2048
.comm NGH_TAB,40,4
