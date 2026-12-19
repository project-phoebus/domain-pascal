.text
.globl TL_$STORED
TL_$STORED:
link.w %fp,#-4
pea (-4,%fp)
jsr (TL_$WORK).l
addq.w #4,%sp
move.l (-4,%fp),%d0
beq.s 1f
movea.l (0xc,%fp),%a0
move.l %d0,(%a0)
1:
unlk %fp
rts
.globl TL_$COMPARED
TL_$COMPARED:
link.w %fp,#-4
pea (-4,%fp)
jsr (TL_$WORK).l
addq.w #4,%sp
move.l (-4,%fp),%d0
beq.s 2f
cmpi.l #0x50008,%d0
bne.s 1f
2:
movea.l (8,%fp),%a0
move.w #1,(%a0)
1:
unlk %fp
rts
.globl TL_$PASSED
TL_$PASSED:
link.w %fp,#-4
pea (-4,%fp)
jsr (TL_$WORK).l
addq.w #4,%sp
tst.l (-4,%fp)
beq.s 1f
pea (-4,%fp)
jsr (TL_$LOG).l
1:
unlk %fp
rts
.balignw 4,0x2048
