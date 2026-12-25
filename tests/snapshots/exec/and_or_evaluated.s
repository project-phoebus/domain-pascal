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
.globl AND_OR_EVALUATED_$RUN
AND_OR_EVALUATED_$RUN:
link.w %fp,#-8
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
move.b (8,%fp),%d2
clr.w (%a5)
clr.b (-2,%fp)
move.b %d2,%d3
subq.l #2,%sp
move.w #1,-(%sp)
bsr.w YES
addq.w #4,%sp
and.b %d0,%d3
bpl.s 1f
st (-2,%fp)
1:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.s NOTE
addq.w #4,%sp
clr.b (-2,%fp)
move.b %d2,%d3
subq.l #2,%sp
clr.w -(%sp)
bsr.w YES
addq.w #4,%sp
not.b %d0
and.b %d0,%d3
bpl.s 2f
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
move.b %d2,%d3
subq.l #2,%sp
move.w #1,-(%sp)
bsr.w YES
addq.w #4,%sp
and.b %d0,%d3
bmi.s 4f
st (-2,%fp)
4:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.w NOTE
addq.w #4,%sp
move.b %d2,(2,%a5)
clr.b (-2,%fp)
subq.l #2,%sp
move.w #1,-(%sp)
bsr.w YES
addq.w #4,%sp
and.b (2,%a5),%d0
bpl.s 5f
st (-2,%fp)
5:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.w NOTE
addq.w #4,%sp
move.b %d2,(2,%a5)
clr.b (-2,%fp)
bsr.w SPOIL
and.b (2,%a5),%d0
bpl.s 6f
st (-2,%fp)
6:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.w NOTE
addq.w #4,%sp
move.b %d2,%d0
clr.b (-2,%fp)
bra.s 8f
.balignw 4,0x2048
7:
st (-2,%fp)
clr.b %d0
8:
move.b %d0,%d3
subq.l #2,%sp
move.w #1,-(%sp)
bsr.w YES
addq.w #4,%sp
and.b %d0,%d3
bmi.s 7b
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.w NOTE
addq.w #4,%sp
clr.b (-2,%fp)
tst.b %d2
bpl.s 10f
bsr.w NUM
cmpi.w #3,%d0
sge %d3
tst.b %d3
bpl.s 10f
st (-2,%fp)
10:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.w NOTE
addq.w #4,%sp
clr.b (-2,%fp)
tst.b %d2
bmi.s 12f
bsr.w NUM
cmpi.w #3,%d0
sgt %d3
tst.b %d3
bpl.s 11f
12:
st (-2,%fp)
11:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.w NOTE
addq.w #4,%sp
clr.b (-2,%fp)
tst.b %d2
bpl.s 14f
bsr.w NUM
cmpi.w #3,%d0
seq %d3
tst.b %d3
bmi.s 13f
14:
st (-2,%fp)
13:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.w NOTE
addq.w #4,%sp
clr.b (-2,%fp)
tst.b %d2
bpl.s 17f
bsr.w NUM
cmpi.w #3,%d0
sge %d3
tst.b %d3
bmi.s 16f
17:
subq.l #2,%sp
clr.w -(%sp)
bsr.w YES
addq.w #4,%sp
tst.b %d0
bpl.s 15f
16:
st (-2,%fp)
15:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.w NOTE
addq.w #4,%sp
clr.b (-2,%fp)
subq.l #2,%sp
move.b %d2,-(%sp)
bsr.w SAME
addq.w #4,%sp
move.b %d0,(-6,%fp)
bsr.w NUM
cmpi.w #3,%d0
sge %d0
and.b (-6,%fp),%d0
bpl.s 18f
st (-2,%fp)
18:
subq.l #2,%sp
move.b (-2,%fp),-(%sp)
bsr.w NOTE
addq.w #4,%sp
clr.b (-2,%fp)
subq.l #2,%sp
move.b %d2,-(%sp)
bsr.w SAME
addq.w #4,%sp
move.b %d0,(-6,%fp)
subq.l #2,%sp
move.w #1,-(%sp)
bsr.w YES
addq.w #4,%sp
and.b (-6,%fp),%d0
bpl.s 19f
st (-2,%fp)
19:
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
movem.l (-0x14,%fp),%d2-%d3/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.AND_OR_EVALUATED","aw",@nobits
.balign 4
.Ldata:
.space 4
