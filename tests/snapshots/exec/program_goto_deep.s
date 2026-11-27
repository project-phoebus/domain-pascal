.text
INNER:
link.w %fp,#-8
pea (%a2)
subq.l #2,%sp
movea.l (%fp),%a2
move.w #7,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
cmpi.w #1,(%a5)
bne.s 1f
move.l #.Lnlg.PROGRAM_GOTO_DEEP.0,-(%sp)
move.l (-4,%a2),-(%sp)
jsr (PAS_$NLG2).l
addq.w #8,%sp
1:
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
subq.l #2,%sp
move.w #9,-(%sp)
jsr (EXEC_$MARK).l
addq.w #1,(2,%a5)
unlk %fp
rts
.globl PROGRAM_GOTO_DEEP
PROGRAM_GOTO_DEEP:
link.w %fp,#-4
movem.l %d2-%d7/%a2-%a5,-(%sp)
lea (.Ldata).l,%a5
move.l %a5,(-4,%fp)
addq.w #1,(%a5)
clr.w (2,%a5)
bsr.s OUTER
.Lnlg.PROGRAM_GOTO_DEEP.0:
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
.section ".moddata.PROGRAM_GOTO_DEEP","aw",@progbits
.balign 4
.Ldata:
.space 4
