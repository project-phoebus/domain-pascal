.text
.globl IS_ONE
IS_ONE:
link.w %fp,#-4
movea.l (8,%fp),%a0
move.w (%a0),%d0
cmpi.w #1,%d0
seq %d0
unlk %fp
rts
.globl SAME
SAME:
link.w %fp,#-4
movea.l (8,%fp),%a0
move.w (%a0),%d0
unlk %fp
rts
.globl BIT
BIT:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
moveq #1,%d0
move.w (8,%fp),%d1
lsl.w %d1,%d0
add.w %d0,(%a5)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl TRY
TRY:
link.w %fp,#-8
movem.l %d2-%d7/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w (8,%fp),%d0
move.w (0xa,%fp),%d2
move.w (0xc,%fp),%d3
move.w %d0,%d4
cmpi.w #1,%d4
seq %d5
cmpi.w #1,%d2
seq %d6
cmpi.w #1,%d3
seq %d7
clr.w (%a5)
cmpi.w #1,%d3
bne.s 1f
cmpi.w #1,%d4
bne.s 1f
cmpi.w #1,%d2
bne.s 1f
subq.l #2,%sp
clr.w -(%sp)
bsr.s BIT
addq.w #4,%sp
1:
cmpi.w #1,%d3
beq.s 4f
cmpi.w #1,%d4
beq.s 4f
cmpi.w #1,%d2
bne.s 2f
4:
subq.l #2,%sp
move.w #1,-(%sp)
bsr.w BIT
addq.w #4,%sp
2:
cmpi.w #1,%d4
seq %d0
cmpi.w #1,%d2
seq %d1
and.b %d1,%d0
bmi.s 5f
subq.l #2,%sp
move.w #2,-(%sp)
bsr.w BIT
addq.w #4,%sp
5:
move.w %d4,(8,%fp)
pea (8,%fp)
bsr.w SAME
addq.w #4,%sp
cmpi.w #1,%d0
seq %d0
cmpi.w #1,%d2
seq %d1
or.b %d1,%d0
bmi.s 6f
subq.l #2,%sp
move.w #3,-(%sp)
bsr.w BIT
addq.w #4,%sp
6:
move.b %d5,%d0
not.b %d0
and.b %d6,%d0
bpl.s 7f
subq.l #2,%sp
move.w #4,-(%sp)
bsr.w BIT
addq.w #4,%sp
7:
move.w %d4,(8,%fp)
pea (8,%fp)
bsr.w IS_ONE
addq.w #4,%sp
and.b %d7,%d0
bpl.s 8f
subq.l #2,%sp
move.w #5,-(%sp)
bsr.w BIT
addq.w #4,%sp
8:
cmpi.w #1,%d4
seq %d0
or.b %d6,%d0
bpl.s 9f
cmpi.w #1,%d3
bne.s 9f
subq.l #2,%sp
move.w #6,-(%sp)
bsr.w BIT
addq.w #4,%sp
9:
cmpi.w #1,%d4
beq.s 11f
cmpi.w #1,%d2
seq %d0
and.b %d7,%d0
bmi.s 11f
cmpi.w #5,%d3
bne.s 10f
11:
subq.l #2,%sp
move.w #7,-(%sp)
bsr.w BIT
addq.w #4,%sp
10:
cmpi.w #1,%d3
bne.s 12f
cmpi.w #1,%d4
beq.s 13f
cmpi.w #1,%d2
bne.s 12f
13:
subq.l #2,%sp
move.w #8,-(%sp)
bsr.w BIT
addq.w #4,%sp
12:
cmpi.w #1,%d4
seq %d0
cmpi.w #1,%d2
seq %d1
and.b %d1,%d0
bmi.s 15f
cmpi.w #1,%d2
bne.s 14f
cmpi.w #1,%d3
bne.s 14f
15:
subq.l #2,%sp
move.w #9,-(%sp)
bsr.w BIT
addq.w #4,%sp
14:
move.b %d5,%d0
or.b %d6,%d0
bmi.s 16f
cmpi.w #1,%d3
bne.s 17f
pea (0xa,%fp)
bsr.w SAME
addq.w #4,%sp
cmpi.w #1,%d0
seq %d3
tst.b %d3
bmi.s 16f
17:
subq.l #2,%sp
move.w #0xa,-(%sp)
bsr.w BIT
addq.w #4,%sp
16:
move.w %d4,(8,%fp)
pea (8,%fp)
bsr.w SAME
addq.w #4,%sp
cmpi.w #1,%d0
seq %d3
tst.b %d3
bpl.s 20f
cmpi.w #1,%d2
bne.s 20f
subq.l #2,%sp
move.w #0xb,-(%sp)
bra.s 21f
.balignw 4,0x2048
19:
moveq #1,%d4
subq.l #2,%sp
move.w #0xc,-(%sp)
21:
bsr.w BIT
addq.w #4,%sp
20:
cmpi.w #1,%d4
seq %d0
move.b %d7,%d1
not.b %d1
or.b %d1,%d0
bpl.s 19b
subq.l #2,%sp
move.w (%a5),-(%sp)
jsr (EXEC_$LOGV_W).l
movem.l (-0x24,%fp),%d2-%d7/%a5
unlk %fp
rts
.globl AND_OR_REV8_7_127_$RUN
AND_OR_REV8_7_127_$RUN:
link.w %fp,#0
subq.l #2,%sp
clr.l -(%sp)
clr.w -(%sp)
bsr.w TRY
addq.w #8,%sp
subq.l #2,%sp
pea (1).w
clr.w -(%sp)
bsr.w TRY
addq.w #8,%sp
subq.l #2,%sp
move.l #0x10000,-(%sp)
clr.w -(%sp)
bsr.w TRY
addq.w #8,%sp
subq.l #2,%sp
move.l #0x10001,-(%sp)
clr.w -(%sp)
bsr.w TRY
addq.w #8,%sp
subq.l #2,%sp
clr.l -(%sp)
move.w #1,-(%sp)
bsr.w TRY
addq.w #8,%sp
subq.l #2,%sp
pea (1).w
move.w #1,-(%sp)
bsr.w TRY
addq.w #8,%sp
subq.l #2,%sp
move.l #0x10000,-(%sp)
move.w #1,-(%sp)
bsr.w TRY
addq.w #8,%sp
subq.l #2,%sp
move.l #0x10001,-(%sp)
move.w #1,-(%sp)
bsr.w TRY
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.AND_OR_REV8_7_127","aw",@nobits
.balign 4
.Ldata:
.space 4
