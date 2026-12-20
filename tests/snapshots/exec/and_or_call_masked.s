.text
.globl AOM_$OR
AOM_$OR:
link.w %fp,#0
move.l %d2,-(%sp)
movea.l (8,%fp),%a0
cmpi.w #3,(%a0)
beq.s 3f
cmpi.w #7,(%a0)
beq.s 3f
move.l (0xc,%fp),-(%sp)
jsr (EXEC_$ID_L).l
addq.w #4,%sp
andi.l #0xfffe000,%d0
sne %d2
tst.b %d2
bpl.s 1f
3:
subq.l #2,%sp
move.w #1,-(%sp)
bra.s 5f
1:
subq.l #2,%sp
clr.w -(%sp)
5:
jsr (EXEC_$MARK).l
move.l (-4,%fp),%d2
unlk %fp
rts
.globl AOM_$AND
AOM_$AND:
link.w %fp,#0
move.l %d2,-(%sp)
movea.l (8,%fp),%a0
tst.w (%a0)
beq.s 1f
move.l (0xc,%fp),-(%sp)
jsr (EXEC_$ID_W).l
addq.w #4,%sp
andi.w #0x7ff0,%d0
seq %d2
tst.b %d2
bpl.s 1f
subq.l #2,%sp
move.w #1,-(%sp)
bra.s 3f
1:
subq.l #2,%sp
clr.w -(%sp)
3:
jsr (EXEC_$MARK).l
move.l (-4,%fp),%d2
unlk %fp
rts
.balignw 4,0x2048
