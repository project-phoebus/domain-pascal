.text
.globl PEEK
PEEK:
link.w %fp,#0
movea.l (0xc,%fp),%a0
movea.l (8,%fp),%a1
move.w (%a0),%d0
add.w %d0,%d0
pea (-2,%a1,%d0.w)
jsr (EXEC_$LOG_W).l
unlk %fp
rts
.globl POKE
POKE:
link.w %fp,#0
movea.l (0xc,%fp),%a0
move.w (%a0),%d0
movea.l (8,%fp),%a0
add.w %d0,%d0
movea.l (0x10,%fp),%a1
move.w (%a1),(-2,%a0,%d0.w)
unlk %fp
rts
.globl PEEK_C
PEEK_C:
link.w %fp,#0
movea.l (0xc,%fp),%a0
movea.l (8,%fp),%a1
move.w (%a0),%d0
pea (-1,%a1,%d0.w)
jsr (EXEC_$LOG_C).l
unlk %fp
rts
.globl RULE_1988_$RUN
RULE_1988_$RUN:
link.w %fp,#-4
movem.l %d2-%d3/%a5,-(%sp)
lea (.Ldata).l,%a5
subq.l #2,%sp
move.w (8,%fp),%d2
move.w #0x12,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
subq.l #2,%sp
move.w #0x64,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
subq.l #2,%sp
move.w #0x2a,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
moveq #4,%d0
moveq #1,%d1
lea (0x14,%a5),%a0
.balignw 4,0x2048
2:
move.w %d1,%d3
ext.l %d3
move.l %d3,(-0x14,%a0)
moveq #0xb,%d3
muls.w %d1,%d3
move.w %d3,(-4,%a0)
addq.w #1,%d1
lea (0x14,%a0),%a0
dbf %d0,2b
pea (.Lc0,%pc)
pea (%a5)
bsr.w PEEK
addq.w #8,%sp
pea (.Lc1,%pc)
pea (%a5)
bsr.w PEEK
addq.w #8,%sp
pea (.Lc2,%pc)
pea (%a5)
bsr.w PEEK
addq.w #8,%sp
pea (.Lc3,%pc)
pea (%a5)
bsr.w PEEK
addq.w #8,%sp
pea (.Lc4,%pc)
pea (.Lc5,%pc)
pea (%a5)
bsr.w POKE
lea (0xc,%sp),%sp
pea (.Lc5,%pc)
pea (%a5)
bsr.w PEEK
addq.w #8,%sp
move.w %d2,%d0
ext.l %d0
lsl.l #2,%d0
move.l %d0,%d1
lea (%a5),%a0
lsl.l #2,%d1
add.l %d1,%d0
lea (-0x14,%a5,%d0.l),%a1
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
move.w (%a0)+,(%a1)+
pea (.Lc2,%pc)
pea (%a5)
bsr.w PEEK
addq.w #8,%sp
pea (.Lc5,%pc)
pea (%a5)
bsr.w PEEK
addq.w #8,%sp
move.w #0x2c,(0x90,%a5)
pea (.Lc6,%pc)
pea (0x68,%a5)
bsr.w PEEK
addq.w #8,%sp
move.b #0x51,(0xa1,%a5)
pea (.Lc7,%pc)
pea (0x98,%a5)
bsr.w PEEK_C
addq.w #8,%sp
subq.l #2,%sp
move.w %d2,%d0
ext.l %d0
lsl.l #2,%d0
move.l %d0,%d1
lsl.l #2,%d1
add.l %d1,%d0
move.l (-0x14,%a5,%d0.l),%d0
add.w %d0,%d0
move.w %d0,%d1
lsl.w #2,%d1
add.w %d1,%d0
move.w %d0,-(%sp)
jsr (EXEC_$LOGV_W).l
movem.l (-0x10,%fp),%d2-%d3/%a5
unlk %fp
rts
.Lc0:
.short 0x0009
.Lc7:
.short 0x000a
.Lc6:
.short 0x0015
.Lc5:
.short 0x001e
.Lc4:
.short 0x0309
.Lc3:
.short 0x0031
.Lc2:
.short 0x001d
.Lc1:
.short 0x0013
.balignw 4,0x2048
.section ".bss.moddata.RULE_1988","aw",@nobits
.balign 4
.Ldata:
.space 176
