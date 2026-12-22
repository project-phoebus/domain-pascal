.text
.globl CONDS
CONDS:
link.w %fp,#0
movem.l %a2-%a3,-(%sp)
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
movea.l (0x10,%fp),%a2
movea.l (0x14,%fp),%a3
clr.w (%a3)
cmpi.w #1,(%a0)
beq.s 2f
cmpi.w #1,(%a1)
seq %d0
cmpi.w #1,(%a2)
seq %d1
or.b %d1,%d0
bpl.s 1f
2:
addq.w #1,(%a3)
1:
cmpi.w #1,(%a0)
bne.s 3f
cmpi.w #1,(%a1)
seq %d0
cmpi.w #1,(%a2)
seq %d1
and.b %d1,%d0
bpl.s 3f
addq.w #2,(%a3)
3:
cmpi.w #1,(%a0)
bne.s 4f
cmpi.w #1,(%a1)
beq.s 5f
cmpi.w #1,(%a2)
bne.s 4f
5:
addq.w #4,(%a3)
4:
cmpi.w #1,(%a0)
beq.s 7f
cmpi.w #1,(%a1)
bne.s 6f
cmpi.w #1,(%a2)
bne.s 6f
7:
addq.w #8,(%a3)
6:
movem.l (-8,%fp),%a2-%a3
unlk %fp
rts
.globl CLM_$RUN
CLM_$RUN:
link.w %fp,#-0x1c
movem.l %d2-%d7,-(%sp)
clr.l %d2
move.w #1,(-0x16,%fp)
clr.w %d3
.balignw 4,0x2048
2:
move.w #1,(-0x18,%fp)
clr.w %d4
.balignw 4,0x2048
5:
moveq #1,%d5
clr.w %d6
.balignw 4,0x2048
8:
move.w %d3,(-6,%fp)
move.w %d4,(-8,%fp)
move.w %d6,(-0xa,%fp)
pea (-0xc,%fp)
pea (-0xa,%fp)
pea (-8,%fp)
pea (-6,%fp)
bsr.w CONDS
lea (0x10,%sp),%sp
clr.w %d1
move.w %d3,%d0
move.w %d4,%d7
ext.l %d0
ext.l %d7
add.l %d7,%d0
move.w %d6,%d7
ext.l %d7
add.l %d7,%d0
tst.l %d0
ble.s 10f
addq.w #1,%d1
10:
move.w %d3,%d0
move.w %d4,%d7
ext.l %d0
ext.l %d7
add.l %d7,%d0
move.w %d6,%d7
ext.l %d7
add.l %d7,%d0
cmpi.l #3,%d0
bne.s 11f
addq.w #2,%d1
11:
move.w %d4,%d0
move.w %d6,%d7
ext.l %d0
ext.l %d7
subq.l #2,%sp
add.l %d7,%d0
move.w %d3,-(%sp)
move.l %d0,-(%sp)
jsr (M$MIS$LLW).l
addq.w #8,%sp
tst.l %d0
ble.s 12f
addq.w #4,%d1
12:
move.w %d3,%d0
move.w %d4,%d7
ext.l %d0
muls.w %d6,%d7
add.l %d7,%d0
tst.l %d0
ble.s 13f
addq.w #8,%d1
13:
cmp.w (-0xc,%fp),%d1
beq.s 14f
addq.l #1,%d2
14:
addq.w #1,%d6
dbf %d5,8b
addq.w #1,%d4
subq.w #1,(-0x18,%fp)
bcc.w 5b
addq.w #1,%d3
subq.w #1,(-0x16,%fp)
bcc.w 2b
move.l %d2,%d0
movem.l (-0x34,%fp),%d2-%d7
unlk %fp
rts
.balignw 4,0x2048
