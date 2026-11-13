.text
STEP:
link.w %fp,#-4
movem.l %d2/%a2,-(%sp)
move.w (8,%fp),%d2
movea.l %a1,%a2
subq.l #2,%sp
move.w %d2,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
cmp.w (8,%a2),%d2
bne.s 1f
move.l #.Lnlg.NLG_$RUN.0,-(%sp)
pea (0,%a2)
jsr (PAS_$NLG2).l
1:
addq.w #1,(-2,%a2)
movem.l (-0xc,%fp),%d2/%a2
unlk %fp
rts
WALK:
link.w %fp,#-8
movem.l %d2-%d3/%a2,-(%sp)
movea.l (%fp),%a2
moveq #3,%d2
moveq #1,%d3
.balignw 4,0x2048
2:
subq.l #2,%sp
move.w %d3,-(%sp)
movea.l %a2,%a1
bsr.s STEP
addq.w #4,%sp
addq.w #1,%d3
dbf %d2,2b
movem.l (-0x14,%fp),%d2-%d3/%a2
unlk %fp
rts
.globl NLG_$RUN
NLG_$RUN:
link.w %fp,#-8
movem.l %d2-%d7/%a2-%a5,-(%sp)
lea (.Ldata).l,%a5
move.l %a5,(-8,%fp)
clr.w (-2,%fp)
move.w (0xa,%fp),(-4,%fp)
bsr.s WALK
subq.l #2,%sp
move.w (-4,%fp),-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
.Lnlg.NLG_$RUN.0:
.short 0x2a6e,0xfff8
subq.l #2,%sp
move.w (-4,%fp),%d0
add.w (-2,%fp),%d0
move.w %d0,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
subq.l #2,%sp
move.w (%a5),-(%sp)
jsr (EXEC_$MARK).l
movem.l (-0x30,%fp),%d2-%d7/%a2-%a5
unlk %fp
rts
INNER:
link.w %fp,#-8
pea (%a2)
movea.l (%fp),%a2
movea.l (-4,%a2),%a0
tst.w (8,%a0)
bmi.s 1f
subq.l #2,%sp
movea.l (-4,%a2),%a0
move.w (8,%a0),-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
move.l #.Lnlg.NLG_$DEEP.0,-(%sp)
move.l (-4,%a2),-(%sp)
jsr (PAS_$NLG2).l
1:
movea.l (-0xc,%fp),%a2
unlk %fp
rts
MID:
link.w %fp,#-4
movea.l (%fp),%a0
lea (0,%a0),%a1
move.l %a1,(-4,%fp)
bsr.s INNER
subq.l #2,%sp
move.w #0x63,-(%sp)
jsr (EXEC_$MARK).l
unlk %fp
rts
.globl NLG_$DEEP
NLG_$DEEP:
link.w %fp,#-8
movem.l %d2-%d7/%a2-%a5,-(%sp)
lea (.Ldata).l,%a5
move.l %a5,(-6,%fp)
move.w #0x4d,(-2,%fp)
bsr.s MID
move.w #0x63,(-2,%fp)
.Lnlg.NLG_$DEEP.0:
.short 0x2a6e,0xfffa
subq.l #2,%sp
move.w (-2,%fp),-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
subq.l #2,%sp
move.w (%a5),-(%sp)
jsr (EXEC_$MARK).l
movem.l (-0x30,%fp),%d2-%d7/%a2-%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".moddata.NLG","aw",@progbits
.balign 4
.Ldata:
.byte 0x00,0x2a
.space 2
