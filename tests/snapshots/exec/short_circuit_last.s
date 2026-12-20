.text
BIT:
link.w %fp,#-8
move.w (8,%fp),%d0
move.w (0xa,%fp),%d1
ext.l %d0
lsr.l %d1,%d0
btst #0,%d0
sne %d1
move.b %d1,%d0
unlk %fp
rts
ASKED:
link.w %fp,#-8
move.b (8,%fp),%d0
addq.l #1,(%a5)
unlk %fp
rts
.globl SCL_$AND_OR
SCL_$AND_OR:
link.w %fp,#-0x18
movem.l %d2-%d6,-(%sp)
clr.l %d2
moveq #0xf,%d3
clr.w %d4
.balignw 4,0x2048
2:
move.w #3,-(%sp)
move.w %d4,-(%sp)
bsr.s BIT
addq.w #4,%sp
move.b %d0,%d5
move.w #2,-(%sp)
move.w %d4,-(%sp)
bsr.s BIT
addq.w #4,%sp
move.b %d0,%d6
move.w #1,-(%sp)
move.w %d4,-(%sp)
bsr.s BIT
addq.w #4,%sp
tst.b %d5
bpl.s 7f
tst.b %d6
bpl.s 7f
tst.w %d4
bmi.s 5f
7:
move.b %d0,%d1
bra.s 6f
5:
st %d1
6:
move.l %d2,%d0
add.l %d0,%d0
move.l %d0,%d2
tst.b %d1
bpl.s 8f
addq.l #1,%d2
8:
addq.w #1,%d4
dbf %d3,2b
move.l %d2,%d0
movem.l (-0x2c,%fp),%d2-%d6
unlk %fp
rts
.globl SCL_$OR_AND
SCL_$OR_AND:
link.w %fp,#-0x10
movem.l %d2-%d4,-(%sp)
clr.l %d2
moveq #0xf,%d3
clr.w %d4
.balignw 4,0x2048
2:
move.w #2,-(%sp)
move.w %d4,-(%sp)
bsr.w BIT
addq.w #4,%sp
tst.b %d0
bmi.s 7f
cmpi.w #0x63,%d4
bne.s 4f
7:
moveq #3,%d0
and.w %d4,%d0
sne %d0
bra.s 6f
4:
clr.b %d0
6:
move.b %d0,%d1
move.l %d2,%d0
add.l %d0,%d0
move.l %d0,%d2
tst.b %d1
bpl.s 8f
addq.l #1,%d2
8:
addq.w #1,%d4
dbf %d3,2b
move.l %d2,%d0
movem.l (-0x1c,%fp),%d2-%d4
unlk %fp
rts
.globl SCL_$NOTS
SCL_$NOTS:
link.w %fp,#-0x14
movem.l %d2-%d5,-(%sp)
clr.l %d0
moveq #0xf,%d1
clr.w %d2
.balignw 4,0x2048
2:
cmpi.w #4,%d2
sgt %d3
moveq #7,%d4
and.w %d2,%d4
cmpi.w #4,%d4
sgt %d4
move.b %d4,%d5
tst.b %d3
bpl.s 5f
tst.b %d5
bmi.s 8f
cmpi.w #8,%d2
slt %d3
bra.s 9f
8:
st %d3
9:
not.b %d3
bra.s 6f
5:
st %d3
6:
move.l %d0,%d4
add.l %d4,%d4
move.l %d4,%d0
tst.b %d3
bpl.s 10f
addq.l #1,%d0
10:
addq.w #1,%d2
dbf %d1,2b
movem.l (-0x24,%fp),%d2-%d5
unlk %fp
rts
.globl SCL_$CALLS
SCL_$CALLS:
link.w %fp,#-0x10
movem.l %d2-%d4/%a5,-(%sp)
lea (.Ldata).l,%a5
clr.l %d2
clr.l (%a5)
moveq #0xf,%d3
clr.w %d4
.balignw 4,0x2048
2:
subq.l #2,%sp
move.w #2,-(%sp)
move.w %d4,-(%sp)
bsr.w BIT
addq.w #4,%sp
move.b %d0,-(%sp)
bsr.w ASKED
addq.w #4,%sp
tst.b %d0
bpl.s 4f
moveq #3,%d0
subq.l #2,%sp
and.w %d4,%d0
cmpi.w #1,%d0
seq %d0
move.b %d0,-(%sp)
bsr.w ASKED
addq.w #4,%sp
tst.b %d0
bmi.s 5f
moveq #3,%d0
subq.l #2,%sp
and.w %d4,%d0
cmpi.w #1,%d0
sgt %d0
move.b %d0,-(%sp)
bsr.w ASKED
addq.w #4,%sp
bra.s 6f
4:
clr.b %d0
bra.s 6f
5:
st %d0
6:
move.l %d2,%d1
add.l %d1,%d1
move.l %d1,%d2
tst.b %d0
bpl.s 7f
addq.l #1,%d2
7:
addq.w #1,%d4
dbf %d3,2b
cmpi.l #0x1e,(%a5)
beq.s 8f
move.l (%a5),%d2
neg.l %d2
8:
move.l %d2,%d0
movem.l (-0x20,%fp),%d2-%d4/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.SHORT_CIRCUIT_LAST","aw",@nobits
.balign 4
.Ldata:
.space 4
