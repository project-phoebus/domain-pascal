.text
INNER:
link.w %fp,#-8
pea (%a2)
movea.l (%fp),%a2
moveq #0x4d,%d0
movea.l (8,%a2),%a0
move.l %d0,(%a0)
move.l %d0,(%a5)
move.l #.Lnlg.RUN.0,-(%sp)
pea (%a2)
jsr (PAS_$NLG2).l
movea.l (-0xc,%fp),%a2
unlk %fp
rts
RUN:
link.w %fp,#-8
movem.l %d2-%d7/%a2-%a4,-(%sp)
move.l %a5,(-8,%fp)
movea.l (8,%fp),%a0
cmpi.l #5,(%a0)
beq.s 1f
cmpi.w #1,(0xc,%fp)
bne.s 2f
bsr.s INNER
2:
subq.l #2,%sp
move.w #1,-(%sp)
jsr (EXEC_$MARK).l
bra.s 4f
1:
.Lnlg.RUN.0:
.short 0x2a6e,0xfff8
movea.l (8,%fp),%a0
move.l (%a0),(4,%a5)
pea (4,%a5)
jsr (EXEC_$LOG_L).l
4:
movem.l (-0x2c,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
.globl NLS_$T
NLS_$T:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
move.l (8,%fp),%d0
move.l %d0,(8,%a5)
move.l %d0,(%a5)
subq.l #2,%sp
move.w (0xc,%fp),-(%sp)
pea (8,%a5)
bsr.s RUN
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.NONLOCAL_LABEL_STATE","aw",@nobits
.balign 4
.Ldata:
.space 16
