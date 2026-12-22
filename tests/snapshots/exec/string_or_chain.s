.text
.globl ANY
ANY:
link.w %fp,#-4
movem.l %a2/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
lea (0xa0,%a5),%a1
lea (%a0),%a2
moveq #0x13,%d0
.balignw 4,0x2048
4:
cmpm.l (%a2)+,(%a1)+
dbne %d0,4b
beq.s 5f
lea (%a5),%a1
lea (%a0),%a2
moveq #0x13,%d0
.balignw 4,0x2048
7:
cmpm.l (%a2)+,(%a1)+
dbne %d0,7b
beq.s 5f
lea (0x50,%a5),%a1
lea (%a0),%a2
moveq #0x13,%d0
.balignw 4,0x2048
9:
cmpm.l (%a2)+,(%a1)+
dbne %d0,9b
bne.s 1f
5:
moveq #1,%d0
bra.s 10f
1:
clr.w %d0
10:
movem.l (-0xc,%fp),%a2/%a5
unlk %fp
rts
.globl MIXED
MIXED:
link.w %fp,#-4
movem.l %d2/%a2-%a3/%a5,-(%sp)
lea (.Ldata).l,%a5
movea.l (8,%fp),%a0
movea.l (0xc,%fp),%a1
movea.l (0x10,%fp),%a2
clr.w %d0
move.w (%a2),%d1
cmpi.w #3,%d1
bne.s 1f
lea (%a5),%a2
lea (%a0),%a3
moveq #0x13,%d2
.balignw 4,0x2048
3:
cmpm.l (%a3)+,(%a2)+
dbne %d2,3b
bne.s 1f
lea (0x50,%a5),%a2
lea (%a1),%a3
moveq #0x13,%d2
.balignw 4,0x2048
5:
cmpm.l (%a3)+,(%a2)+
dbne %d2,5b
bne.s 1f
moveq #0xa,%d0
bra.s 13f
1:
lea (%a5),%a2
lea (%a0),%a3
moveq #0x13,%d2
.balignw 4,0x2048
9:
cmpm.l (%a3)+,(%a2)+
dbne %d2,9b
beq.s 7f
lea (0xa0,%a5),%a2
lea (%a1),%a3
moveq #0x13,%d2
.balignw 4,0x2048
11:
cmpm.l (%a3)+,(%a2)+
dbne %d2,11b
bne.s 7f
moveq #0x14,%d0
bra.s 13f
7:
cmpi.w #5,%d1
beq.s 14f
lea (%a5),%a2
lea (%a0),%a3
moveq #0x13,%d1
.balignw 4,0x2048
16:
cmpm.l (%a3)+,(%a2)+
dbne %d1,16b
beq.s 13f
lea (0x50,%a5),%a0
lea (%a1),%a2
moveq #0x13,%d1
.balignw 4,0x2048
18:
cmpm.l (%a2)+,(%a0)+
dbne %d1,18b
bne.s 13f
14:
moveq #0x1e,%d0
13:
movem.l (-0x14,%fp),%d2/%a2-%a3/%a5
unlk %fp
rts
.globl STRING_OR_CHAIN_$RUN
STRING_OR_CHAIN_$RUN:
link.w %fp,#0
pea (%a5)
lea (.Ldata).l,%a5
lea (%a5),%a0
move.w #0x6f6e,(%a0)+
move.b #0x65,(%a0)+
move.l #0x20202020,%d0
move.b %d0,(%a0)+
moveq #0x12,%d1
.balignw 4,0x2048
1:
move.l %d0,(%a0)+
dbf %d1,1b
lea (0x50,%a5),%a0
move.w #0x7477,(%a0)+
move.b #0x6f,(%a0)+
move.l #0x20202020,%d0
move.b %d0,(%a0)+
moveq #0x12,%d1
.balignw 4,0x2048
2:
move.l %d0,(%a0)+
dbf %d1,2b
lea (0xa0,%a5),%a0
move.l #0x74687265,(%a0)+
move.b #0x65,(%a0)+
move.l #0x20202020,%d0
move.b %d0,(%a0)+
moveq #0x11,%d1
.balignw 4,0x2048
3:
move.l %d0,(%a0)+
dbf %d1,3b
move.w %d0,(%a0)+
lea (0xf0,%a5),%a0
move.l #0x666f7572,(%a0)+
move.l #0x20202020,%d0
moveq #0x12,%d1
.balignw 4,0x2048
4:
move.l %d0,(%a0)+
dbf %d1,4b
subq.l #2,%sp
pea (%a5)
bsr.w ANY
addq.w #4,%sp
move.w %d0,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
subq.l #2,%sp
pea (0x50,%a5)
bsr.w ANY
addq.w #4,%sp
move.w %d0,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
subq.l #2,%sp
pea (0xa0,%a5)
bsr.w ANY
addq.w #4,%sp
move.w %d0,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
subq.l #2,%sp
pea (0xf0,%a5)
bsr.w ANY
addq.w #4,%sp
move.w %d0,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
subq.l #2,%sp
pea (.Lc0,%pc)
pea (0x50,%a5)
pea (%a5)
bsr.w MIXED
lea (0xc,%sp),%sp
move.w %d0,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
subq.l #2,%sp
pea (.Lc1,%pc)
pea (0xa0,%a5)
pea (0x50,%a5)
bsr.w MIXED
lea (0xc,%sp),%sp
move.w %d0,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
subq.l #2,%sp
pea (.Lc1,%pc)
pea (0x50,%a5)
pea (0xf0,%a5)
bsr.w MIXED
lea (0xc,%sp),%sp
move.w %d0,-(%sp)
jsr (EXEC_$LOGV_W).l
addq.w #4,%sp
subq.l #2,%sp
pea (.Lc2,%pc)
pea (0x50,%a5)
pea (%a5)
bsr.w MIXED
lea (0xc,%sp),%sp
move.w %d0,-(%sp)
jsr (EXEC_$LOGV_W).l
movea.l (-4,%fp),%a5
unlk %fp
rts
.Lc0:
.short 0x0003
.Lc2:
.short 0x0004
.Lc1:
.short 0x0000
.balignw 4,0x2048
.section ".bss.moddata.STRING_OR_CHAIN","aw",@nobits
.balign 4
.Ldata:
.space 320
