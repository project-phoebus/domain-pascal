.text
.globl WORK
WORK:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w (%a0),%d0
move.w %d0,%d1
ext.l %d1
lsl.l #2,%d1
addq.l #1,(0x18,%a5,%d1.l)
jsr (EXEC_$CLOBBER).l
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl IN_WITH
IN_WITH:
link.w %fp,#-8
movem.l %d2-%d7/%a2-%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
movea.l (%a0),%a0
movea.l (0x16,%a0),%a0
move.l %a0,(-8,%fp)
move.w #7,(%a0)
pea (0x34,%a5)
jsr (FAULT_$CATCH).l
addq.w #4,%sp
tst.l %d0
beq.s 1f
subq.l #2,%sp
move.w #0x65,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
subq.l #2,%sp
movea.l (-8,%fp),%a0
move.w (%a0),-(%sp)
jsr (EXEC_$LOGV_W).l
movea.l (-8,%fp),%a0
addq.w #1,(%a0)
bra.s 2f
1:
movea.l (-8,%fp),%a0
move.w (%a0),%d0
subq.w #6,%d0
move.w %d0,(-2,%fp)
pea (-2,%fp)
bsr.w WORK
addq.w #4,%sp
movea.l (-8,%fp),%a0
move.w (%a0),%d0
movea.l (-8,%fp),%a0
ext.l %d0
move.l %d0,(6,%a0)
pea (0x34,%a5)
jsr (FAULT_$THROW).l
2:
movem.l (-0x30,%fp),%d2-%d7/%a2-%a5
unlk %fp
rts
INNER:
link.w %fp,#-8
movem.l %d2-%d7/%a2-%a4,-(%sp)
movea.l (%fp),%a0
move.l %a0,(-8,%fp)
move.w (8,%a0),(-2,%a0)
pea (0x34,%a5)
jsr (FAULT_$CATCH).l
addq.w #4,%sp
tst.l %d0
beq.s 1f
subq.l #2,%sp
move.w #0xc9,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
subq.l #2,%sp
movea.l (-8,%fp),%a0
move.w (-2,%a0),-(%sp)
jsr (EXEC_$LOGV_W).l
bra.s 3f
1:
movea.l (-8,%fp),%a0
pea (-2,%a0)
bsr.w WORK
addq.w #4,%sp
pea (0x34,%a5)
jsr (FAULT_$THROW).l
3:
movem.l (-0x2c,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
.globl OUTER
OUTER:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
bsr.s INNER
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl PARAMS
PARAMS:
link.w %fp,#-8
movem.l %d2-%d7/%a2-%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w (%a0),%d0
move.l %d0,(-8,%fp)
move.w %d0,%d1
subq.w #4,%d1
move.w %d1,(-4,%fp)
pea (-4,%fp)
bsr.w WORK
addq.w #4,%sp
pea (0x34,%a5)
jsr (FAULT_$CATCH).l
addq.w #4,%sp
tst.l %d0
beq.s 1f
subq.l #2,%sp
move.w #0x12d,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
subq.l #2,%sp
move.l (-8,%fp),%d0
move.w %d0,-(%sp)
jsr (EXEC_$LOGV_W).l
move.l (-8,%fp),%d0
movea.l (0xc,%fp),%a0
move.w %d0,%d1
movea.l (%a0),%a0
ext.l %d1
move.l %d1,(0xa,%a0)
bra.s 2f
1:
move.l (-8,%fp),%d0
move.w %d0,%d1
subq.w #3,%d1
move.w %d1,(-4,%fp)
pea (-4,%fp)
bsr.w WORK
addq.w #4,%sp
pea (0x34,%a5)
jsr (FAULT_$THROW).l
2:
movem.l (-0x30,%fp),%d2-%d7/%a2-%a5
unlk %fp
rts
.globl IN_LOOP
IN_LOOP:
link.w %fp,#-0x10
movem.l %d2-%d7/%a2-%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.l (%a0),(-4,%fp)
movea.l (0xc,%fp),%a0
subq.l #2,%sp
move.w (%a0),%d2
move.w #0x191,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
move.w %d2,%d0
move.l %d0,(-0x10,%fp)
subq.w #1,(-0xe,%fp)
bmi.s 1f
move.w #1,(-6,%fp)
.balignw 4,0x2048
2:
pea (0x34,%a5)
jsr (FAULT_$CATCH).l
addq.w #4,%sp
tst.l %d0
beq.s 4f
subq.l #2,%sp
move.w (-6,%fp),-(%sp)
jsr (EXEC_$LOGV_W).l
bra.s 6f
4:
pea (-6,%fp)
bsr.w WORK
addq.w #4,%sp
move.w (-6,%fp),%d0
ext.l %d0
movea.l (-4,%fp),%a0
move.l %d0,%d1
lsl.l #2,%d1
move.l %d0,(-2,%a0,%d1.l)
pea (0x34,%a5)
jsr (FAULT_$THROW).l
6:
addq.w #4,%sp
addq.w #1,(-6,%fp)
subq.w #1,(-0xe,%fp)
bcc.s 2b
1:
subq.l #2,%sp
move.w #0x1f3,-(%sp)
jsr (EXEC_$LOGV_W).l
movem.l (-0x38,%fp),%d2-%d7/%a2-%a5
unlk %fp
rts
.globl RESULT
RESULT:
link.w %fp,#-4
movem.l %d2-%d7/%a2-%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w (%a0),(-2,%fp)
move.w (-2,%fp),%d0
add.w %d0,%d0
move.w %d0,%d1
lsl.w #2,%d1
add.w %d1,%d0
addq.w #1,%d0
move.w %d0,(-4,%fp)
pea (0x34,%a5)
jsr (FAULT_$CATCH).l
addq.w #4,%sp
tst.l %d0
bne.s 1f
pea (-2,%fp)
bsr.w WORK
addq.w #4,%sp
pea (0x34,%a5)
jsr (FAULT_$THROW).l
1:
move.w (-4,%fp),%d0
movem.l (-0x2c,%fp),%d2-%d7/%a2-%a5
unlk %fp
rts
.globl ABNORMAL_REGISTERS_$RUN
ABNORMAL_REGISTERS_$RUN:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
lea (%a5),%a0
move.l %a0,(-4,%fp)
lea (0x1a,%a5),%a0
move.l %a0,(0x16,%a5)
pea (-4,%fp)
bsr.w IN_WITH
addq.w #4,%sp
subq.l #2,%sp
move.w #0x6e,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
subq.l #2,%sp
move.w (0x1a,%a5),-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
subq.l #2,%sp
move.w #1,-(%sp)
bsr.w OUTER
addq.w #4,%sp
pea (-4,%fp)
pea (.Lc0,%pc)
bsr.w PARAMS
addq.w #8,%sp
pea (.Lc1,%pc)
pea (-4,%fp)
bsr.w IN_LOOP
addq.w #8,%sp
subq.l #2,%sp
move.w #0x1f5,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
subq.l #2,%sp
pea (.Lc2,%pc)
bsr.w RESULT
addq.w #4,%sp
move.w %d0,-(%sp)
jsr (EXEC_$LOGV_W).l
movea.l (-8,%fp),%a5
unlk %fp
rts
.Lc0:
.short 0x0005
.Lc2:
.short 0x0004
.Lc1:
.short 0x0003
.balignw 4,0x2048
.section ".bss.moddata.ABNORMAL_REGISTERS","aw",@nobits
.balign 4
.Ldata:
.space 72
