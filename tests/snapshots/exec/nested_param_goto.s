.text
.globl WALK
WALK:
link.w %fp,#-4
movem.l %d2-%d3,-(%sp)
move.w (0xc,%fp),%d0
move.w %d0,%d1
subq.w #1,%d1
bmi.s 1f
move.w %d1,%d2
moveq #1,%d3
.balignw 4,0x2048
2:
move.w %d3,%d0
ext.l %d0
move.l %d0,-(%sp)
movea.l (8,%fp),%a0
jsr (%a0)
addq.w #4,%sp
addq.w #1,%d3
dbf %d2,2b
1:
movem.l (-0xc,%fp),%d2-%d3
unlk %fp
rts
LEAVE:
link.w %fp,#-4
pea (%a2)
move.l (8,%fp),%d0
movea.l %a1,%a2
addq.l #1,(-8,%a2)
move.w (8,%a2),%d1
ext.l %d1
cmp.l %d1,%d0
bne.s 1f
moveq #0x21,%d0
move.l %d0,(-4,%a2)
pea (.Lnlg.NESTED_PARAM_GOTO_$RUN.0,%pc)
pea (%a2)
jsr (PAS_$NLG2).l
1:
movea.l (-8,%fp),%a2
unlk %fp
rts
.globl NESTED_PARAM_GOTO_$RUN
NESTED_PARAM_GOTO_$RUN:
link.w %fp,#-0x20
movem.l %d2-%d7/%a2-%a4,-(%sp)
move.l %a5,(-0x1e,%fp)
move.w #0x41f9,(-0x1a,%fp)
clr.l (-0x18,%fp)
move.w #0x43f9,(-0x14,%fp)
move.l %fp,(-0x12,%fp)
move.w #0x4ef9,(-0xe,%fp)
move.l #LEAVE,(-0xc,%fp)
jsr (CACHE_$CLEAR).l
clr.l (-8,%fp)
subq.l #2,%sp
move.w #5,-(%sp)
pea (-0x1a,%fp)
bsr.w WALK
addq.w #8,%sp
clr.l (-4,%fp)
.Lnlg.NESTED_PARAM_GOTO_$RUN.0:
.short 0x2a6e,0xffe2
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
movem.l (-0x44,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
.balignw 4,0x2048
