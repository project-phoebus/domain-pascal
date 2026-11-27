.text
W:
link.w %fp,#-4
pea (%a2)
movea.l %a1,%a2
subq.l #2,%sp
move.w (8,%fp),-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
cmpi.w #1,(%a5)
bne.s 1f
move.l #.Lnlg.PROGRAM_GOTO_NESTED.0,-(%sp)
pea (0,%a2)
jsr (PAS_$NLG2).l
1:
addq.w #1,(2,%a5)
movea.l (-8,%fp),%a2
unlk %fp
rts
INNER:
link.w %fp,#-8
pea (%a2)
subq.l #2,%sp
movea.l (%fp),%a2
move.w #7,-(%sp)
movea.l (-4,%a2),%a1
bsr.s W
addq.w #4,%sp
subq.l #2,%sp
move.w #8,-(%sp)
jsr (EXEC_$MARK).l
movea.l (-0xc,%fp),%a2
unlk %fp
rts
OUTER:
link.w %fp,#-4
movea.l (%fp),%a0
lea (0,%a0),%a1
move.l %a1,(-4,%fp)
bsr.s INNER
unlk %fp
rts
.globl PROGRAM_GOTO_NESTED
PROGRAM_GOTO_NESTED:
link.w %fp,#-4
movem.l %d2-%d7/%a2-%a5,-(%sp)
lea (.Ldata).l,%a5
move.l %a5,(-4,%fp)
addq.w #1,(%a5)
clr.w (2,%a5)
bsr.s OUTER
addq.w #1,(2,%a5)
.Lnlg.PROGRAM_GOTO_NESTED.0:
.short 0x2a6e,0xfffc
subq.l #2,%sp
move.w (%a5),%d0
mulu.w #0x3e8,%d0
add.w (2,%a5),%d0
move.w %d0,-(%sp)
jsr (EXEC_$MARK).l
movem.l (-0x2c,%fp),%d2-%d7/%a2-%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".moddata.PROGRAM_GOTO_NESTED","aw",@progbits
.balign 4
.Ldata:
.space 4
