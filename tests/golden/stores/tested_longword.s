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
.globl TL_$ELSE_IF
TL_$ELSE_IF:
link.w %fp,#0
movea.l (8,%fp),%a0
move.l (%a0),%d0
beq.s 1f
cmpi.l #0x50008,%d0
bne.s 2f
moveq #1,%d0
move.l %d0,(%a0)
2:
1:
unlk %fp
rts
.globl TL_$TAKEN
TL_$TAKEN:
link.w %fp,#0
movea.l (8,%fp),%a0
tst.l (%a0)
bne.s 1f
movea.l (0xc,%fp),%a1
move.w #3,(%a1)
bra.s 2f
1:
cmpi.l #0x50008,(%a0)
bne.s 3f
moveq #1,%d0
move.l %d0,(%a0)
3:
2:
unlk %fp
rts
.globl TL_$EITHER
TL_$EITHER:
link.w %fp,#0
movea.l (8,%fp),%a0
move.w (%a0),%d0
cmpi.w #1,%d0
beq.s 2f
cmpi.w #3,%d0
bne.s 1f
2:
movea.l (0xc,%fp),%a1
move.w #3,(%a1)
1:
unlk %fp
rts
.balignw 4,0x2048
