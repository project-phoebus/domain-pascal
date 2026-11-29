.text
FIND:
link.w %fp,#-4
move.w (0xc,%fp),%d0
movea.l (8,%fp),%a0
tst.w %d0
sgt %d1
move.b %d1,(%a0)
move.w %d0,%d1
ext.l %d1
move.l %d1,(2,%a0)
unlk %fp
rts
USE:
link.w %fp,#-0x20
move.l %d2,-(%sp)
clr.w %d2
move.w (8,%fp),-(%sp)
pea (-0x20,%fp)
bsr.s FIND
addq.w #6,%sp
tst.b (-0x20,%fp)
bpl.s 1f
move.w (-0x1c,%fp),%d2
1:
move.w %d2,%d0
move.l (-0x24,%fp),%d2
unlk %fp
rts
.globl WITH_RESULT
WITH_RESULT:
link.w %fp,#0
subq.l #2,%sp
subq.l #2,%sp
move.w #1,-(%sp)
bsr.s USE
addq.w #4,%sp
move.w %d0,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
subq.l #2,%sp
subq.l #2,%sp
move.w #7,-(%sp)
bsr.s USE
addq.w #4,%sp
move.w %d0,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
subq.l #2,%sp
subq.l #2,%sp
move.w #-2,-(%sp)
bsr.s USE
addq.w #4,%sp
move.w %d0,-(%sp)
jsr (EXEC_$MARK).l
unlk %fp
rts
.balignw 4,0x2048
