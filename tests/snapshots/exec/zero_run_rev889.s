.text
.globl CLEAR
CLEAR:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
lea (4,%a0),%a1
clr.l (%a1)+
clr.l (%a1)+
clr.l (%a1)+
clr.w (%a1)
movea.l (-4,%fp),%a5
unlk %fp
rts
.globl ZRUN_$RUN
ZRUN_$RUN:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
moveq #9,%d0
move.l %d0,(%a5)
move.l %d0,(4,%a5)
move.l %d0,(8,%a5)
move.l #9,(0xc,%a5)
move.w #9,(0x10,%a5)
move.w #8,(0x12,%a5)
pea (%a5)
bsr.s CLEAR
addq.w #4,%sp
pea (%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (4,%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (8,%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (0xc,%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (0x10,%a5)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (0x12,%a5)
jsr (EXEC_$LOG_W).l
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.ZRUN","aw",@nobits
.balign 4
.Ldata:
.space 20
