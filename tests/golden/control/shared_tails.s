.text
.globl WALK
WALK:
link.w %fp,#-4
movem.l %d2/%a2,-(%sp)
move.w (8,%fp),%d0
movea.l (0xa,%fp),%a2
move.w %d0,%d1
bra.s 4f
.balignw 4,0x2048
1:
subq.l #2,%sp
move.w %d2,-(%sp)
jsr (VISIT).l
addq.w #4,%sp
move.w %d2,%d0
ext.l %d0
add.l %d0,%d0
move.w (0,%a2,%d0.l),%d1
4:
move.w %d1,%d2
bne.s 1b
movem.l (-0xc,%fp),%d2/%a2
unlk %fp
rts
.globl CHECK
CHECK:
link.w %fp,#0
movem.l %d2-%d3,-(%sp)
move.w (8,%fp),%d0
move.w (0xa,%fp),%d1
movea.l (0xc,%fp),%a0
cmpi.w #0xa,%d0
sgt %d2
tst.w %d0
slt %d3
or.b %d3,%d2
bmi.s 5f
cmpi.w #3,%d1
bne.s 3f
move.l #0x160004,(%a0)
bra.s 2f
3:
cmpi.w #0xa,%d1
ble.s 4f
5:
move.l #0x160003,(%a0)
bra.s 2f
4:
clr.l (%a0)
2:
movem.l (-8,%fp),%d2-%d3
unlk %fp
rts
.balignw 4,0x2048
