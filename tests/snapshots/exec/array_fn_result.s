.text
.globl SWAP_CASE
SWAP_CASE:
link.w %fp,#-0x10
movem.l %d2-%d3,-(%sp)
movea.l (0xc,%fp),%a0
moveq #7,%d0
moveq #1,%d1
.balignw 4,0x2048
2:
clr.w %d2
moveq #0x7f,%d3
move.b (-1,%a0,%d1.w),%d2
sub.w %d2,%d3
bcs.s 5f
lsr.w #3,%d3
lea (.Lc0,%pc),%a1
btst %d2,(0,%a1,%d3.w)
5:
ble.s 4f
clr.w %d2
move.b (-1,%a0,%d1.w),%d2
subi.w #0x20,%d2
bra.s 11f
4:
clr.w %d2
moveq #0x5f,%d3
move.b (-1,%a0,%d1.w),%d2
sub.w %d2,%d3
bcs.s 8f
lsr.w #3,%d3
lea (.Lc1,%pc),%a1
btst %d2,(0,%a1,%d3.w)
8:
ble.s 7f
clr.w %d2
move.b (-1,%a0,%d1.w),%d2
addi.w #0x20,%d2
11:
move.b %d2,(-0x11,%fp,%d1.w)
bra.s 9f
7:
move.b (-1,%a0,%d1.w),(-0x11,%fp,%d1.w)
9:
6:
addq.w #1,%d1
dbf %d0,2b
lea (-0x10,%fp),%a0
movea.l (8,%fp),%a1
moveq #7,%d0
.balignw 4,0x2048
10:
move.b (%a0)+,(%a1)+
dbf %d0,10b
movem.l (-0x18,%fp),%d2-%d3
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x07ff,0xfffe,0x0000,0x0000,0x0000,0x0000,0x0000,0x0000
.Lc1:
.short 0x07ff,0xfffe,0x0000,0x0000,0x0000,0x0000
.globl COUNT_UP
COUNT_UP:
link.w %fp,#-0x10
moveq #5,%d0
moveq #1,%d1
lea (2,%fp),%a0
.balignw 4,0x2048
2:
move.w %d1,(-0x12,%a0)
addq.w #1,%d1
addq.l #2,%a0
dbf %d0,2b
lea (-0x10,%fp),%a0
movea.l (8,%fp),%a1
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
unlk %fp
rts
.globl SHOW
SHOW:
link.w %fp,#0
pea (.Lc2,%pc)
move.l (8,%fp),-(%sp)
jsr (EXEC_$LOG_MEM).l
unlk %fp
rts
.Lc2:
.short 0x0008
.globl AFR_$RUN
AFR_$RUN:
link.w %fp,#-0xc
pea (%a5)
lea (.Ldata).l,%a5
lea (.Lc3,%pc),%a0
lea (%a5),%a1
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
pea (%a5)
pea (-8,%fp)
bsr.w SWAP_CASE
addq.w #8,%sp
lea (-8,%fp),%a0
lea (%a5),%a1
moveq #7,%d0
.balignw 4,0x2048
1:
move.b (%a0)+,(%a1)+
dbf %d0,1b
pea (%a5)
bsr.s SHOW
addq.w #4,%sp
pea (%a5)
pea (-8,%fp)
bsr.w SWAP_CASE
addq.w #8,%sp
pea (-8,%fp)
bsr.s SHOW
addq.w #4,%sp
pea (-0xc,%fp)
bsr.w COUNT_UP
addq.w #4,%sp
lea (-0xc,%fp),%a0
lea (8,%a5),%a1
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
move.l (%a0)+,(%a1)+
pea (.Lc4,%pc)
pea (8,%a5)
jsr (EXEC_$LOG_MEM).l
movea.l (-0x10,%fp),%a5
unlk %fp
rts
.Lc4:
.short 0x000c
.balignw 4,0x2048
.Lc3:
.short 0x6865,0x6c6c,0x6f21,0x2121
.balignw 4,0x2048
.section ".bss.moddata.AFR","aw",@nobits
.balign 4
.Ldata:
.space 20
