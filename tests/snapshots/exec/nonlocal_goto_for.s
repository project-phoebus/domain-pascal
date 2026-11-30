.text
PRINT_IT:
link.w %fp,#-4
pea (%a2)
movea.l (%fp),%a2
move.w (-2,%a2),%d0
lsr.b #1,%d0
bcs.s 1f
move.l #.Lnlg.NLGF_$RUN.0,-(%sp)
pea (0,%a2)
jsr (PAS_$NLG2).l
1:
movea.l (-8,%fp),%a2
unlk %fp
rts
.globl NLGF_$RUN
NLGF_$RUN:
link.w %fp,#-0x10
movem.l %d2-%d7/%a2-%a4,-(%sp)
move.l %a5,(-0xe,%fp)
clr.w (-4,%fp)
clr.w (-6,%fp)
clr.w (-8,%fp)
move.w #4,(-0xa,%fp)
move.w #1,(-2,%fp)
.balignw 4,0x2048
1:
bsr.s PRINT_IT
addq.w #1,(-4,%fp)
.Lnlg.NLGF_$RUN.0:
.short 0x2a6e,0xfff2
addq.w #1,(-6,%fp)
move.w (-8,%fp),%d0
add.w (-2,%fp),%d0
move.w %d0,(-8,%fp)
addq.w #1,(-2,%fp)
subq.w #1,(-0xa,%fp)
cmpi.w #-1,(-0xa,%fp)
bne.s 1b
subq.l #2,%sp
move.w (-4,%fp),-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
subq.l #2,%sp
move.w (-6,%fp),-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
subq.l #2,%sp
move.w (-8,%fp),-(%sp)
jsr (EXEC_$MARK).l
movem.l (-0x34,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
.balignw 4,0x2048
