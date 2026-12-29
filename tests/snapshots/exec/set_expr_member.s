.text
.globl WHICH
WHICH:
link.w %fp,#-4
movea.l (8,%fp),%a0
move.w (%a0),%d0
unlk %fp
rts
.globl KEPT
KEPT:
link.w %fp,#-8
movea.l (8,%fp),%a0
move.l (%a0),%d0
unlk %fp
rts
.globl BIT
BIT:
link.w %fp,#-4
movea.l (8,%fp),%a0
move.b (%a0),(-2,%fp)
tst.b (-2,%fp)
bpl.s 1f
pea (.Lc0,%pc)
bra.s 3f
1:
pea (.Lc1,%pc)
3:
jsr (EXEC_$LOG_L).l
unlk %fp
rts
.balignw 4,0x2048
.Lc0:
.short 0x0000,0x0001
.Lc1:
.short 0x0000,0x0000
.globl SET_EXPR_MEMBER_$RUN
SET_EXPR_MEMBER_$RUN:
link.w %fp,#-0x10
movem.l %d2-%d7,-(%sp)
move.w (8,%fp),%d2
moveq #0xd,%d4
move.w %d2,%d3
moveq #8,%d5
move.l #0x80003,%d6
moveq #0xa,%d7
moveq #-4,%d0
and.w %d4,%d0
btst %d3,%d0
sne %d0
move.b %d0,(-0xe,%fp)
pea (-0xe,%fp)
bsr.s BIT
addq.w #4,%sp
move.w %d5,%d0
and.w %d4,%d0
btst %d3,%d0
sne %d0
move.b %d0,(-0xe,%fp)
pea (-0xe,%fp)
bsr.s BIT
addq.w #4,%sp
move.w %d4,%d0
or.w %d5,%d0
btst %d3,%d0
beq.s 1f
pea (.Lc2,%pc)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
1:
move.w %d5,%d0
not.w %d0
and.w %d4,%d0
btst %d3,%d0
bne.s 2f
pea (.Lc3,%pc)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
2:
moveq #-3,%d0
moveq #0x1f,%d1
and.l %d6,%d0
cmp.w %d2,%d1
btst %d2,%d0
shi %d0
move.b %d0,(-0xe,%fp)
pea (-0xe,%fp)
bsr.w BIT
addq.w #4,%sp
moveq #0x10,%d0
move.l %d6,%d1
add.w %d2,%d0
moveq #0x1f,%d3
ori.l #0x20000,%d1
cmp.w %d0,%d3
btst %d0,%d1
shi %d0
move.b %d0,(-0xe,%fp)
pea (-0xe,%fp)
bsr.w BIT
addq.w #4,%sp
pea (8,%fp)
bsr.w WHICH
addq.w #4,%sp
moveq #0xf,%d1
moveq #0x1f,%d3
and.l %d6,%d1
cmp.w %d0,%d3
btst %d0,%d1
shi %d0
move.b %d0,(-0xe,%fp)
pea (-0xe,%fp)
bsr.w BIT
addq.w #4,%sp
pea (8,%fp)
bsr.w WHICH
addq.w #4,%sp
move.l %d0,%d3
addq.w #1,%d3
move.l %d6,(-0xa,%fp)
pea (-0xa,%fp)
bsr.w KEPT
addq.w #4,%sp
move.l %d0,%d1
moveq #0x1f,%d0
andi.l #-3,%d1
cmp.w %d3,%d0
btst %d3,%d1
shi %d0
move.b %d0,(-0xe,%fp)
pea (-0xe,%fp)
bsr.w BIT
addq.w #4,%sp
clr.w %d0
moveq #0xf,%d1
move.b %d7,%d3
ori.b #1,%d3
move.b %d3,%d0
cmp.w %d2,%d1
btst %d2,%d0
shi %d0
move.b %d0,(-0xe,%fp)
pea (-0xe,%fp)
bsr.w BIT
addq.w #4,%sp
tst.w %d2
sgt %d0
moveq #-3,%d1
moveq #0x1f,%d3
and.l %d6,%d1
cmp.w %d2,%d3
btst %d2,%d1
shi %d1
and.b %d1,%d0
bpl.s 3f
pea (.Lc4,%pc)
jsr (EXEC_$LOG_L).l
3:
movem.l (-0x28,%fp),%d2-%d7
unlk %fp
rts
.balignw 4,0x2048
.Lc2:
.short 0x0000,0x0002
.Lc4:
.short 0x0000,0x0004
.Lc3:
.short 0x0000,0x0003
.globl SET_EXPR_MEMBER_$BLOCKS
SET_EXPR_MEMBER_$BLOCKS:
link.w %fp,#-8
movem.l %d2/%a5,-(%sp)
lea (.Ldata).l,%a5
move.w #0x1214,%d0
movea.l %a5,%a0
moveq #1,%d1
addq.l #2,%a0
lea (2,%a5),%a1
.balignw 4,0x2048
2:
move.w %d1,(-2,%a1)
move.w %d1,(0x2428,%a0)
addq.w #1,%d1
addq.l #2,%a0
addq.l #2,%a1
dbf %d0,2b
move.w #0x2bb,%d0
movea.l %a5,%a0
moveq #1,%d1
addq.l #4,%a0
movea.l %a5,%a1
addq.l #4,%a1
.balignw 4,0x2048
5:
move.w %d1,%d2
ext.l %d2
move.l %d2,(0x4850,%a0)
move.w %d1,%d2
ext.l %d2
move.l %d2,(0x5340,%a1)
addq.w #1,%d1
addq.l #4,%a1
addq.l #4,%a0
dbf %d0,5b
move.w #0x14c,%d0
moveq #1,%d1
.balignw 4,0x2048
8:
lea (0,%a5,%d1.w),%a0
move.b #0x78,(0x5e33,%a0)
move.b #0x78,(0x5f81,%a0)
addq.w #1,%d1
dbf %d0,8b
lea (%a5),%a0
lea (0x242a,%a5),%a1
move.w #0x1214,%d0
.balignw 4,0x2048
11:
cmpm.w (%a1)+,(%a0)+
dbne %d0,11b
seq %d0
move.b %d0,(-6,%fp)
pea (-6,%fp)
bsr.w BIT
addq.w #4,%sp
lea (0x4854,%a5),%a0
lea (0x5344,%a5),%a1
move.w #0x2bb,%d0
.balignw 4,0x2048
13:
cmpm.l (%a1)+,(%a0)+
dbne %d0,13b
sne %d0
move.b %d0,(-6,%fp)
pea (-6,%fp)
bsr.w BIT
addq.w #4,%sp
lea (0x5e34,%a5),%a0
lea (0x5f82,%a5),%a1
move.w #0xa6,%d0
.balignw 4,0x2048
15:
cmpm.w (%a1)+,(%a0)+
dbne %d0,15b
seq %d0
move.b %d0,(-6,%fp)
pea (-6,%fp)
bsr.w BIT
addq.w #4,%sp
clr.w (0x4852,%a5)
clr.l (0x5e30,%a5)
move.b #0x79,(0x60ce,%a5)
lea (%a5),%a0
lea (0x242a,%a5),%a1
move.w #0x1214,%d0
.balignw 4,0x2048
17:
cmpm.w (%a1)+,(%a0)+
dbne %d0,17b
seq %d0
move.b %d0,(-6,%fp)
pea (-6,%fp)
bsr.w BIT
addq.w #4,%sp
lea (0x4854,%a5),%a0
lea (0x5344,%a5),%a1
move.w #0x2bb,%d0
.balignw 4,0x2048
19:
cmpm.l (%a1)+,(%a0)+
dbne %d0,19b
sne %d0
move.b %d0,(-6,%fp)
pea (-6,%fp)
bsr.w BIT
addq.w #4,%sp
lea (0x5e34,%a5),%a0
lea (0x5f82,%a5),%a1
move.w #0xa6,%d0
.balignw 4,0x2048
21:
cmpm.w (%a1)+,(%a0)+
dbne %d0,21b
seq %d0
move.b %d0,(-6,%fp)
pea (-6,%fp)
bsr.w BIT
addq.w #4,%sp
lea (%a5),%a0
lea (0x242a,%a5),%a1
move.w #0x1214,%d0
.balignw 4,0x2048
24:
cmpm.w (%a1)+,(%a0)+
dbne %d0,24b
beq.s 22f
pea (.Lc5,%pc)
jsr (EXEC_$LOG_L).l
addq.w #4,%sp
22:
move.w #0x1215,(0x4852,%a5)
clr.w (0x242a,%a5)
lea (%a5),%a0
lea (0x242a,%a5),%a1
move.w #0x1214,%d0
.balignw 4,0x2048
27:
cmpm.w (%a1)+,(%a0)+
dbne %d0,27b
bne.s 25f
pea (.Lc6,%pc)
jsr (EXEC_$LOG_L).l
25:
movem.l (-0x10,%fp),%d2/%a5
unlk %fp
rts
.balignw 4,0x2048
.Lc5:
.short 0x0000,0x0005
.Lc6:
.short 0x0000,0x0006
.globl CONV
CONV:
link.w %fp,#-8
pea (%a2)
movea.l (8,%fp),%a0
lea (%a0),%a2
move.l (%a2),%d0
add.l (4,%a2),%d0
move.l %d0,(-8,%fp)
pea (-8,%fp)
jsr (EXEC_$LOG_L).l
movea.l (-0xc,%fp),%a2
unlk %fp
rts
.globl SET_EXPR_MEMBER_$REAL
SET_EXPR_MEMBER_$REAL:
link.w %fp,#0
pea (.Lc7,%pc)
bsr.s CONV
addq.w #4,%sp
pea (.Lc8,%pc)
bsr.s CONV
addq.w #4,%sp
pea (.Lc9,%pc)
bsr.s CONV
unlk %fp
rts
.balignw 4,0x2048
.Lc7:
.short 0x0000,0x0000,0x0000,0x0000
.Lc9:
.short 0xc000,0x0000,0x0000,0x0000
.Lc8:
.short 0x3ff8,0x0000,0x0000,0x0000
.balignw 4,0x2048
.section ".bss.moddata.SET_EXPR_MEMBER","aw",@nobits
.balign 4
.Ldata:
.space 24784
