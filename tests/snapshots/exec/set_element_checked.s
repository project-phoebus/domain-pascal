.text
.globl SEC_$CLEAR
SEC_$CLEAR:
link.w %fp,#0
movea.l (8,%fp),%a0
clr.w (%a0)
clr.l (2,%a0)
clr.w (6,%a0)
clr.w (8,%a0)
unlk %fp
rts
.globl SEC_$ADD
SEC_$ADD:
link.w %fp,#0
moveq #0x2f,%d0
movea.l (0xc,%fp),%a0
move.w (%a0),%d1
sub.w %d1,%d0
bcs.s 1f
lsr.w #3,%d0
movea.l (8,%fp),%a0
lea (2,%a0),%a1
bset %d1,(0,%a1,%d0.w)
1:
unlk %fp
rts
.globl SEC_$DROP
SEC_$DROP:
link.w %fp,#0
moveq #0x2f,%d0
movea.l (0xc,%fp),%a0
move.w (%a0),%d1
sub.w %d1,%d0
bcs.s 1f
lsr.w #3,%d0
movea.l (8,%fp),%a0
lea (2,%a0),%a1
bclr %d1,(0,%a1,%d0.w)
1:
unlk %fp
rts
.globl SEC_$TEST
SEC_$TEST:
link.w %fp,#0
pea (%a2)
movea.l (8,%fp),%a2
moveq #0x2f,%d0
movea.l (0xc,%fp),%a0
move.w (%a0),%d1
sub.w %d1,%d0
bcs.s 1f
lsr.w #3,%d0
lea (2,%a2),%a0
tst.w %d1
btst %d1,(0,%a0,%d0.w)
bls.s 1f
pea (1).w
bra.s 6f
1:
clr.l -(%sp)
6:
jsr (EXEC_$LOGV_L).l
addq.w #4,%sp
movea.l (0x10,%fp),%a0
clr.w %d0
moveq #0x2f,%d1
move.b (1,%a0),%d0
sub.w %d0,%d1
bcs.s 4f
lsr.w #3,%d1
lea (2,%a2),%a0
btst %d0,(0,%a0,%d1.w)
4:
ble.s 3f
pea (1).w
bra.s 7f
3:
clr.l -(%sp)
7:
jsr (EXEC_$LOGV_L).l
movea.l (-4,%fp),%a2
unlk %fp
rts
.globl SEC_$TRY
SEC_$TRY:
link.w %fp,#-0x14
move.w (8,%fp),%d0
move.b %d0,(-0x11,%fp)
pea (-0x10,%fp)
bsr.w SEC_$CLEAR
addq.w #4,%sp
pea (8,%fp)
pea (-0x10,%fp)
bsr.w SEC_$ADD
addq.w #8,%sp
pea (-0x12,%fp)
pea (8,%fp)
pea (-0x10,%fp)
bsr.w SEC_$TEST
lea (0xc,%sp),%sp
pea (8,%fp)
pea (-0x10,%fp)
bsr.w SEC_$DROP
addq.w #8,%sp
pea (-0x12,%fp)
pea (8,%fp)
pea (-0x10,%fp)
bsr.w SEC_$TEST
lea (0xc,%sp),%sp
tst.w (-0x10,%fp)
sne %d0
tst.w (-8,%fp)
sne %d1
or.b %d1,%d0
bpl.s 1f
pea (0x63).w
jsr (EXEC_$LOGV_L).l
1:
unlk %fp
rts
.balignw 4,0x2048
