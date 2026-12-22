.text
.globl RRP_$VAL
RRP_$VAL:
link.w %fp,#-8
move.l (8,%fp),%d0
move.l %d0,(-4,%fp)
move.l %d0,(-8,%fp)
unlk %fp
rts
.globl RRP_$REF
RRP_$REF:
link.w %fp,#-8
movea.l (8,%fp),%a0
move.l (%a0),(-4,%fp)
move.b #0x12,(-3,%fp)
move.w #0x35,(-2,%fp)
move.l (-4,%fp),(-8,%fp)
move.l (-8,%fp),%d0
unlk %fp
rts
.globl GET
GET:
link.w %fp,#-4
pea (%a5)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
move.l (%a0),(-4,%fp)
move.l (-4,%fp),-(%sp)
movea.l (%a5),%a0
jsr (%a0)
movea.l (0xc,%fp),%a0
move.l %d0,(%a0)
movea.l (-8,%fp),%a5
unlk %fp
rts
.globl RRP_$RUN
RRP_$RUN:
link.w %fp,#-0xc
pea (%a5)
lea (.Ldata).l,%a5
moveq #0x4d,%d0
move.l %d0,(-0xc,%fp)
move.l #RRP_$VAL,(%a5)
move.l #RRP_$REF,(4,%a5)
pea (-4,%fp)
pea (8,%fp)
bsr.s GET
addq.w #8,%sp
move.l (-4,%fp),-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
pea (8,%fp)
movea.l (4,%a5),%a0
jsr (%a0)
addq.w #4,%sp
move.l %d0,(-8,%fp)
clr.l %d0
move.b (-7,%fp),%d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.w (-6,%fp),%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
move.l (-0xc,%fp),-(%sp)
jsr (EXEC_$LOGV_L).l
movea.l (-0x10,%fp),%a5
unlk %fp
rts
.balignw 4,0x2048
.section ".bss.moddata.RRP","aw",@nobits
.balign 4
.Ldata:
.space 8
