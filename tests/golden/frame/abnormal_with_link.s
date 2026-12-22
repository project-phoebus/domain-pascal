.text
.globl IN_WITH
IN_WITH:
link.w %fp,#-8
movem.l %d2-%d7/%a2-%a4,-(%sp)
move.w (8,%fp),%d0
movea.l #RECS,%a0
ext.l %d0
lsl.l #2,%d0
move.l %d0,%d1
lsl.l #3,%d1
add.l %d1,%d0
lea (0,%a0,%d0.l),%a1
move.l %a1,(-8,%fp)
movea.l %a1,%a0
clr.w (-0x24,%a0)
pea (-4,%fp)
jsr (CLEAN).l
addq.w #4,%sp
tst.l %d0
beq.s 1f
subq.l #2,%sp
movea.l (-8,%fp),%a0
move.w (-0x24,%a0),-(%sp)
jsr (TELL).l
movea.l (-8,%fp),%a0
move.w #1,(-0x22,%a0)
bra.s 2f
1:
subq.l #2,%sp
movea.l (-8,%fp),%a0
move.w (-0x22,%a0),-(%sp)
jsr (TELL).l
2:
movem.l (-0x2c,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
INNER:
link.w %fp,#-8
movem.l %d2-%d7/%a2-%a4,-(%sp)
movea.l (0,%fp),%a0
move.w #1,(-2,%a0)
pea (-8,%fp)
jsr (CLEAN).l
addq.w #4,%sp
tst.l %d0
beq.s 1f
subq.l #2,%sp
movea.l (0,%fp),%a0
move.w (-2,%a0),-(%sp)
jsr (TELL).l
1:
movea.l (0,%fp),%a0
move.w #2,(-2,%a0)
movem.l (-0x2c,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
.globl OUTER
OUTER:
link.w %fp,#-4
move.w (8,%fp),%d0
move.w %d0,(-2,%fp)
bsr.s INNER
subq.l #2,%sp
move.w (-2,%fp),-(%sp)
jsr (TELL).l
unlk %fp
rts
.balignw 4,0x2048
