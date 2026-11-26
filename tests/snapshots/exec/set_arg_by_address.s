.text
.globl SHOW_LONG
SHOW_LONG:
link.w %fp,#-4
pea (%a2)
movea.l (8,%fp),%a2
btst #4,(3,%a2)
sne %d0
move.b %d0,(-2,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_BOOL).l
addq.w #4,%sp
btst #3,(3,%a2)
sne %d0
move.b %d0,(-2,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_BOOL).l
addq.w #4,%sp
move.l (%a2),%d0
btst #30,%d0
sne %d0
move.b %d0,(-2,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_BOOL).l
movea.l (-8,%fp),%a2
unlk %fp
rts
.globl SHOW_WORD
SHOW_WORD:
link.w %fp,#-4
movea.l (8,%fp),%a0
btst #2,(1,%a0)
sne %d0
move.b %d0,(-2,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_BOOL).l
unlk %fp
rts
.globl SET_ARG_BY_ADDRESS_$LONG
SET_ARG_BY_ADDRESS_$LONG:
link.w %fp,#-8
move.l %d2,-(%sp)
move.w (8,%fp),%d0
move.w %d0,%d2
clr.l %d0
bset %d2,%d0
move.l %d0,(-8,%fp)
pea (-8,%fp)
bsr.w SHOW_LONG
move.l (-0xc,%fp),%d2
unlk %fp
rts
.globl SET_ARG_BY_ADDRESS_$WORD
SET_ARG_BY_ADDRESS_$WORD:
link.w %fp,#-4
clr.w %d0
move.w (8,%fp),%d1
bset %d1,%d0
move.w %d0,(-2,%fp)
pea (-2,%fp)
bsr.s SHOW_WORD
unlk %fp
rts
.balignw 4,0x2048
