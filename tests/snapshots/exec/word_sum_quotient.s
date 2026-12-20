.text
.globl WSQ_$DIV
WSQ_$DIV:
link.w %fp,#-4
movem.l %d2-%d4,-(%sp)
move.w (8,%fp),%d0
move.w (0xa,%fp),%d1
move.w (0xc,%fp),%d2
move.w %d0,%d3
move.w %d2,%d4
muls.w %d1,%d3
ext.l %d4
subq.l #2,%sp
add.l %d4,%d3
move.w %d2,-(%sp)
move.l %d3,-(%sp)
jsr (M$DIS$LLW).l
addq.w #8,%sp
move.l %d0,(-4,%fp)
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
movem.l (-0x10,%fp),%d2-%d4
unlk %fp
rts
.globl WSQ_$MOD
WSQ_$MOD:
link.w %fp,#-4
move.w (8,%fp),%d0
subq.l #2,%sp
muls.w (0xa,%fp),%d0
move.w (0xc,%fp),-(%sp)
move.l %d0,-(%sp)
jsr (M$OIS$WLW).l
ext.l %d0
unlk %fp
rts
.globl WSQ_$NEST
WSQ_$NEST:
link.w %fp,#-4
move.w (8,%fp),%d0
subq.l #2,%sp
muls.w (0xa,%fp),%d0
move.w (0xc,%fp),-(%sp)
move.l %d0,-(%sp)
jsr (M$DIS$LLW).l
addq.l #1,%d0
unlk %fp
rts
.globl WSQ_$CUT
WSQ_$CUT:
link.w %fp,#-4
move.l (8,%fp),%d0
divs.w (0xc,%fp),%d0
ext.l %d0
unlk %fp
rts
.globl WSQ_$MODC
WSQ_$MODC:
link.w %fp,#-4
move.w (8,%fp),%d0
subq.l #2,%sp
muls.w (0xa,%fp),%d0
move.w #0xc,-(%sp)
move.l %d0,-(%sp)
jsr (M$OIS$WLW).l
muls.w #0x99,%d0
addq.l #2,%d0
unlk %fp
rts
.balignw 4,0x2048
