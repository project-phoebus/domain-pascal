.text
.globl FILL
FILL:
link.w %fp,#0
pea (%a5)
pea (%a2)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
lea (.Lc0,%pc),%a1
movea.l %a0,%a2
move.l (%a1)+,(%a2)+
move.l (%a1)+,(%a2)+
move.l (%a1)+,(%a2)+
move.l (%a1)+,(%a2)+
move.l (%a1),(%a2)
movea.l (-8,%fp),%a2
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x0000,0x0000,0x0000,0x0000,0x0001,0x001f,0x001f,0x0000,0x0000
.globl LRUN_$RUN
LRUN_$RUN:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
moveq #9,%d0
move.l %d0,(%a5)
move.l %d0,(4,%a5)
move.l #9,(8,%a5)
move.w #9,(0xc,%a5)
move.w #9,(0xe,%a5)
move.l #9,(0x10,%a5)
moveq #7,%d1
move.l %d1,(0x14,%a5)
pea (%a5)
bsr.s FILL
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
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (0xe,%a5)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (0x10,%a5)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
pea (0x14,%a5)
jsr (EXEC_$LOG_L).l
movea.l (-4,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.LRUN","aw",@nobits
.balign 4
.Ldata:
.space 24
