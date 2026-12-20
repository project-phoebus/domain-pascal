.text
.globl MIX
MIX:
link.w %fp,#-0x24
movem.l %d2-%d7/%a2-%a4,-(%sp)
move.l (0xc,%fp),%d0
move.l %d0,(-0x20,%fp)
move.w #0x7fff,%d0
and.w (0x10,%fp),%d0
cmpi.w #5,%d0
seq %d0
move.b %d0,(-0xa,%fp)
move.l (8,%fp),(-0x14,%fp)
move.l (-0x20,%fp),%d0
move.l %d0,(-0x18,%fp)
move.w (0x10,%fp),%d0
move.l %d0,(-0x24,%fp)
subq.w #1,(-0x22,%fp)
bmi.w 1f
move.w #1,(-6,%fp)
.balignw 4,0x2048
2:
move.l (-0x14,%fp),%d0
cmp.l (-0x18,%fp),%d0
slt %d0
move.b (-0xa,%fp),%d1
not.b %d1
and.b %d1,%d0
move.b %d0,(-0xc,%fp)
move.w (0x10,%fp),%d0
sub.w (-6,%fp),%d0
move.w %d0,(-8,%fp)
jsr (EXEC_$NOSAVE).l
move.l (-0x14,%fp),%d0
lsr.b #1,%d0
bcc.s 4f
addq.l #3,(-0x18,%fp)
bra.s 5f
4:
move.l (-0x14,%fp),%d0
sub.l %d0,(-0x18,%fp)
5:
tst.l (-0x18,%fp)
sgt %d0
or.b (-0xc,%fp),%d0
move.b %d0,(-0xe,%fp)
jsr (EXEC_$NOSAVE).l
move.b (-0xa,%fp),%d0
and.b (-0xe,%fp),%d0
bpl.s 6f
move.w (-8,%fp),%d0
ext.l %d0
add.l %d0,(-0x14,%fp)
6:
move.b (-0xc,%fp),%d0
move.w (-8,%fp),%d1
lsr.b #1,%d1
scs %d1
or.b %d1,%d0
bpl.s 7f
subq.l #1,(-0x14,%fp)
7:
jsr (EXEC_$NOSAVE).l
move.b (-0xe,%fp),%d0
cmp.b (-0xa,%fp),%d0
beq.s 8f
move.l (-0x18,%fp),%d0
add.l %d0,(-0x14,%fp)
8:
move.w (-8,%fp),%d0
move.l (-0x20,%fp),%d1
ext.l %d0
sub.l %d0,%d1
movem.l %d1,(-0x20,%fp)
bpl.s 9f
addq.l #1,(-0x14,%fp)
9:
jsr (EXEC_$NOSAVE).l
move.l (-0x20,%fp),%d0
cmpi.l #-9,%d0
bge.s 10f
subq.l #1,(-0x18,%fp)
10:
addq.w #1,(-6,%fp)
subq.w #1,(-0x22,%fp)
bcc.w 2b
1:
tst.b (-0xa,%fp)
bpl.s 11f
move.l (-0x14,%fp),%d0
sub.l (-0x18,%fp),%d0
bra.s 12f
11:
move.l (-0x14,%fp),%d0
add.l (-0x18,%fp),%d0
12:
movem.l (-0x48,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
.globl SF_$RUN
SF_$RUN:
link.w %fp,#-4
subq.l #2,%sp
move.w #5,-(%sp)
pea (2).w
pea (1).w
bsr.w MIX
lea (0xc,%sp),%sp
move.l %d0,(-4,%fp)
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
subq.l #2,%sp
move.w #4,-(%sp)
pea (3).w
pea (0xa).w
bsr.w MIX
lea (0xc,%sp),%sp
move.l %d0,(-4,%fp)
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
subq.l #2,%sp
move.w #9,-(%sp)
pea (0xc).w
pea (-7).w
bsr.w MIX
lea (0xc,%sp),%sp
move.l %d0,(-4,%fp)
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
unlk %fp
rts
.balignw 4,0x2048
