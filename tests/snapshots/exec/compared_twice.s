.text
PUT:
link.w %fp,#-4
movem.l %d2-%d4,-(%sp)
move.w (8,%fp),%d0
move.b (0xa,%fp),%d1
move.w %d0,%d2
ext.l %d2
lsl.l #2,%d2
move.l (0,%a5,%d2.l),%d3
add.l %d3,%d3
move.l %d3,%d4
lsl.l #2,%d4
add.l %d4,%d3
move.l %d3,(0,%a5,%d2.l)
tst.b %d1
bpl.s 1f
addq.l #1,(0,%a5,%d2.l)
1:
movem.l (-0x10,%fp),%d2-%d4
unlk %fp
rts
.globl OUTSIDE
OUTSIDE:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w (%a0),%d0
cmpi.w #2,%d0
blt.s 2f
cmp.w (%a5),%d0
ble.s 1f
2:
st %d0
bra.s 3f
1:
clr.b %d0
3:
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl CHAIN
CHAIN:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
cmpi.w #1,(%a1)
beq.s 2f
move.w (%a0),%d0
cmpi.w #2,%d0
blt.s 2f
cmp.w (%a5),%d0
bgt.s 2f
cmpi.w #8,(%a1)
ble.s 1f
2:
st %d0
bra.s 3f
1:
clr.b %d0
3:
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl NESTED
NESTED:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.w (%a0),%d0
cmpi.w #3,%d0
beq.s 1f
cmpi.w #1,%d0
bne.s 2f
movea.l (0xc,%fp),%a1
move.w (%a1),%d0
cmp.w (2,%a5),%d0
bne.s 2f
move.w (%a0),%d0
move.w (%a5),%d1
ext.l %d0
ext.l %d1
subq.l #6,%d1
cmp.l %d1,%d0
bne.s 1f
2:
st %d0
bra.s 3f
1:
clr.b %d0
3:
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl UNSIGNED
UNSIGNED:
link.w %fp,#-4
movea.l (8,%fp),%a0
move.w (%a0),%d0
cmpi.w #3,%d0
ble.s 1f
movea.l (0xc,%fp),%a1
cmp.w (%a1),%d0
bgt.s 1f
cmpi.w #5,%d0
beq.s 1f
st %d0
bra.s 2f
1:
clr.b %d0
2:
unlk %fp
rts
.globl CT_$RUN
CT_$RUN:
link.w %fp,#-4
movem.l %d2-%d3/%a2/%a5,-(%sp)
lea (.Ldata).l,%a5
moveq #8,%d2
clr.w %d3
.balignw 4,0x2048
2:
move.w %d3,(-2,%fp)
pea (-2,%fp)
bsr.w OUTSIDE
addq.w #4,%sp
move.b %d0,-(%sp)
move.w #1,-(%sp)
bsr.w PUT
addq.w #4,%sp
addq.w #1,%d3
dbf %d2,2b
pea (.Lc0,%pc)
pea (.Lc1,%pc)
bsr.w CHAIN
addq.w #8,%sp
move.b %d0,-(%sp)
move.w #2,-(%sp)
bsr.w PUT
addq.w #4,%sp
pea (.Lc1,%pc)
pea (.Lc0,%pc)
bsr.w CHAIN
addq.w #8,%sp
move.b %d0,-(%sp)
move.w #2,-(%sp)
bsr.w PUT
addq.w #4,%sp
pea (.Lc1,%pc)
move.l (%sp),-(%sp)
bsr.w CHAIN
addq.w #8,%sp
move.b %d0,-(%sp)
move.w #2,-(%sp)
bsr.w PUT
addq.w #4,%sp
pea (.Lc1,%pc)
pea (.Lc2,%pc)
bsr.w CHAIN
addq.w #8,%sp
move.b %d0,-(%sp)
move.w #2,-(%sp)
bsr.w PUT
addq.w #4,%sp
pea (.Lc3,%pc)
pea (.Lc1,%pc)
bsr.w CHAIN
addq.w #8,%sp
move.b %d0,-(%sp)
move.w #2,-(%sp)
bsr.w PUT
addq.w #4,%sp
pea (.Lc2,%pc)
pea (.Lc4,%pc)
bsr.w CHAIN
addq.w #8,%sp
move.b %d0,-(%sp)
move.w #2,-(%sp)
bsr.w PUT
addq.w #4,%sp
pea (.Lc4,%pc)
pea (.Lc5,%pc)
bsr.w CHAIN
addq.w #8,%sp
move.b %d0,-(%sp)
move.w #2,-(%sp)
bsr.w PUT
addq.w #4,%sp
moveq #4,%d2
clr.w %d3
.balignw 4,0x2048
5:
move.w %d3,(-2,%fp)
pea (.Lc5,%pc)
pea (-2,%fp)
bsr.w NESTED
addq.w #8,%sp
move.b %d0,-(%sp)
move.w #3,-(%sp)
bsr.w PUT
addq.w #4,%sp
addq.w #1,%d3
dbf %d2,5b
move.w #9,(%a5)
pea (.Lc5,%pc)
pea (.Lc0,%pc)
bsr.w NESTED
addq.w #8,%sp
move.b %d0,-(%sp)
move.w #3,-(%sp)
bsr.w PUT
addq.w #4,%sp
pea (.Lc6,%pc)
pea (.Lc0,%pc)
bsr.w NESTED
addq.w #8,%sp
move.b %d0,-(%sp)
move.w #3,-(%sp)
bsr.w PUT
addq.w #4,%sp
pea (.Lc6,%pc)
pea (.Lc7,%pc)
bsr.w NESTED
addq.w #8,%sp
move.b %d0,-(%sp)
move.w #3,-(%sp)
bsr.w PUT
addq.w #4,%sp
moveq #4,%d2
moveq #3,%d3
.balignw 4,0x2048
8:
move.w %d3,(-2,%fp)
pea (.Lc6,%pc)
pea (-2,%fp)
bsr.w UNSIGNED
addq.w #8,%sp
move.b %d0,-(%sp)
move.w #4,-(%sp)
bsr.w PUT
addq.w #4,%sp
addq.w #1,%d3
dbf %d2,8b
moveq #3,%d2
lea (4,%a5),%a2
.balignw 4,0x2048
11:
pea (0,%a2)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
addq.l #4,%a2
dbf %d2,11b
movem.l (-0x14,%fp),%d2-%d3/%a2/%a5
unlk %fp
rts
.Lc0:
.short 0x0001
.Lc7:
.short 0x0003
.Lc6:
.short 0x0006
.Lc5:
.short 0x0007
.Lc4:
.short 0x0002
.Lc3:
.short 0x0009
.Lc2:
.short 0x0008
.Lc1:
.short 0x0005
.balignw 4,0x2048
.section ".moddata.CT","aw",@progbits
.balign 4
.Ldata:
.byte 0x00,0x07,0x00,0x07
.space 16
