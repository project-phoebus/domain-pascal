.text
.globl BUSY
BUSY:
link.w %fp,#-8
movem.l %d2-%d6,-(%sp)
movea.l (0xc,%fp),%a0
move.l (%a0),(-8,%fp)
move.l (-8,%fp),%d2
move.l (-8,%fp),%d3
add.l %d2,%d2
move.l %d3,%d0
move.l (-8,%fp),%d4
add.l %d0,%d0
lsl.l #2,%d4
add.l %d0,%d3
move.l (-8,%fp),%d5
move.l %d5,%d0
move.l (-8,%fp),%d6
lsl.l #2,%d0
add.l %d6,%d6
add.l %d0,%d5
move.l %d6,%d0
pea (-8,%fp)
add.l %d0,%d0
add.l %d0,%d6
jsr (EXEC_$ID_L).l
add.l %d0,%d6
add.l %d6,%d5
add.l %d5,%d4
movea.l (8,%fp),%a0
add.l %d4,%d3
add.l %d3,%d2
move.l %d2,(%a0)
movem.l (-0x1c,%fp),%d2-%d6
unlk %fp
rts
BAD:
link.w %fp,#-4
pea (%a2)
movea.l (%fp),%a2
pea (.Lc0,%pc)
pea (-4,%a2)
bsr.s BUSY
addq.w #8,%sp
move.l #.Lnlg.ELEMENT.0,-(%sp)
pea (%a2)
jsr (PAS_$NLG2).l
movea.l (-8,%fp),%a2
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x0009
.globl ELEMENT
ELEMENT:
link.w %fp,#-0x14
movem.l %d2-%d7/%a2-%a4,-(%sp)
move.l %a5,(-0x10,%fp)
movea.l (8,%fp),%a0
move.w (%a0),(-6,%fp)
move.w (-6,%fp),%d0
movea.l #NGW_TAB,%a0
ext.l %d0
lsl.l #3,%d0
lea (0,%a0,%d0.l),%a1
move.l %a1,(-0x14,%fp)
movea.l %a1,%a0
addq.w #1,(-6,%a0)
movea.l %a1,%a0
tst.w (-8,%a0)
ble.s 1f
bsr.s BAD
1:
pea (-1).w
bra.s 3f
.Lnlg.ELEMENT.0:
.short 0x2a6e,0xfff0
movea.l (-0x14,%fp),%a0
move.w (-8,%a0),%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
movea.l (-0x14,%fp),%a0
move.w (-6,%a0),%d0
ext.l %d0
addi.l #9,%d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
movea.l (-0x14,%fp),%a0
move.w #7,(-6,%a0)
move.w (-6,%fp),%d0
movea.l #NGW_TAB,%a0
ext.l %d0
lsl.l #3,%d0
move.w (-6,%a0,%d0.l),%d0
ext.l %d0
move.l %d0,-(%sp)
3:
jsr (EXEC_$LOGV_L).l
movem.l (-0x38,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
BAD.2:
link.w %fp,#-4
pea (%a2)
movea.l (%fp),%a2
pea (.Lc1,%pc)
pea (-4,%a2)
bsr.w BUSY
addq.w #8,%sp
move.l #.Lnlg.POINTER.0,-(%sp)
pea (%a2)
jsr (PAS_$NLG2).l
movea.l (-8,%fp),%a2
unlk %fp
rts
.balignw 4,0x2048
.Lc1:
.short 0x0000,0x000b
.globl POINTER
POINTER:
link.w %fp,#-0x10
movem.l %d2-%d7/%a2-%a4,-(%sp)
move.l %a5,(-0x10,%fp)
movea.l (8,%fp),%a0
move.l (%a0),(-0xc,%fp)
move.l (-0xc,%fp),(-8,%fp)
bsr.s BAD.2
pea (-2).w
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
.Lnlg.POINTER.0:
.short 0x2a6e,0xfff0
movea.l (-8,%fp),%a0
move.w (%a0),%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
movea.l (-8,%fp),%a0
move.w (2,%a0),%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.w (NGW_TAB+0x12).l,%d0
movea.l (-8,%fp),%a0
addq.w #1,%d0
move.w %d0,(2,%a0)
move.w #8,(NGW_TAB+0x12).l
move.w (NGW_TAB+0x12).l,%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0x34,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
.globl PLAIN
PLAIN:
link.w %fp,#0
move.w (NGW_TAB+0x18).l,%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.w (NGW_TAB+0x1a).l,%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
unlk %fp
rts
.globl NGW_$RUN
NGW_$RUN:
link.w %fp,#-8
movem.l %d2-%d3,-(%sp)
moveq #9,%d0
movea.l #NGW_TAB,%a0
moveq #1,%d1
addq.l #8,%a0
.balignw 4,0x2048
2:
moveq #0x65,%d2
muls.w %d1,%d2
move.w %d2,(-8,%a0)
move.w %d1,%d2
add.w %d2,%d2
move.w %d2,%d3
lsl.w #2,%d3
add.w %d3,%d2
addi.w #0xa,%d2
move.w %d2,(-6,%a0)
addq.w #1,%d1
addq.l #8,%a0
dbf %d0,2b
pea (.Lc2,%pc)
bsr.w ELEMENT
addq.w #4,%sp
lea (NGW_TAB+8).l,%a0
move.l %a0,(-8,%fp)
pea (-8,%fp)
bsr.w POINTER
addq.w #4,%sp
move.w #0x12f,(NGW_TAB+0x18).l
moveq #0xa,%d0
add.w (NGW_TAB+0xa).l,%d0
move.w %d0,(NGW_TAB+0x1a).l
bsr.w PLAIN
move.w (NGW_TAB+0xa).l,%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
clr.l -(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0x10,%fp),%d2-%d3
unlk %fp
rts
.Lc2:
.short 0x0001
.balignw 4,0x2048
.comm NGW_TAB,80,4
