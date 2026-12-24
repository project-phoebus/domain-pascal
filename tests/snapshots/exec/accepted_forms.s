.text
TWICE:
link.w %fp,#-0xc
move.l %d2,-(%sp)
move.l (0xc,%fp),%d1
clr.l %d0
tst.w (8,%fp)
bpl.s 1f
move.l %d1,%d0
1:
bclr #7,(8,%fp)
tst.w (8,%fp)
bpl.s 2f
clr.l %d0
2:
moveq #0x7f,%d2
add.l %d1,%d0
and.b (8,%fp),%d2
add.l %d2,%d0
andi.b #0x80,(8,%fp)
ori.b #5,(8,%fp)
moveq #0x7f,%d1
and.b (8,%fp),%d1
cmpi.w #5,%d1
beq.s 3f
clr.l %d0
3:
move.l (-0x10,%fp),%d2
unlk %fp
rts
BIT:
link.w %fp,#-8
move.l (8,%fp),%d0
btst #0,%d0
beq.s 1f
movea.l %d0,%a0
move.b #1,(%a0)
moveq #1,%d0
bra.s 2f
1:
clr.w %d0
2:
unlk %fp
rts
ARM:
link.w %fp,#-8
move.w (8,%fp),%d0
move.w %d0,%d1
cmpi.w #1,%d1
beq.s 2f
cmpi.w #2,%d1
beq.s 3f
cmpi.w #3,%d1
beq.s 4f
bra.s 5f
2:
moveq #0xa,%d0
bra.s 1f
3:
moveq #0x14,%d0
bra.s 1f
4:
cmpi.w #3,%d0
seq %d1
clr.w %d0
lsr.b #7,%d1
move.b %d1,%d0
add.w %d0,%d0
move.w %d0,%d1
lsl.w #2,%d1
add.w %d1,%d0
bra.s 1f
5:
moveq #0x1e,%d0
1:
unlk %fp
rts
.globl AF_$TRY
AF_$TRY:
link.w %fp,#-0x10
move.l %d2,-(%sp)
bset #7,(-4,%fp)
andi.b #0x80,(-4,%fp)
ori.b #1,(-4,%fp)
clr.b (-3,%fp)
clr.w (-2,%fp)
move.l (8,%fp),-(%sp)
move.l (-4,%fp),-(%sp)
bsr.w TWICE
addq.w #8,%sp
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
tst.w (-4,%fp)
bpl.s 1f
move.l (8,%fp),-(%sp)
bra.s 3f
1:
clr.l -(%sp)
3:
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
subq.l #2,%sp
pea (-0xf,%fp)
bsr.w BIT
addq.w #4,%sp
move.l %d0,%d2
pea (-0x10,%fp)
bsr.w BIT
addq.w #4,%sp
move.l %d0,%d1
add.w %d1,%d1
add.w %d1,%d2
move.w %d2,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
subq.l #2,%sp
pea (-0xe,%fp)
bsr.w BIT
addq.w #4,%sp
move.w %d0,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
subq.l #2,%sp
subq.l #2,%sp
move.w (0xc,%fp),-(%sp)
bsr.w ARM
addq.w #4,%sp
move.w %d0,-(%sp)
jsr (EXEC_$LOGV_W).l
move.l (-0x14,%fp),%d2
unlk %fp
rts
.balignw 4,0x2048
