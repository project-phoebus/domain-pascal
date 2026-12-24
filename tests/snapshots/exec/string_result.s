.text
.globl BLANKS
BLANKS:
link.w %fp,#0
movea.l (8,%fp),%a0
lea (%a0),%a1
move.b #0x20,(%a1)+
moveq #0x20,%d0
moveq #5,%d1
.balignw 4,0x2048
1:
move.b %d0,(%a1)+
dbf %d1,1b
move.b #0xa,(6,%a0)
unlk %fp
rts
.globl ABC
ABC:
link.w %fp,#0
lea (.Lc0,%pc),%a0
movea.l (8,%fp),%a1
move.b (%a0)+,(%a1)+
move.b (%a0)+,(%a1)+
move.b (%a0)+,(%a1)+
moveq #0x20,%d0
moveq #4,%d1
.balignw 4,0x2048
1:
move.b %d0,(%a1)+
dbf %d1,1b
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x6162,0x6300
.globl Z
Z:
link.w %fp,#0
movea.l (8,%fp),%a0
move.b #0x7a,(%a0)+
moveq #0x20,%d0
moveq #3,%d1
.balignw 4,0x2048
1:
move.b %d0,(%a0)+
dbf %d1,1b
unlk %fp
rts
.globl XS
XS:
link.w %fp,#-0xc
movem.l %a2-%a3,-(%sp)
movea.l (8,%fp),%a2
movea.l (0xc,%fp),%a3
tst.w (%a3)
bne.s 1f
lea (%a2),%a0
move.b #0x78,(%a0)+
moveq #0x20,%d0
moveq #6,%d1
.balignw 4,0x2048
2:
move.b %d0,(%a0)+
dbf %d1,2b
bra.s 3f
1:
move.w (%a3),%d0
subq.w #1,%d0
move.w %d0,(-2,%fp)
pea (-2,%fp)
pea (-0xc,%fp)
bsr.s XS
lea (-0xc,%fp),%a0
lea (%a2),%a1
moveq #7,%d0
.balignw 4,0x2048
4:
move.b (%a0)+,(%a1)+
dbf %d0,4b
move.w (%a3),%d0
move.b #0x78,(0,%a2,%d0.w)
3:
movem.l (-0x14,%fp),%a2-%a3
unlk %fp
rts
.globl STR_$RUN
STR_$RUN:
link.w %fp,#-0x28
pea (-0x20,%fp)
bsr.w BLANKS
addq.w #4,%sp
lea (-0x20,%fp),%a0
lea (-8,%fp),%a1
moveq #6,%d0
.balignw 4,0x2048
1:
move.b (%a0)+,(%a1)+
dbf %d0,1b
pea (.Lc1,%pc)
pea (-8,%fp)
jsr (EXEC_$LOG_MEM).l
addq.w #8,%sp
pea (-0x20,%fp)
bsr.w ABC
addq.w #4,%sp
lea (-0x20,%fp),%a0
lea (-0x10,%fp),%a1
moveq #7,%d0
.balignw 4,0x2048
2:
move.b (%a0)+,(%a1)+
dbf %d0,2b
pea (.Lc2,%pc)
pea (-0x10,%fp)
jsr (EXEC_$LOG_MEM).l
addq.w #8,%sp
pea (-0x28,%fp)
bsr.w Z
addq.w #4,%sp
lea (-0x28,%fp),%a0
lea (-0x16,%fp),%a1
moveq #4,%d0
.balignw 4,0x2048
3:
move.b (%a0)+,(%a1)+
dbf %d0,3b
pea (.Lc3,%pc)
pea (-0x16,%fp)
jsr (EXEC_$LOG_MEM).l
addq.w #8,%sp
pea (.Lc4,%pc)
pea (-0x20,%fp)
bsr.w XS
addq.w #8,%sp
lea (-0x20,%fp),%a0
lea (-0x10,%fp),%a1
moveq #7,%d0
.balignw 4,0x2048
4:
move.b (%a0)+,(%a1)+
dbf %d0,4b
pea (.Lc2,%pc)
pea (-0x10,%fp)
jsr (EXEC_$LOG_MEM).l
unlk %fp
rts
.Lc1:
.short 0x0007
.Lc4:
.short 0x0003
.Lc3:
.short 0x0005
.Lc2:
.short 0x0008
.balignw 4,0x2048
