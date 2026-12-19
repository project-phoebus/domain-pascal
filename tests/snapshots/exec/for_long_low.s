.text
.globl FORLL_$UPTO
FORLL_$UPTO:
link.w %fp,#-8
move.l (8,%fp),%d0
clr.l (-4,%fp)
move.w %d0,%d1
subq.w #1,%d1
bmi.s 1f
move.w %d1,%d0
.balignw 4,0x2048
2:
addq.l #1,(-4,%fp)
dbf %d0,2b
1:
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
unlk %fp
rts
.balignw 4,0x2048
