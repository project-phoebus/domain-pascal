.text
.globl COPY_TO
COPY_TO:
link.w %fp,#0
movea.l (0xc,%fp),%a0
movea.l (8,%fp),%a1
move.w (%a0),%d0
addq.w #2,%d0
lsr.w #2,%d0
.balignw 4,0x2048
1:
move.l (%a0)+,(%a1)+
dbf %d0,1b
unlk %fp
rts
.globl SHOW
SHOW:
link.w %fp,#-4
movem.l %d2-%d3/%a2,-(%sp)
movea.l (8,%fp),%a2
subq.l #2,%sp
pea (.Lc0,%pc)
move.l #PAS_$OUTPUT,-(%sp)
move.w #0x102,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
tst.w (%a2)
beq.s 1f
move.w (%a2),%d0
subq.w #1,%d0
moveq #1,%d3
move.w %d0,%d2
.balignw 4,0x2048
2:
subq.l #2,%sp
pea (1,%a2,%d3.w)
move.l #PAS_$OUTPUT,-(%sp)
move.w #0x102,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
addq.w #1,%d3
dbf %d2,2b
1:
subq.l #2,%sp
pea (.Lc1,%pc)
move.l #PAS_$OUTPUT,-(%sp)
move.w #0x102,-(%sp)
jsr (PAS_$WRITE).l
lea (0xc,%sp),%sp
move.l #PAS_$OUTPUT,-(%sp)
jsr (PAS_$WRITELN).l
movem.l (-0x10,%fp),%d2-%d3/%a2
unlk %fp
rts
.Lc0:
.short 0x5b00
.Lc1:
.short 0x5d00
.globl VARYING_STRINGS_$RUN
VARYING_STRINGS_$RUN:
link.w %fp,#-0x38
pea (%a5)
lea (.Ldata).l,%a5
lea (.Lc2,%pc),%a0
lea (0x94,%a5),%a1
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
move.l #0x20202020,%d0
move.l %d0,(%a1)+
move.l %d0,(%a1)+
move.l %d0,(%a1)+
move.l #0x10007,-(%sp)
move.w #0x14,-(%sp)
pea (0x94,%a5)
pea (-0x1c,%fp)
jsr (PAS_$CTOV).l
lea (0xa,%sp),%sp
pea (-0x1c,%fp)
pea (-0x38,%fp)
jsr (PAS_$SUBSTR).l
lea (0xc,%sp),%sp
lea (-0x38,%fp),%a0
lea (%a5),%a1
move.w (%a0),%d0
addq.w #2,%d0
lsr.w #2,%d0
.balignw 4,0x2048
1:
move.l (%a0)+,(%a1)+
dbf %d0,1b
pea (%a5)
bsr.w SHOW
addq.w #4,%sp
pea (.Lc3,%pc)
pea (.Lc4,%pc)
pea (%a5)
move.l #0x40050,-(%sp)
jsr (PAS_$APPEND).l
lea (0x10,%sp),%sp
pea (%a5)
bsr.w SHOW
addq.w #4,%sp
move.l #0xa6162,(0x56,%a5)
move.l #0x63646566,(0x5a,%a5)
move.l #0x6768696a,(0x5e,%a5)
clr.w (0x62,%a5)
move.w (8,%fp),-(%sp)
move.w #3,-(%sp)
pea (0x56,%a5)
pea (-0x30,%fp)
jsr (PAS_$SUBSTR).l
lea (0xc,%sp),%sp
lea (-0x30,%fp),%a0
lea (%a5),%a1
move.w (%a0),%d0
addq.w #2,%d0
lsr.w #2,%d0
.balignw 4,0x2048
2:
move.l (%a0)+,(%a1)+
dbf %d0,2b
pea (%a5)
bsr.w SHOW
addq.w #4,%sp
move.l #0x37879,(0x84,%a5)
move.w #0x7a00,(0x88,%a5)
pea (.Lc5,%pc)
pea (0x84,%a5)
pea (%a5)
move.l #0x40050,-(%sp)
jsr (PAS_$APPEND).l
lea (0x10,%sp),%sp
pea (%a5)
bsr.w SHOW
addq.w #4,%sp
lea (0x56,%a5),%a0
lea (%a5),%a1
move.w (%a0),%d0
addq.w #2,%d0
lsr.w #2,%d0
.balignw 4,0x2048
3:
move.l (%a0)+,(%a1)+
dbf %d0,3b
pea (%a5)
bsr.w SHOW
addq.w #4,%sp
move.l #0x70005,-(%sp)
pea (.Lc6,%pc)
pea (-0x14,%fp)
jsr (PAS_$SUBSTR).l
lea (0xc,%sp),%sp
lea (-0x14,%fp),%a0
lea (0x56,%a5),%a1
move.w (%a0),%d0
addq.w #2,%d0
lsr.w #2,%d0
.balignw 4,0x2048
4:
move.l (%a0)+,(%a1)+
dbf %d0,4b
lea (0x56,%a5),%a0
lea (%a5),%a1
move.w (%a0),%d0
addq.w #2,%d0
lsr.w #2,%d0
.balignw 4,0x2048
5:
move.l (%a0)+,(%a1)+
dbf %d0,5b
pea (%a5)
bsr.w SHOW
addq.w #4,%sp
pea (%a5)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
clr.l %d0
clr.w %d1
move.w (%a5),%d0
move.b (2,%a5,%d0.l),%d1
ext.l %d1
move.l %d1,(-4,%fp)
pea (-4,%fp)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
lea (%a5),%a0
lea (0xa8,%a5),%a1
move.w (%a0),%d0
addq.w #2,%d0
lsr.w #2,%d0
.balignw 4,0x2048
6:
move.l (%a0)+,(%a1)+
dbf %d0,6b
pea (0xa8,%a5)
bsr.w SHOW
addq.w #4,%sp
clr.w (%a5)
lea (%a5),%a0
lea (0xa8,%a5),%a1
move.w (%a0),%d0
addq.w #2,%d0
lsr.w #2,%d0
.balignw 4,0x2048
7:
move.l (%a0)+,(%a1)+
dbf %d0,7b
pea (0xa8,%a5)
bsr.w SHOW
addq.w #4,%sp
move.w #-7,(0xfe,%a5)
move.w #-9,(0x156,%a5)
move.l #0xa6162,(%a5)
move.l #0x63646566,(4,%a5)
move.l #0x6768696a,(8,%a5)
clr.w (0xc,%a5)
lea (%a5),%a0
lea (0x100,%a5),%a1
move.w (%a0),%d0
addq.w #2,%d0
lsr.w #2,%d0
.balignw 4,0x2048
8:
move.l (%a0)+,(%a1)+
dbf %d0,8b
pea (0x100,%a5)
bsr.w SHOW
addq.w #4,%sp
pea (0x100,%a5)
pea (0xa8,%a5)
bsr.w COPY_TO
addq.w #8,%sp
pea (0xa8,%a5)
bsr.w SHOW
addq.w #4,%sp
move.l #0x16100,(0x158,%a5)
lea (0x84,%a5),%a0
lea (0x168,%a5),%a1
move.w (%a0),%d0
addq.w #2,%d0
lsr.w #2,%d0
.balignw 4,0x2048
9:
move.l (%a0)+,(%a1)+
dbf %d0,9b
lea (0x168,%a5),%a0
lea (0x178,%a5),%a1
move.w (%a0),%d0
addq.w #2,%d0
lsr.w #2,%d0
.balignw 4,0x2048
10:
move.l (%a0)+,(%a1)+
dbf %d0,10b
lea (0x178,%a5),%a0
lea (0x56,%a5),%a1
move.w (%a0),%d0
addq.w #2,%d0
lsr.w #2,%d0
.balignw 4,0x2048
11:
move.l (%a0)+,(%a1)+
dbf %d0,11b
lea (0x56,%a5),%a0
lea (%a5),%a1
move.w (%a0),%d0
addq.w #2,%d0
lsr.w #2,%d0
.balignw 4,0x2048
12:
move.l (%a0)+,(%a1)+
dbf %d0,12b
pea (%a5)
bsr.w SHOW
addq.w #4,%sp
pea (0xfe,%a5)
jsr (EXEC_$LOG_W).l
addq.w #4,%sp
pea (0x156,%a5)
jsr (EXEC_$LOG_W).l
movea.l (-0x3c,%fp),%a5
unlk %fp
rts
.Lc4:
.short 0x0003,0x202d,0x2000
.Lc6:
.short 0x000b,0x6865,0x6c6c,0x6f20,0x776f,0x726c,0x6400
.balignw 4,0x2048
.Lc2:
.short 0x6a61,0x6e65,0x2064,0x6f65
.Lc5:
.short 0x0001,0x2100
.Lc3:
.short 0x0001,0x7800
.balignw 4,0x2048
.section ".bss.moddata.VARYING_STRINGS","aw",@nobits
.balign 4
.Ldata:
.space 392
