.text
.globl FAULT_PATH
FAULT_PATH:
link.w %fp,#-0xc
movem.l %d2-%d7/%a2-%a4,-(%sp)
pea (-4,%fp)
jsr (CLEAN).l
addq.w #4,%sp
tst.l %d0
beq.s 1f
movea.l (8,%fp),%a0
tst.w (%a0)
bne.s 2f
1:
st (-6,%fp)
clr.w (-8,%fp)
pea (-0xa,%fp)
jsr (WORK).l
addq.w #4,%sp
move.w (-0xa,%fp),%d0
cmpi.w #3,%d0
bne.s 3f
clr.b (-6,%fp)
move.w %d0,(-8,%fp)
pea (-0xa,%fp)
jsr (WORK).l
addq.w #4,%sp
move.w (-0xa,%fp),%d0
3:
tst.w %d0
beq.s 5f
2:
tst.b (-6,%fp)
bmi.s 5f
tst.w (-8,%fp)
beq.s 5f
subq.l #2,%sp
move.w (-8,%fp),-(%sp)
jsr (TELL).l
5:
movem.l (-0x30,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
.globl LATE
LATE:
link.w %fp,#-8
movem.l %d2-%d7/%a2-%a4,-(%sp)
pea (-4,%fp)
jsr (CLEAN).l
addq.w #4,%sp
tst.l %d0
bne.s 1f
subq.l #2,%sp
move.w #1,-(%sp)
jsr (TELL).l
addq.w #4,%sp
clr.l (-8,%fp)
cmpi.l #2,(-4,%fp)
bne.s 2f
move.l (-4,%fp),(-8,%fp)
2:
subq.l #2,%sp
move.w #2,-(%sp)
jsr (TELL).l
1:
move.l (-8,%fp),%d0
movem.l (-0x2c,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
.globl OPENED
OPENED:
link.w %fp,#-8
movem.l %d2-%d7/%a2-%a4,-(%sp)
clr.l (-8,%fp)
pea (-4,%fp)
jsr (CLEAN).l
addq.w #4,%sp
tst.l %d0
bne.s 1f
subq.l #2,%sp
move.w #1,-(%sp)
jsr (TELL).l
addq.w #4,%sp
move.l (-4,%fp),(-8,%fp)
subq.l #2,%sp
move.w #2,-(%sp)
jsr (TELL).l
1:
movea.l (-8,%fp),%a0
movem.l (-0x2c,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
.balignw 4,0x2048
