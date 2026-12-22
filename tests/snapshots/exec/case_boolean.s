.text
.globl CBO_$WAIT
CBO_$WAIT:
link.w %fp,#-8
movea.l (8,%fp),%a0
move.l (%a0),(-8,%fp)
move.w (4,%a0),(-4,%fp)
addq.l #7,(-8,%fp)
tst.b (-4,%fp)
bpl.s 1f
pea (1).w
bra.s 3f
1:
clr.l -(%sp)
3:
jsr (EXEC_$LOGV_L).l
unlk %fp
rts
.globl CBO_$TRY
CBO_$TRY:
link.w %fp,#-0xc
movem.l %d2-%d3,-(%sp)
move.w (8,%fp),%d2
sne %d3
move.b %d3,%d0
cmpi.b #0xff,%d0
beq.s 2f
tst.b %d0
beq.s 3f
bra.s 1f
2:
pea (0xa).w
bra.s 7f
3:
pea (0x14).w
7:
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
1:
move.w %d2,%d0
ext.l %d0
move.l %d0,(-8,%fp)
move.b %d3,(-4,%fp)
pea (-8,%fp)
bsr.s CBO_$WAIT
addq.w #4,%sp
andi.b #0x7f,(-0xa,%fp)
move.b %d3,%d0
andi.b #0x80,%d0
or.b %d0,(-0xa,%fp)
andi.w #-0x8000,(-0xa,%fp)
tst.w (-0xa,%fp)
smi %d0
cmpi.b #0xff,%d0
bne.s 6f
pea (0x64).w
bra.s 8f
6:
pea (0xc8).w
8:
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
addq.l #7,(-8,%fp)
move.l (-8,%fp),-(%sp)
jsr (EXEC_$LOGV_L).l
movem.l (-0x14,%fp),%d2-%d3
unlk %fp
rts
.balignw 4,0x2048
