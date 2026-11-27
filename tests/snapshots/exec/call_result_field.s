.text
F:
link.w %fp,#-0xc
move.l (8,%fp),%d0
move.l %d0,(-8,%fp)
move.l %d0,(-0xc,%fp)
unlk %fp
rts
.globl CALL_RESULT_FIELD
CALL_RESULT_FIELD:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
clr.l (%a5)
move.l (%a5),-(%sp)
bsr.s F
addq.w #4,%sp
tst.l %d0
bne.s 1f
subq.l #2,%sp
move.w #1,-(%sp)
jsr (EXEC_$MARK).l
addq.w #4,%sp
1:
move.l #0x10002,(%a5)
move.l (%a5),-(%sp)
bsr.s F
addq.w #4,%sp
tst.l %d0
beq.s 2f
subq.l #2,%sp
move.w #2,-(%sp)
jsr (EXEC_$MARK).l
2:
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.CALL_RESULT_FIELD","aw",@nobits
.balign 4
.Ldata:
.space 4
