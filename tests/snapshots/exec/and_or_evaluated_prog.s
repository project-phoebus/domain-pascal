.text
.globl YES
YES:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
addq.w #1,(%a5)
tst.w %d0
sgt %d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl SAME
SAME:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
move.b (8,%fp),%d0
addq.w #1,(%a5)
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl NUM
NUM:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
addq.w #1,(%a5)
moveq #3,%d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl SPOIL
SPOIL:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
addq.w #1,(%a5)
clr.b (2,%a5)
st %d0
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl NOTE
NOTE:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.b (8,%fp),%d0
bpl.s 1f
moveq #0x64,%d0
add.w %d0,(%a5)
1:
pea (%a5)
jsr (EXEC_$LOG_W).l
clr.w (%a5)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl AND_OR_EVALUATED_PROG_$RUN
AND_OR_EVALUATED_PROG_$RUN:
link.w %fp,#-4
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
move.b (8,%fp),%d2
clr.w (%a5)
clr.b (-2,%fp)
tst.b %d2
bpl.s 1f
subq.l #2,%sp
move.w #1,-(%sp)
bsr.w YES
addq.w #4,%sp
tst.b %d0
bpl.s 1f
st (-2,%fp)
1:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.s NOTE
addq.w #4,%sp
clr.b (-2,%fp)
tst.b %d2
bpl.s 2f
subq.l #2,%sp
clr.w -(%sp)
bsr.w YES
addq.w #4,%sp
tst.b %d0
bmi.s 2f
st (-2,%fp)
2:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.w NOTE
addq.w #4,%sp
clr.b (-2,%fp)
move.b %d2,%d3
subq.l #2,%sp
clr.w -(%sp)
bsr.w YES
addq.w #4,%sp
or.b %d0,%d3
bpl.s 3f
st (-2,%fp)
3:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.w NOTE
addq.w #4,%sp
clr.b (-2,%fp)
tst.b %d2
bpl.s 5f
subq.l #2,%sp
move.w #1,-(%sp)
bsr.w YES
addq.w #4,%sp
tst.b %d0
bmi.s 4f
5:
st (-2,%fp)
4:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.w NOTE
addq.w #4,%sp
move.b %d2,(2,%a5)
clr.b (-2,%fp)
tst.b %d2
bpl.s 6f
subq.l #2,%sp
move.w #1,-(%sp)
bsr.w YES
addq.w #4,%sp
tst.b %d0
bpl.s 6f
st (-2,%fp)
6:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.w NOTE
addq.w #4,%sp
move.b %d2,(2,%a5)
clr.b (-2,%fp)
tst.b %d2
bpl.s 7f
bsr.w SPOIL
tst.b %d0
bpl.s 7f
st (-2,%fp)
7:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.w NOTE
addq.w #4,%sp
move.b %d2,%d0
clr.b (-2,%fp)
bra.s 9f
.balignw 4,0x2048
8:
st (-2,%fp)
clr.b %d0
9:
tst.b %d0
bpl.s 11f
subq.l #2,%sp
move.w #1,-(%sp)
bsr.w YES
addq.w #4,%sp
tst.b %d0
bmi.s 8b
11:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.w NOTE
addq.w #4,%sp
clr.b (-2,%fp)
tst.b %d2
bpl.s 12f
bsr.w NUM
cmpi.w #3,%d0
sge %d3
tst.b %d3
bpl.s 12f
st (-2,%fp)
12:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.w NOTE
addq.w #4,%sp
clr.b (-2,%fp)
tst.b %d2
bmi.s 14f
bsr.w NUM
cmpi.w #3,%d0
sgt %d3
tst.b %d3
bpl.s 13f
14:
st (-2,%fp)
13:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.w NOTE
addq.w #4,%sp
clr.b (-2,%fp)
tst.b %d2
bpl.s 16f
bsr.w NUM
cmpi.w #3,%d0
seq %d3
tst.b %d3
bmi.s 15f
16:
st (-2,%fp)
15:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.w NOTE
addq.w #4,%sp
clr.b (-2,%fp)
tst.b %d2
bpl.s 19f
bsr.w NUM
cmpi.w #3,%d0
sge %d3
tst.b %d3
bmi.s 18f
19:
subq.l #2,%sp
clr.w -(%sp)
bsr.w YES
addq.w #4,%sp
tst.b %d0
bpl.s 17f
18:
st (-2,%fp)
17:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.w NOTE
addq.w #4,%sp
clr.b (-2,%fp)
subq.l #2,%sp
move.b %d2,-(%sp)
bsr.w SAME
addq.w #4,%sp
tst.b %d0
bpl.s 20f
bsr.w NUM
cmpi.w #3,%d0
sge %d3
tst.b %d3
bpl.s 20f
st (-2,%fp)
20:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.w NOTE
addq.w #4,%sp
clr.b (-2,%fp)
subq.l #2,%sp
move.b %d2,-(%sp)
bsr.w SAME
addq.w #4,%sp
tst.b %d0
bpl.s 21f
subq.l #2,%sp
move.w #1,-(%sp)
bsr.w YES
addq.w #4,%sp
tst.b %d0
bpl.s 21f
st (-2,%fp)
21:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.w NOTE
addq.w #4,%sp
move.b %d2,%d3
bsr.w NUM
cmpi.w #3,%d0
sge %d0
and.b %d0,%d3
move.b %d3,(-2,%fp)
subq.l #2,%sp
move.b %d3,-(%sp)
bsr.w NOTE
addq.w #4,%sp
move.b %d2,%d3
subq.l #2,%sp
move.w #1,-(%sp)
bsr.w YES
addq.w #4,%sp
and.b %d0,%d3
move.b %d3,(-2,%fp)
subq.l #2,%sp
move.b %d3,-(%sp)
bsr.w NOTE
movem.l (-0x10,%fp),%d2-%d3/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.AND_OR_EVALUATED_PROG","aw",@nobits
.balign 4
.Ldata:
.space 4
