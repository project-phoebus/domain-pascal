.text
.globl CLOBBER
CLOBBER:
link.w %fp,#0
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.l (8,%fp),%d0
move.l %d0,%d1
move.l %d1,%d2
add.l %d2,%d2
add.l %d2,%d1
move.l %d1,(0x1c,%a5)
jsr (EXEC_$CLOBBER).l
movem.l (-8,%fp),%d2/%a5
unlk %fp
rts
CHECK:
link.w %fp,#-4
movem.l %d2/%a2,-(%sp)
move.w (8,%fp),%d2
movea.l (%fp),%a2
move.w %d2,%d0
ext.l %d0
move.l %d0,-(%sp)
bsr.s CLOBBER
addq.w #4,%sp
btst #0,%d2
bne.s 1f
st (-0xa,%a2)
pea (.Lnlg.IN_WHILE.0,%pc)
pea (%a2)
jsr (PAS_$NLG2).l
1:
movem.l (-0xc,%fp),%d2/%a2
unlk %fp
rts
.globl IN_WHILE
IN_WHILE:
link.w %fp,#-0x10
movem.l %d2-%d7/%a2-%a5,-(%sp)
lea (.Ldata).l,%a5
move.l %a5,(-0x10,%fp)
clr.w (-2,%fp)
clr.l (-8,%fp)
bra.s 2f
.balignw 4,0x2048
1:
addq.w #1,(-2,%fp)
clr.b (-0xa,%fp)
subq.l #2,%sp
move.w (-2,%fp),-(%sp)
bsr.s CHECK
addq.w #4,%sp
move.w (-2,%fp),%d0
ext.l %d0
move.l %d0,%d1
lsl.l #2,%d1
move.l %d0,(-4,%a5,%d1.l)
.Lnlg.IN_WHILE.0:
.short 0x2a6e,0xfff0
tst.b (-0xa,%fp)
bpl.s 5f
move.w (-2,%fp),%d0
move.w (-2,%fp),%d1
neg.w %d0
ext.l %d1
ext.l %d0
lsl.l #2,%d1
move.l %d0,(-4,%a5,%d1.l)
5:
move.w (-2,%fp),%d0
ext.l %d0
add.l %d0,(-8,%fp)
2:
move.w (-2,%fp),%d0
cmp.w (8,%fp),%d0
blt.s 1b
move.w (8,%fp),%d2
subq.w #1,%d2
bmi.s 6f
move.w #1,(-2,%fp)
.balignw 4,0x2048
7:
move.w (-2,%fp),%d0
ext.l %d0
lsl.l #2,%d0
move.l (-4,%a5,%d0.l),-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
addq.w #1,(-2,%fp)
dbf %d2,7b
6:
move.l (-8,%fp),-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0x38,%fp),%d2-%d7/%a2-%a5
unlk %fp
rts
LEAVE:
link.w %fp,#-4
pea (%a2)
movea.l (%fp),%a2
move.w (-2,%a2),%d0
ext.l %d0
move.l %d0,-(%sp)
bsr.w CLOBBER
addq.w #4,%sp
cmpi.w #3,(-2,%a2)
bge.s 1f
pea (.Lnlg.IN_REPEAT.0,%pc)
pea (%a2)
jsr (PAS_$NLG2).l
1:
addq.w #1,(-4,%a2)
movea.l (-8,%fp),%a2
unlk %fp
rts
.globl IN_REPEAT
IN_REPEAT:
link.w %fp,#-8
movem.l %d2-%d7/%a2-%a5,-(%sp)
lea (.Ldata).l,%a5
move.l %a5,(-8,%fp)
clr.w (-2,%fp)
clr.w (-4,%fp)
move.w (8,%fp),%d0
movea.l (0xa,%fp),%a0
addq.w #2,%d0
move.w %d0,(%a0)
clr.w (0x20,%a5)
.balignw 4,0x2048
1:
addq.w #1,(-2,%fp)
bsr.s LEAVE
move.w #0x1e,(0x22,%a5)
.Lnlg.IN_REPEAT.0:
.short 0x2a6e,0xfff8
addq.w #1,(0x20,%a5)
cmpi.w #4,(-2,%fp)
blt.s 1b
movea.l (0xa,%fp),%a0
move.w (%a0),%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.w (-4,%fp),%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0x30,%fp),%d2-%d7/%a2-%a5
unlk %fp
rts
.globl NLGL_$RUN
NLGL_$RUN:
link.w %fp,#-4
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
subq.l #2,%sp
move.w (8,%fp),-(%sp)
bsr.w IN_WHILE
addq.w #4,%sp
subq.l #2,%sp
pea (-2,%fp)
move.w (8,%fp),-(%sp)
bsr.w IN_REPEAT
addq.w #8,%sp
move.w (-2,%fp),%d2
move.w (0x20,%a5),%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.w (0x22,%a5),%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.w (0x22,%a5),%d0
ext.l %d0
ext.l %d2
add.l %d2,%d0
subq.l #3,%d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0xc,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.NLGL","aw",@nobits
.balign 4
.Ldata:
.space 40
