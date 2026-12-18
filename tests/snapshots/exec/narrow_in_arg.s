.text
.globl VIA_VAR
VIA_VAR:
link.w %fp,#-4
movea.l (8,%fp),%a0
move.l (%a0),(-4,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
unlk %fp
rts
.globl VIA_IN
VIA_IN:
link.w %fp,#-4
pea (%a2)
movea.l (8,%fp),%a2
move.l (%a2),(-4,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
move.l (%a2),(-4,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
movea.l (-8,%fp),%a2
unlk %fp
rts
.globl NIA_$RUN
NIA_$RUN:
link.w %fp,#-8
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.l (8,%fp),%d2
move.l %d2,(%a5)
pea (2,%a5)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
move.l %d2,(8,%a5)
pea (0xa,%a5)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
move.l %d2,(0x12,%a5)
pea (0x14,%a5)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (%a5)
bsr.w VIA_VAR
addq.w #4,%sp
move.l %d2,(-4,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
moveq #2,%d0
.balignw 4,0x2048
2:
addq.l #1,(-4,%fp)
dbf %d0,2b
subq.l #2,(-4,%fp)
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (8,%fp)
bsr.w VIA_IN
addq.w #4,%sp
move.l %d2,(-4,%fp)
cmpi.l #5,%d2
bne.s 4f
move.l (%a5),(-4,%fp)
4:
pea (-2,%fp)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (0xa,%a5)
jsr (EXEC_$LOG_W).l
movem.l (-0x10,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.NIA","aw",@nobits
.balign 4
.Ldata:
.space 24
