.text
.globl DEEP
DEEP:
link.w %fp,#-0x38
movem.l %d2-%d3,-(%sp)
move.l (8,%fp),%d2
moveq #0xb,%d1
moveq #1,%d3
lea (4,%fp),%a1
.balignw 4,0x2048
2:
subq.l #2,%sp
move.w %d3,-(%sp)
move.l %d2,-(%sp)
jsr (M$MIS$LLW).l
addq.w #8,%sp
addi.l #0x4d,%d0
move.l %d0,(-0x34,%a1)
addq.w #1,%d3
addq.l #4,%a1
dbf %d1,2b
tst.l %d2
ble.s 4f
move.l (-0x30,%fp),%d3
move.l %d2,%d0
add.l (-0x2c,%fp),%d3
subq.l #1,%d0
move.l %d0,-(%sp)
bsr.s DEEP
addq.w #4,%sp
move.l %d0,%d1
add.l (-0x28,%fp),%d1
move.l %d1,-(%sp)
move.l %d3,-(%sp)
jsr (M$MIS$LLL).l
addq.w #8,%sp
add.l (-4,%fp),%d0
bra.s 5f
4:
move.l (-0x20,%fp),%d0
5:
movem.l (-0x40,%fp),%d2-%d3
unlk %fp
rts
.globl LATER
LATER:
link.w %fp,#-8
movem.l %d2-%d7/%a2-%a5,-(%sp)
lea (.Ldata).l,%a5
clr.l (0x10,%a5)
move.w (8,%fp),%d0
move.l %d0,(-8,%fp)
subq.w #1,(-6,%fp)
bmi.w 1f
move.w #1,(-2,%fp)
.balignw 4,0x2048
2:
cmpi.w #1,(-2,%fp)
bne.s 5f
pea (%a5)
jsr (FAULT_$CATCH).l
addq.w #4,%sp
tst.l %d0
beq.s 5f
move.w (-2,%fp),%d0
ext.l %d0
addi.l #0x64,%d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
bra.s 7f
5:
subq.l #2,%sp
move.w (-2,%fp),-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
pea (3).w
bsr.w DEEP
addq.w #4,%sp
move.l (0x14,%a5),%d1
add.l %d0,%d1
move.l %d1,(0x14,%a5)
cmpi.w #3,(-2,%fp)
seq %d0
tst.l (0x10,%a5)
seq %d1
and.b %d1,%d0
bpl.s 6f
moveq #1,%d0
move.l %d0,(0x10,%a5)
pea (%a5)
jsr (FAULT_$THROW).l
7:
addq.w #4,%sp
6:
addq.w #1,(-2,%fp)
subq.w #1,(-6,%fp)
bcc.s 2b
1:
movem.l (-0x30,%fp),%d2-%d7/%a2-%a5
unlk %fp
rts
.globl BOTH
BOTH:
link.w %fp,#-0x10
movem.l %d2-%d7/%a2-%a5,-(%sp)
lea (.Ldata).l,%a5
clr.l (0x10,%a5)
move.w (8,%fp),%d0
move.l %d0,(-0xc,%fp)
subq.w #1,(-0xa,%fp)
bmi.w 1f
move.w #1,(-2,%fp)
.balignw 4,0x2048
2:
move.l (-0x10,%fp),%d0
move.w (0xa,%fp),%d0
move.l %d0,(-0x10,%fp)
subq.w #1,(-0xe,%fp)
bmi.w 4f
move.w #1,(-4,%fp)
.balignw 4,0x2048
5:
pea (%a5)
jsr (FAULT_$CATCH).l
addq.w #4,%sp
tst.l %d0
beq.s 7f
move.w (-2,%fp),%d0
ext.l %d0
add.l %d0,%d0
move.l %d0,%d1
lsl.l #2,%d1
add.l %d1,%d0
move.w (-4,%fp),%d1
addi.l #0x3e8,%d0
ext.l %d1
add.l %d1,%d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
bra.s 9f
7:
subq.l #2,%sp
move.w (-2,%fp),%d0
add.w %d0,%d0
move.w %d0,%d1
lsl.w #2,%d1
add.w %d1,%d0
add.w (-4,%fp),%d0
move.w %d0,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
pea (2).w
bsr.w DEEP
addq.w #4,%sp
move.l (0x14,%a5),%d1
add.l %d0,%d1
move.l %d1,(0x14,%a5)
cmpi.w #1,(-2,%fp)
seq %d0
cmpi.w #2,(-4,%fp)
seq %d1
and.b %d1,%d0
tst.l (0x10,%a5)
seq %d1
and.b %d1,%d0
bpl.s 8f
moveq #1,%d0
move.l %d0,(0x10,%a5)
pea (%a5)
jsr (FAULT_$THROW).l
9:
addq.w #4,%sp
8:
addq.w #1,(-4,%fp)
subq.w #1,(-0xe,%fp)
bcc.w 5b
4:
addq.w #1,(-2,%fp)
subq.w #1,(-0xa,%fp)
bcc.w 2b
1:
movem.l (-0x38,%fp),%d2-%d7/%a2-%a5
unlk %fp
rts
.globl FOUR
FOUR:
link.w %fp,#-8
movem.l %d2-%d5,-(%sp)
move.l (8,%fp),%d4
move.l (0xc,%fp),%d3
move.l (0x10,%fp),%d2
move.l (0x14,%fp),%d1
subq.l #2,%sp
move.w #0x3e8,-(%sp)
move.l %d4,-(%sp)
jsr (M$MIS$LLW).l
addq.w #8,%sp
move.l %d0,(-8,%fp)
subq.l #2,%sp
move.w #0x64,-(%sp)
move.l %d3,-(%sp)
jsr (M$MIS$LLW).l
add.l (-8,%fp),%d0
move.l %d2,%d4
add.l %d4,%d4
move.l %d4,%d5
lsl.l #2,%d5
add.l %d5,%d4
add.l %d4,%d0
add.l %d1,%d0
movem.l (-0x18,%fp),%d2-%d5
unlk %fp
rts
.globl HELD
HELD:
link.w %fp,#-8
movem.l %d2-%d7/%a2-%a5,-(%sp)
lea (.Ldata).l,%a5
clr.l (0x10,%a5)
subq.l #2,%sp
move.w #0x2710,-(%sp)
move.l (8,%fp),-(%sp)
jsr (M$MIS$LLW).l
addq.w #8,%sp
move.l %d0,(-8,%fp)
pea (%a5)
jsr (FAULT_$CATCH).l
addq.w #4,%sp
move.l %d0,-(%sp)
move.l (-8,%fp),%d0
move.l %d0,-(%sp)
jsr (M$MIS$LLL).l
addq.w #8,%sp
move.l %d0,%d2
move.l (8,%fp),%d0
addq.l #3,%d0
move.l %d0,-(%sp)
move.l (8,%fp),%d0
addq.l #2,%d0
move.l %d0,-(%sp)
move.l (8,%fp),%d0
addq.l #1,%d0
move.l %d0,-(%sp)
move.l (8,%fp),-(%sp)
bsr.w FOUR
lea (0x10,%sp),%sp
add.l %d0,%d2
move.l %d2,(-4,%fp)
move.l %d2,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
pea (4).w
bsr.w DEEP
addq.w #4,%sp
move.l (0x14,%a5),%d1
add.l %d0,%d1
move.l %d1,(0x14,%a5)
tst.l (0x10,%a5)
bne.s 1f
moveq #1,%d0
move.l %d0,(0x10,%a5)
pea (%a5)
jsr (FAULT_$THROW).l
1:
movem.l (-0x30,%fp),%d2-%d7/%a2-%a5
unlk %fp
rts
.globl ABNORMAL_LOOPS_$RUN
ABNORMAL_LOOPS_$RUN:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
clr.l (0x14,%a5)
subq.l #2,%sp
move.w #5,-(%sp)
bsr.w LATER
addq.w #4,%sp
pea (0xc8).w
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.l #0x20003,-(%sp)
bsr.w BOTH
addq.w #4,%sp
pea (0x12c).w
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
pea (1).w
bsr.w HELD
addq.w #4,%sp
pea (0x190).w
jsr (EXEC_$LOGV_L).l
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.ABNORMAL_LOOPS","aw",@nobits
.balign 4
.Ldata:
.space 24
