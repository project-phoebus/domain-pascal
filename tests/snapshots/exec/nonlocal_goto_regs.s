.text
.globl NLGR_$ID
NLGR_$ID:
link.w %fp,#-4
move.l (8,%fp),%d0
unlk %fp
rts
DEEP:
link.w %fp,#-0xc
movem.l %d2-%d7/%a2,-(%sp)
move.l (8,%fp),%d2
movea.l (%fp),%a2
move.l %d2,%d0
move.l %d0,(-0xc,%fp)
add.l %d0,%d0
move.l %d0,(-0xc,%fp)
move.l %d2,%d3
move.l %d3,%d0
move.l %d2,%d4
add.l %d0,%d0
lsl.l #2,%d4
add.l %d0,%d3
move.l %d2,%d5
move.l %d5,%d0
move.l %d2,%d6
lsl.l #2,%d0
add.l %d6,%d6
add.l %d0,%d5
move.l %d6,%d0
move.l %d2,%d7
add.l %d0,%d0
add.l %d0,%d6
move.l %d7,%d0
neg.l %d7
lsl.l #3,%d0
move.l %d2,-(%sp)
add.l %d0,%d7
bsr.s NLGR_$ID
addq.w #4,%sp
add.l %d0,%d7
add.l %d7,%d6
add.l %d6,%d5
move.l (-0xc,%fp),%d0
add.l %d5,%d4
add.l %d4,%d3
add.l %d3,%d0
move.l %d0,(-0xc,%fp)
move.l %d0,(-8,%fp)
move.l %d0,(-4,%a2)
tst.l %d2
ble.s 1f
move.l #.Lnlg.JUMPER.0,-(%sp)
pea (0,%a2)
jsr (PAS_$NLG2).l
1:
subq.l #1,(-4,%a2)
movem.l (-0x28,%fp),%d2-%d7/%a2
unlk %fp
rts
.globl JUMPER
JUMPER:
link.w %fp,#-0xc
movem.l %d2-%d7/%a2-%a4,-(%sp)
move.l %a5,(-0xc,%fp)
clr.l (-4,%fp)
move.l (8,%fp),-(%sp)
bsr.w DEEP
move.l (-4,%fp),%d0
add.l %d0,%d0
move.l %d0,%d1
lsl.l #2,%d1
add.l %d1,%d0
move.l %d0,(-4,%fp)
.Lnlg.JUMPER.0:
.short 0x2a6e,0xfff4
move.l (-4,%fp),%d0
movem.l (-0x30,%fp),%d2-%d7/%a2-%a4
unlk %fp
rts
.globl NLGR_$RUN
NLGR_$RUN:
link.w %fp,#-4
move.l %d2,-(%sp)
move.l (8,%fp),%d2
move.l %d2,%d0
neg.l %d2
lsl.l #3,%d0
move.l (8,%fp),-(%sp)
add.l %d0,%d2
bsr.s JUMPER
addq.w #4,%sp
move.l %d0,%d1
add.l %d1,%d1
move.l %d1,%d0
lsl.l #2,%d0
subq.l #2,%sp
add.l %d0,%d1
move.w #0xb,-(%sp)
add.l %d1,%d2
move.l (8,%fp),-(%sp)
jsr (M$MIS$LLW).l
addq.w #8,%sp
move.l %d0,%d1
move.l (8,%fp),-(%sp)
add.l %d1,%d2
bsr.w NLGR_$ID
addq.w #4,%sp
move.l %d0,%d1
add.l %d1,%d1
sub.l %d1,%d2
move.l %d2,%d0
move.l (-8,%fp),%d2
unlk %fp
rts
.balignw 4,0x2048
