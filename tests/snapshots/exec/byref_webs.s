.text
BUMP:
link.w %fp,#-4
moveq #0x64,%d0
movea.l (8,%fp),%a0
add.l %d0,(%a0)
unlk %fp
rts
BUMPF:
link.w %fp,#-8
movea.l (8,%fp),%a0
move.l (%a0),%d0
add.l %d0,%d0
move.l %d0,(%a0)
addq.l #1,%d0
unlk %fp
rts
SWAPW:
link.w %fp,#-8
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
move.w (%a0),%d0
move.w (%a1),(%a0)
move.w %d0,(%a1)
move.w (%a0),%d0
cmp.w (%a1),%d0
sgt %d0
unlk %fp
rts
GETP:
link.w %fp,#-4
movea.l (8,%fp),%a0
tst.l (%a0)
bne.s 1f
lea (%a5),%a1
move.l %a1,(%a0)
bra.s 2f
1:
movea.l (%a0),%a1
move.l (8,%a1),(%a0)
2:
unlk %fp
rts
.globl STRAIGHT
STRAIGHT:
link.w %fp,#-8
movem.l %d2-%d3,-(%sp)
move.l (8,%fp),%d0
move.l %d0,(-4,%fp)
pea (-4,%fp)
bsr.s BUMP
addq.w #4,%sp
move.l (-4,%fp),%d2
addq.l #1,%d2
move.l %d2,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
pea (-4,%fp)
bsr.s BUMPF
addq.w #4,%sp
move.l %d0,%d2
move.l %d2,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.l %d2,(-8,%fp)
pea (-8,%fp)
bsr.w BUMPF
addq.w #4,%sp
addq.l #5,%d0
move.l %d0,(-8,%fp)
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.l %d2,(-4,%fp)
pea (-4,%fp)
bsr.w BUMPF
addq.w #4,%sp
addq.l #3,%d0
move.l %d0,%d2
move.l %d2,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.l %d2,%d0
addq.l #1,%d0
move.l %d0,(-4,%fp)
addq.l #1,(-4,%fp)
pea (-4,%fp)
bsr.w BUMP
addq.w #4,%sp
move.l (-4,%fp),%d2
move.l %d2,%d0
andi.l #0xffff,%d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
pea (8,%fp)
bsr.w BUMP
addq.w #4,%sp
move.l (8,%fp),%d3
move.l %d3,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
subq.l #7,%d3
move.l %d3,(8,%fp)
pea (8,%fp)
bsr.w BUMP
addq.w #4,%sp
move.l (8,%fp),%d3
add.l %d2,%d3
move.l %d3,-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0x10,%fp),%d2-%d3
unlk %fp
rts
.globl FLOW
FLOW:
link.w %fp,#-0x14
movem.l %d2-%d5,-(%sp)
move.w (8,%fp),%d2
clr.l %d3
clr.l %d4
.balignw 4,0x2048
1:
addq.l #1,%d4
cmpi.l #6,%d4
bgt.s 2f
cmpi.l #2,%d4
beq.s 1b
btst #0,%d4
beq.s 4f
move.l %d3,(-4,%fp)
pea (-4,%fp)
bsr.w BUMP
addq.w #4,%sp
move.l (-4,%fp),%d3
bra.s 5f
4:
subq.l #1,%d3
5:
cmpi.l #0xfa,%d3
ble.s 6f
move.l %d4,(-8,%fp)
pea (-8,%fp)
bsr.w BUMP
addq.w #4,%sp
move.l (-8,%fp),%d4
move.l %d4,(-0xc,%fp)
6:
move.l %d3,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
bra.s 1b
2:
move.l %d4,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
cmpi.w #1,%d2
bne.s 7f
moveq #0xb,%d0
move.l %d0,(-0xc,%fp)
7:
tst.w %d2
bne.s 8f
moveq #0xc,%d0
move.l %d0,(-0xc,%fp)
pea (-0xc,%fp)
bsr.w BUMP
addq.w #4,%sp
8:
cmpi.w #7,%d2
bne.s 9f
move.l %d4,(-8,%fp)
pea (-8,%fp)
bsr.w BUMPF
addq.w #4,%sp
move.l %d0,(-0xc,%fp)
9:
move.l (-0xc,%fp),-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.w %d2,(-0xe,%fp)
move.w #3,(-0x10,%fp)
pea (-0x10,%fp)
pea (-0xe,%fp)
bsr.w SWAPW
addq.w #8,%sp
move.b %d0,%d4
move.w (-0xe,%fp),%d5
tst.b %d4
bpl.s 10f
subq.l #2,%sp
move.w %d5,-(%sp)
bra.s 17f
10:
subq.l #2,%sp
move.w (-0x10,%fp),-(%sp)
17:
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
11:
.balignw 4,0x2048
12:
move.w %d5,(-0xe,%fp)
pea (-0x10,%fp)
pea (-0xe,%fp)
bsr.w SWAPW
addq.w #8,%sp
move.b %d0,%d4
move.w (-0xe,%fp),%d5
addq.w #1,%d5
cmpi.w #5,%d5
ble.s 12b
subq.l #2,%sp
move.w %d5,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
subq.l #2,%sp
move.w (-0x10,%fp),-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
subq.l #2,%sp
move.b %d4,%d0
clr.w %d1
lsr.b #7,%d0
move.b %d0,%d1
move.w %d1,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
move.w %d2,%d0
beq.s 14f
cmpi.w #1,%d0
beq.s 15f
bra.s 16f
14:
moveq #5,%d0
bra.s 18f
15:
move.l %d3,(-4,%fp)
pea (-4,%fp)
bsr.w BUMP
addq.w #4,%sp
bra.s 13f
16:
pea (0xa,%fp)
bsr.w BUMPF
addq.w #4,%sp
18:
move.l %d0,(-4,%fp)
13:
move.l (-4,%fp),-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.l (0xa,%fp),-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0x24,%fp),%d2-%d5
unlk %fp
rts
.globl JUMPS
JUMPS:
link.w %fp,#-8
move.l %d2,-(%sp)
move.l (8,%fp),%d0
clr.w %d2
move.l %d0,(-4,%fp)
.balignw 4,0x2048
1:
pea (-4,%fp)
bsr.w BUMPF
addq.w #4,%sp
move.l %d0,(-4,%fp)
addq.w #1,%d2
pea (-4,%fp)
bsr.w BUMP
addq.w #4,%sp
cmpi.w #3,%d2
blt.s 1b
move.l (-4,%fp),-(%sp)
jsr (EXEC_$LOGV_L).l
move.l (-0xc,%fp),%d2
unlk %fp
rts
.globl CHAIN
CHAIN:
link.w %fp,#-8
movem.l %d2/%a2/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a2
clr.l (-4,%fp)
clr.l %d2
pea (-4,%fp)
bsr.w GETP
addq.w #4,%sp
movea.l (-4,%fp),%a0
bra.s 2f
.balignw 4,0x2048
1:
add.l (%a0),%d2
move.l %d2,(4,%a0)
pea (-4,%fp)
bsr.w GETP
addq.w #4,%sp
movea.l (-4,%fp),%a0
cmpa.w #0,%a0
beq.s 4f
move.l %d2,%d0
add.l %d0,%d0
add.l (4,%a0),%d0
move.l %d0,%d2
4:
2:
cmpa.w #0,%a0
bne.s 1b
move.l %d2,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
movea.l (8,%a2),%a2
move.l (4,%a2),-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
cmpi.l #0xa,%d2
ble.s 5f
movea.l (8,%a2),%a2
5:
move.l (4,%a2),-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.l (%a2),-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0x14,%fp),%d2/%a2/%a5
unlk %fp
rts
INNER:
link.w %fp,#-4
pea (%a2)
movea.l (%fp),%a2
move.l (8,%a2),-(%sp)
jsr (EXEC_$LOGV_L).l
addq.l #1,(8,%a2)
movea.l (-8,%fp),%a2
unlk %fp
rts
.globl OUTER
OUTER:
link.w %fp,#0
pea (8,%fp)
bsr.w BUMP
addq.w #4,%sp
addq.l #1,(8,%fp)
bsr.s INNER
move.l (8,%fp),-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
pea (8,%fp)
bsr.w BUMP
addq.w #4,%sp
move.l (8,%fp),-(%sp)
jsr (EXEC_$LOGV_L).l
unlk %fp
rts
.globl T
T:
link.w %fp,#0
movem.l %d2-%d4/%a5,-(%sp)
lea (.Ldata).l,%a5
move.l (0xa,%fp),%d2
move.l %d2,(%a5)
moveq #2,%d0
move.l %d0,(0xc,%a5)
moveq #3,%d1
move.l %d1,(0x18,%a5)
clr.l (4,%a5)
moveq #0x14,%d3
move.l %d3,(0x10,%a5)
moveq #0x1e,%d4
move.l %d4,(0x1c,%a5)
lea (0xc,%a5),%a0
move.l %a0,(8,%a5)
lea (0x18,%a5),%a0
move.l %a0,(0x14,%a5)
clr.l (0x20,%a5)
move.l %d2,-(%sp)
bsr.w STRAIGHT
addq.w #4,%sp
subq.l #2,%sp
move.l %d2,-(%sp)
move.w (8,%fp),-(%sp)
bsr.w FLOW
addq.w #8,%sp
move.l %d2,-(%sp)
bsr.w JUMPS
addq.w #4,%sp
pea (%a5)
bsr.w CHAIN
addq.w #4,%sp
move.l %d2,-(%sp)
bsr.w OUTER
movem.l (-0x10,%fp),%d2-%d4/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.BYREF_WEBS","aw",@nobits
.balign 4
.Ldata:
.space 36
