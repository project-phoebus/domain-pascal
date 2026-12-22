.text
.globl IUF_$CLEAR
IUF_$CLEAR:
link.w %fp,#-4
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
move.l (%a1),(-4,%fp)
tst.l (-4,%fp)
beq.s 3f
clr.b (4,%a0)
addq.l #1,(%a0)
tst.b (4,%a0)
bpl.s 2f
moveq #-1,%d0
movea.l (-4,%fp),%a0
move.l %d0,(%a0)
bra.s 3f
2:
movea.l (-4,%fp),%a1
move.l (%a0),(%a1)
3:
unlk %fp
rts
.globl IUF_$TRY
IUF_$TRY:
link.w %fp,#-0x10
move.l (8,%fp),%d0
move.l %d0,(-8,%fp)
st (-4,%fp)
clr.l (-0xc,%fp)
lea (-0xc,%fp),%a0
move.l %a0,(-0x10,%fp)
pea (-0x10,%fp)
pea (-8,%fp)
bsr.s IUF_$CLEAR
addq.w #8,%sp
move.l (-0xc,%fp),-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.l (-8,%fp),-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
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
.balignw 4,0x2048
