.text
ARMS:
link.w %fp,#-4
movem.l %d2/%a2,-(%sp)
move.w (8,%fp),%d2
movea.l (%fp),%a2
bne.s 1f
subq.l #2,%sp
move.w #0x5a,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
pea (.Lnlg.NLE_$RUN.0,%pc)
pea (%a2)
jsr (PAS_$NLG2).l
1:
subq.l #2,%sp
move.w %d2,%d0
ext.l %d0
divs.w #3,%d0
addi.w #0xa,%d0
move.w %d0,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
move.w %d2,%d0
cmpi.w #1,%d0
beq.s 4f
cmpi.w #3,%d0
beq.s 4f
cmpi.w #2,%d0
beq.s 5f
bra.s 6f
4:
subq.l #2,%sp
move.w #0x14,-(%sp)
bra.s 7f
5:
subq.l #2,%sp
move.w #0x15,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
pea (.Lnlg.NLE_$RUN.0,%pc)
pea (%a2)
jsr (PAS_$NLG2).l
6:
subq.l #2,%sp
move.w #0x16,-(%sp)
7:
jsr (EXEC_$MARK).l
addq.w #4,%sp
subq.l #2,%sp
move.w #0x1e,-(%sp)
jsr (EXEC_$MARK).l
movem.l (-0xc,%fp),%d2/%a2
unlk %fp
rts
LAST:
link.w %fp,#-4
pea (%a2)
movea.l (%fp),%a2
pea (.Lnlg.NLE_$RUN.0,%pc)
pea (%a2)
jsr (PAS_$NLG2).l
movea.l (-8,%fp),%a2
unlk %fp
rts
.globl NLE_$RUN
NLE_$RUN:
link.w %fp,#-4
movem.l %d2-%d7/%a2-%a4,-(%sp)
move.l %a5,(-4,%fp)
subq.l #2,%sp
move.w (8,%fp),-(%sp)
bsr.w ARMS
addq.w #4,%sp
cmpi.w #3,(8,%fp)
bge.s 1f
bsr.s LAST
1:
subq.l #2,%sp
move.w #0x28,-(%sp)
bra.s 3f
.Lnlg.NLE_$RUN.0:
.short 0x2a6e,0xfffc
subq.l #2,%sp
move.w #0x5a,-(%sp)
3:
jsr (EXEC_$MARK).l
movem.l (-0x28,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
.balignw 4,0x2048
