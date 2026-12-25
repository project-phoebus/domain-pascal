.text
.globl ISODD
ISODD:
link.w %fp,#-0xc
movem.l %d2-%d6,-(%sp)
move.w (8,%fp),%d0
move.w %d0,%d1
move.w %d1,%d2
add.w %d2,%d2
add.w %d2,%d1
move.w %d1,%d2
add.w %d0,%d2
move.w %d2,%d3
move.w %d2,%d4
muls.w %d1,%d3
move.w %d4,%d5
sub.w %d0,%d3
neg.w %d4
lsl.w #3,%d5
add.w %d5,%d4
add.w %d3,%d4
btst #0,%d0
sne %d0
move.w %d1,%d5
move.w %d2,%d6
ext.l %d5
ext.l %d6
add.l %d6,%d5
move.w %d3,%d6
ext.l %d6
add.l %d6,%d5
move.w %d4,%d6
ext.l %d6
add.l %d6,%d5
cmpi.l #0x3039,%d5
bne.s 1f
clr.b %d0
1:
movem.l (-0x20,%fp),%d2-%d6
unlk %fp
rts
SMALL:
link.w %fp,#-0xc
movem.l %d2-%d4,-(%sp)
move.w (8,%fp),%d2
clr.w %d3
cmpi.w #2,%d2
sgt %d4
subq.l #2,%sp
move.w %d2,-(%sp)
bsr.s ISODD
addq.w #4,%sp
and.b %d4,%d0
bpl.s 1f
addq.w #1,%d3
1:
subq.l #2,%sp
move.w %d2,-(%sp)
bsr.w ISODD
addq.w #4,%sp
not.b %d0
or.b %d4,%d0
bpl.s 2f
addq.w #2,%d3
2:
tst.b %d4
bmi.s 3f
addq.w #4,%d3
3:
subq.l #2,%sp
move.w %d2,%d0
addq.w #1,%d0
move.w %d0,-(%sp)
bsr.w ISODD
addq.w #4,%sp
not.b %d0
and.b %d4,%d0
bpl.s 4f
addq.w #4,%d3
4:
move.w %d3,%d0
movem.l (-0x18,%fp),%d2-%d4
unlk %fp
rts
PARAM:
link.w %fp,#-8
movem.l %d2-%d4,-(%sp)
move.b (8,%fp),%d2
move.w (0xa,%fp),%d3
clr.w %d4
subq.l #2,%sp
move.w %d3,-(%sp)
bsr.w ISODD
addq.w #4,%sp
and.b %d2,%d0
bpl.s 1f
addq.w #1,%d4
1:
subq.l #2,%sp
move.w %d3,%d0
addq.w #1,%d0
move.w %d0,-(%sp)
bsr.w ISODD
addq.w #4,%sp
or.b %d2,%d0
bpl.s 2f
addq.w #2,%d4
2:
move.w %d4,%d0
movem.l (-0x14,%fp),%d2-%d4
unlk %fp
rts
MANY:
link.w %fp,#-0x18
movem.l %d2-%d7,-(%sp)
move.w (8,%fp),%d2
clr.w %d3
cmpi.w #2,%d2
sgt %d0
move.b %d0,(-6,%fp)
tst.w %d2
sgt %d0
move.b %d0,(-8,%fp)
cmpi.w #1,%d2
sgt %d4
cmpi.w #2,%d2
slt %d0
move.b %d0,(-0xc,%fp)
cmpi.w #3,%d2
seq %d5
cmpi.w #3,%d2
sne %d0
move.b %d0,(-0x10,%fp)
cmpi.w #1,%d2
sge %d0
move.b %d0,(-0x12,%fp)
cmpi.w #1,%d2
sle %d6
subq.l #2,%sp
move.w %d2,-(%sp)
bsr.w ISODD
addq.w #4,%sp
and.b (-6,%fp),%d0
bpl.s 1f
addq.w #1,%d3
1:
subq.l #2,%sp
move.w %d2,-(%sp)
bsr.w ISODD
addq.w #4,%sp
and.b (-8,%fp),%d0
bpl.s 2f
addq.w #2,%d3
2:
subq.l #2,%sp
move.w %d2,-(%sp)
bsr.w ISODD
addq.w #4,%sp
not.b %d0
and.b %d4,%d0
bpl.s 3f
addi.w #0x64,%d3
3:
subq.l #2,%sp
move.w %d2,-(%sp)
bsr.w ISODD
addq.w #4,%sp
and.b (-0xc,%fp),%d0
bpl.s 4f
addq.w #4,%d3
4:
subq.l #2,%sp
move.w %d2,-(%sp)
bsr.w ISODD
addq.w #4,%sp
and.b %d5,%d0
bpl.s 5f
addq.w #8,%d3
5:
subq.l #2,%sp
move.w %d2,%d0
addq.w #1,%d0
move.w %d0,-(%sp)
bsr.w ISODD
addq.w #4,%sp
and.b (-0x10,%fp),%d0
bpl.s 6f
addi.w #0x64,%d3
6:
move.b (-0x12,%fp),%d0
and.b %d6,%d0
bpl.s 7f
addi.w #0,%d3
7:
move.b (-6,%fp),%d7
and.b (-8,%fp),%d7
subq.l #2,%sp
and.b %d4,%d7
move.w %d2,-(%sp)
and.b %d5,%d7
bsr.w ISODD
addq.w #4,%sp
and.b %d0,%d7
bpl.s 8f
addq.w #2,%d3
8:
move.b (-0xc,%fp),%d4
subq.l #2,%sp
and.b (-0x10,%fp),%d4
move.w %d2,-(%sp)
and.b %d6,%d4
bsr.w ISODD
addq.w #4,%sp
and.b %d0,%d4
bpl.s 9f
addi.w #0,%d3
9:
move.w %d3,%d0
movem.l (-0x30,%fp),%d2-%d7
unlk %fp
rts
LOOP:
link.w %fp,#-0xc
movem.l %d2-%d4,-(%sp)
move.w (8,%fp),%d2
clr.w %d3
cmpi.w #1,%d2
sgt %d4
bra.s 2f
.balignw 4,0x2048
1:
addq.w #1,%d3
cmpi.w #2,%d3
slt %d4
2:
subq.l #2,%sp
move.w %d2,-(%sp)
bsr.w ISODD
addq.w #4,%sp
and.b %d4,%d0
bmi.s 1b
move.w %d3,%d0
movem.l (-0x18,%fp),%d2-%d4
unlk %fp
rts
.globl AND_OR_HELD_$RUN
AND_OR_HELD_$RUN:
link.w %fp,#-4
move.l %d2,-(%sp)
move.w (8,%fp),%d2
subq.l #2,%sp
move.w %d2,-(%sp)
bsr.w SMALL
addq.w #4,%sp
move.w %d0,(-2,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
move.w %d2,-(%sp)
cmpi.w #2,%d2
sgt %d0
move.b %d0,-(%sp)
bsr.w PARAM
addq.w #4,%sp
move.w %d0,(-2,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
subq.l #2,%sp
move.w %d2,-(%sp)
bsr.w MANY
addq.w #4,%sp
move.w %d0,(-2,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
subq.l #2,%sp
move.w %d2,-(%sp)
bsr.w LOOP
addq.w #4,%sp
move.w %d0,(-2,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
move.l (-8,%fp),%d2
unlk %fp
rts
.balignw 4,0x2048
