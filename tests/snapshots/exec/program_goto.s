.text
WAIT_ACK:
link.w %fp,#-8
movem.l %d2/%a2,-(%sp)
move.w (8,%fp),%d2
movea.l %a1,%a2
subq.l #2,%sp
move.w %d2,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
cmp.w (2,%a5),%d2
bne.s 1f
move.l #.Lnlg.PROGRAM_GOTO.0,-(%sp)
pea (0,%a2)
jsr (PAS_$NLG2).l
1:
st %d0
movem.l (-0x10,%fp),%d2/%a2
unlk %fp
rts
SAY_HELLO:
link.w %fp,#-4
movem.l %d2/%a2,-(%sp)
move.w (8,%fp),%d2
movea.l %a1,%a2
subq.l #2,%sp
move.w %d2,-(%sp)
movea.l %a2,%a1
bsr.s WAIT_ACK
addq.w #4,%sp
tst.b %d0
bpl.s 1f
move.w (4,%a5),%d0
add.w %d2,%d0
move.w %d0,(4,%a5)
1:
movem.l (-0xc,%fp),%d2/%a2
unlk %fp
rts
RCV:
link.w %fp,#-8
movem.l %d2-%d3/%a2,-(%sp)
movea.l (%fp),%a2
moveq #1,%d2
moveq #1,%d3
.balignw 4,0x2048
2:
subq.l #2,%sp
move.w %d3,%d0
addq.w #2,%d0
move.w %d0,-(%sp)
movea.l %a2,%a1
bsr.s SAY_HELLO
addq.w #4,%sp
addq.w #1,%d3
dbf %d2,2b
subq.l #2,%sp
move.w #0x63,-(%sp)
jsr (EXEC_$MARK).l
movem.l (-0x14,%fp),%d2-%d3/%a2
unlk %fp
rts
EOT:
link.w %fp,#-4
pea (%a2)
subq.l #2,%sp
movea.l (%fp),%a2
move.w #5,-(%sp)
movea.l %a2,%a1
bsr.w WAIT_ACK
addq.w #4,%sp
tst.b %d0
bpl.s 1f
addi.w #0x64,(4,%a5)
1:
movea.l (-8,%fp),%a2
unlk %fp
rts
OTHER:
link.w %fp,#-4
subq.l #2,%sp
move.w (8,%fp),-(%sp)
jsr (EXEC_$MARK).l
unlk %fp
rts
.globl PROGRAM_GOTO
PROGRAM_GOTO:
link.w %fp,#-4
movem.l %d2-%d7/%a2-%a5,-(%sp)
lea (.Ldata).l,%a5
move.l %a5,(-4,%fp)
addq.w #1,(%a5)
move.w (%a5),%d0
add.w %d0,%d0
subq.w #1,%d0
move.w %d0,(2,%a5)
clr.w (4,%a5)
subq.l #2,%sp
move.w #1,-(%sp)
movea.l %fp,%a1
bsr.w SAY_HELLO
addq.w #4,%sp
subq.l #2,%sp
move.w #2,-(%sp)
movea.l %fp,%a1
bsr.w SAY_HELLO
addq.w #4,%sp
bsr.w RCV
bsr.s EOT
subq.l #2,%sp
move.w (4,%a5),-(%sp)
bsr.s OTHER
addq.w #4,%sp
.Lnlg.PROGRAM_GOTO.0:
.short 0x2a6e,0xfffc
subq.l #2,%sp
move.w (%a5),%d0
mulu.w #0x3e8,%d0
add.w (4,%a5),%d0
move.w %d0,-(%sp)
bsr.s OTHER
movem.l (-0x2c,%fp),%d2-%d7/%a2-%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".moddata.PROGRAM_GOTO","aw",@progbits
.balign 4
.Ldata:
.space 8
