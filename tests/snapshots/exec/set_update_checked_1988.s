.text
.globl SEC_$ADD
SEC_$ADD:
link.w %fp,#0
moveq #0x7f,%d0
movea.l (0xc,%fp),%a0
move.w (%a0),%d1
sub.w %d1,%d0
bcs.s 1f
lsr.w #3,%d0
movea.l (8,%fp),%a0
lea (4,%a0),%a1
bset %d1,(0,%a1,%d0.w)
1:
unlk %fp
rts
.globl SEC_$DROP
SEC_$DROP:
link.w %fp,#0
moveq #0x7f,%d0
movea.l (0xc,%fp),%a0
move.w (%a0),%d1
sub.w %d1,%d0
bcs.s 1f
lsr.w #3,%d0
movea.l (8,%fp),%a0
lea (4,%a0),%a1
bclr %d1,(0,%a1,%d0.w)
1:
unlk %fp
rts
.globl SEC_$BUILD
SEC_$BUILD:
link.w %fp,#0
movea.l (8,%fp),%a0
lea (4,%a0),%a1
clr.l (%a1)+
clr.l (%a1)+
clr.l (%a1)+
clr.l (%a1)+
moveq #0x7f,%d0
movea.l (0xc,%fp),%a0
move.w (%a0),%d1
sub.w %d1,%d0
bcs.s 1f
lsr.w #3,%d0
movea.l (8,%fp),%a0
lea (4,%a0),%a1
bset %d1,(0,%a1,%d0.w)
1:
unlk %fp
rts
.globl SEC_$TRY
SEC_$TRY:
link.w %fp,#-0x20
movem.l %d2-%d3,-(%sp)
clr.l (-0x18,%fp)
clr.l (-0x14,%fp)
clr.l (-0x10,%fp)
clr.l (-0xc,%fp)
clr.l (-8,%fp)
clr.l (-4,%fp)
pea (8,%fp)
pea (-0x18,%fp)
bsr.w SEC_$ADD
addq.w #8,%sp
clr.w %d2
moveq #0x7f,%d0
clr.w %d1
.balignw 4,0x2048
2:
moveq #0x7f,%d3
lea (-0x14,%fp),%a0
sub.w %d1,%d3
lsr.w #3,%d3
btst %d1,(0,%a0,%d3.w)
beq.s 4f
addq.w #1,%d2
4:
addq.w #1,%d1
dbf %d0,2b
move.w %d2,%d0
ext.l %d0
move.l %d0,-(%sp)
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
tst.l (-0x18,%fp)
bne.s 6f
tst.l (-4,%fp)
beq.s 5f
6:
pea (0x61).w
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
5:
moveq #-1,%d0
move.l %d0,(-0x18,%fp)
move.l %d0,(-4,%fp)
pea (8,%fp)
pea (-0x18,%fp)
bsr.w SEC_$DROP
addq.w #8,%sp
lea (-0x14,%fp),%a0
moveq #3,%d0
.balignw 4,0x2048
8:
tst.l (%a0)+
dbne %d0,8b
bne.s 7f
clr.l -(%sp)
bra.s 17f
7:
pea (1).w
17:
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
moveq #-1,%d0
cmp.l (-0x18,%fp),%d0
bne.s 11f
cmp.l (-4,%fp),%d0
beq.s 10f
11:
pea (0x62).w
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
10:
pea (8,%fp)
pea (-0x18,%fp)
bsr.w SEC_$BUILD
addq.w #8,%sp
pea (8,%fp)
pea (-0x18,%fp)
bsr.w SEC_$DROP
addq.w #8,%sp
lea (-0x14,%fp),%a0
moveq #3,%d0
.balignw 4,0x2048
13:
tst.l (%a0)+
dbne %d0,13b
bne.s 12f
clr.l -(%sp)
bra.s 18f
12:
pea (1).w
18:
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
moveq #-1,%d0
cmp.l (-0x18,%fp),%d0
bne.s 16f
cmp.l (-4,%fp),%d0
beq.s 15f
16:
pea (0x63).w
jsr (EXEC_$LOGV_L).l
15:
movem.l (-0x28,%fp),%d2-%d3
unlk %fp
rts
.balignw 4,0x2048
