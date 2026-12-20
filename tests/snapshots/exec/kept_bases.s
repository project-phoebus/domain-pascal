.text
.globl KB_$TWO
KB_$TWO:
link.w %fp,#-4
move.l %d2,-(%sp)
move.w (8,%fp),%d0
move.w (0xa,%fp),%d1
move.w %d0,%d2
movea.l #EB_$WORDS,%a0
ext.l %d2
add.l %d2,%d2
move.w (-2,%a0,%d2.l),%d0
move.w %d1,%d2
ext.l %d2
add.l %d2,%d2
add.w (-2,%a0,%d2.l),%d0
move.l (-8,%fp),%d2
unlk %fp
rts
.globl KB_$WORD
KB_$WORD:
link.w %fp,#-4
move.w (8,%fp),%d0
movea.l #EB_$WORDS,%a0
ext.l %d0
add.l %d0,%d0
move.w (-2,%a0,%d0.l),%d0
unlk %fp
rts
.globl KB_$SET2
KB_$SET2:
link.w %fp,#0
move.l %d2,-(%sp)
move.w (8,%fp),%d0
move.w (0xa,%fp),%d1
move.w %d0,%d2
movea.l #EB_$WORDS,%a0
ext.l %d2
add.l %d2,%d2
move.w #5,(-2,%a0,%d2.l)
move.w %d1,%d0
ext.l %d0
add.l %d0,%d0
move.w #6,(-2,%a0,%d0.l)
move.l (-4,%fp),%d2
unlk %fp
rts
.globl KB_$COND
KB_$COND:
link.w %fp,#-8
move.l %d2,-(%sp)
move.w (8,%fp),%d0
movea.l #EB_$RECS,%a0
move.w %d0,%d1
ext.l %d1
lsl.l #2,%d1
move.l %d1,%d2
add.l %d2,%d2
add.l %d2,%d1
cmpi.l #0x14,(0,%a0,%d1.l)
ble.s 1f
moveq #1,%d0
bra.s 2f
1:
moveq #2,%d0
2:
add.l (4,%a0,%d1.l),%d0
move.l (-0xc,%fp),%d2
unlk %fp
rts
.globl KB_$BIG
KB_$BIG:
link.w %fp,#-4
movem.l %d2-%d3,-(%sp)
move.w (8,%fp),%d1
clr.l %d0
move.w %d1,%d2
ext.l %d2
lsl.l #3,%d2
move.l %d2,%d3
neg.l %d2
lsl.l #3,%d3
movea.l #EB_$BIG,%a0
add.l %d3,%d2
tst.l (-0x38,%a0,%d2.l)
beq.s 1f
move.l (-4,%a0,%d2.l),%d0
1:
movem.l (-0xc,%fp),%d2-%d3
unlk %fp
rts
.balignw 4,0x2048
