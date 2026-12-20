.text
.globl LOW_BYTE_SIGN_$RUN
LOW_BYTE_SIGN_$RUN:
link.w %fp,#-0x14
movem.l %d2-%d3,-(%sp)
move.l (8,%fp),%d0
lea (-6,%fp),%a0
move.l %d0,%d1
lsr.l #8,%d1
andi.l #0xff,%d1
move.b %d1,(%a0)
tst.b %d0
smi %d1
andi.b #0x7f,(1,%a0)
andi.b #0x80,%d1
or.b %d1,(1,%a0)
btst #6,%d0
sne %d1
lsr.b #7,%d1
andi.b #0xbf,(1,%a0)
lsl.b #6,%d1
or.b %d1,(1,%a0)
moveq #0x3f,%d1
and.l %d0,%d1
andi.b #0xc0,(1,%a0)
andi.b #0x3f,%d1
or.b %d1,(1,%a0)
clr.l %d0
move.w (%a0),%d1
tst.b %d1
smi %d1
tst.b %d1
bpl.s 1f
addq.l #1,%d0
1:
move.w (%a0),%d1
tst.b %d1
bpl.s 2f
addq.l #2,%d0
2:
move.w (%a0),%d1
tst.b %d1
smi %d1
move.w (%a0),%d2
btst #6,%d2
seq %d2
and.b %d2,%d1
move.w (%a0),%d2
tst.b %d2
smi %d2
move.w (%a0),%d3
btst #6,%d3
sne %d3
and.b %d3,%d2
or.b %d2,%d1
bpl.s 3f
addq.l #4,%d0
3:
move.w (%a0),%d1
btst #6,%d1
beq.s 4f
addq.l #8,%d0
4:
movem.l (-0x1c,%fp),%d2-%d3
unlk %fp
rts
.balignw 4,0x2048
